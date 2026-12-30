//! `witness`：PDF 文本层见证本的抽取、剥离、投影与登记校验（001-K1）。
//!
//! 约定见 `specs/001-critical-en-base-text/contracts/textlayer-witness.md`：
//!
//! * `witness extract`：用 `lopdf` 逐页读文本层，输出 `scan_page`／`chars`／`lines`／
//!   `text`／`raw_sha256`／`nfc_sha256`／`status`／`notes` 的 JSONL；仅做 NFC 归一化，
//!   保留行末连字符，不解码的页标 `garbage` 并记原因，不猜字。
//! * `witness strip`：重写页面内容流与 Form XObject 内容流，去掉 `Tj`／`TJ`／`'`／`"`
//!   文字绘制算子，保留图像、页框与页数；写盘后重新载入核对页数、页框与图像字节。
//! * `witness project`：把 pages.jsonl 机械投影为流式段落（去行末连字符、合并跨页段落），
//!   确定性输出。
//! * `witness check`：校验登记册与文件一一对应、页序连续、文本无控制字符／私用区字符；
//!   `--textfree` 另做剥离后残留审计（重抽文字、页面注释、嵌入附件、`/ActualText` 标记内容，
//!   `--original` 逐页比对页框）；`--archive` 在剥离副本明文已归档（tar 包）时从包内
//!   逐件校验 SHA-256（ADR-0155 归档，2026-12-26 裁定）；`--originals` 在正本 PDF 明文
//!   已归档时从包内校验 `source.sha256`（成员为文件名）。
//!
//! 工具只读 PDF 与登记文件；不承担 OCR 辨字（001 R-02／R-03）。

use std::collections::{BTreeMap, HashMap, HashSet};
use std::fs::{self, File};
use std::io::{BufReader, Read};
use std::path::{Path, PathBuf};

use clap::Subcommand;
use lopdf::content::{Content, Operation};
use lopdf::{Dictionary, Document, Encoding, Object, ObjectId};
use serde_json::{Map, Value, json};
use unicode_normalization::UnicodeNormalization;

use crate::outcome::{AppError, Outcome};
use crate::util::{rel, sha256_file};

/// pages.jsonl 允许的页状态（`disputed` 仅存在于对拍账，见契约 §4）。
pub const PAGE_STATUSES: &[&str] = &["ok", "empty", "garbage"];
/// 登记册 schema 标识。
pub const REGISTRY_SCHEMA: &str = "thorndike-textlayer-registry/v1";
/// 抽取页内容流与字体流的单流解压上限（防解压炸弹）。
const MAX_DECOMPRESSED: usize = 128 * 1024 * 1024;
/// Form XObject 递归深度上限。
const MAX_FORM_DEPTH: u32 = 8;
/// 图形状态栈（`q`）深度上限：压缩内容流可用大量 `q` 放大内存，须设硬上限。
const MAX_GS_DEPTH: usize = 4096;

/// `thorndike witness` 子命令。
#[derive(Debug, Clone, PartialEq, Eq, Subcommand)]
pub enum WitnessWhat {
    /// 按页抽取 PDF 文本层，输出 pages.jsonl
    Extract {
        /// 源 PDF
        pdf: PathBuf,
        /// 输出 JSONL（相对 `--root` 或绝对路径）
        #[arg(long)]
        out: PathBuf,
        /// 扫描页范围（1 起；`1-12` 或 `3,5-7`；缺省为全部页）
        #[arg(long)]
        pages: Option<String>,
    },
    /// 生成去掉文字绘制算子的剥离副本（页数与页框守恒）
    Strip {
        /// 源 PDF
        pdf: PathBuf,
        /// 输出 PDF（不得指向 `_sources/` 原件）
        #[arg(long)]
        out: PathBuf,
    },
    /// 由 pages.jsonl 生成确定性流式投影
    Project {
        /// 输入 pages.jsonl
        pages: PathBuf,
        /// 输出 JSONL
        #[arg(long)]
        out: PathBuf,
    },
    /// 校验登记册、剥离副本与 pages.jsonl
    Check {
        /// registry.json
        registry: PathBuf,
        /// 抽检已登记的剥离副本：仍能抽出非空文字即报 `E_WIT_RESIDUAL_TEXT`；
        /// 另查注记、嵌入附件与 `/ActualText` 标记内容
        #[arg(long)]
        textfree: Option<PathBuf>,
        /// 对照原件：与抽检副本逐页比对页框（MediaBox／CropBox 等）；缺省跳过页框比对
        #[arg(long, requires = "textfree")]
        original: Option<PathBuf>,
        /// 归档 tar 包：剥离副本明文不存在时，从归档包内逐件校验 SHA-256（成员路径＝
        /// `textfree.path` 去掉 `_sources/` 前缀）；给出后不再对已归档条目告警
        #[arg(long)]
        archive: Option<PathBuf>,
        /// 正本归档 tar 包：`source.path` 明文不存在时，从归档包内逐件校验 SHA-256（成员为文件名）
        #[arg(long)]
        originals: Option<PathBuf>,
    },
    /// 由现有登记册重塑为契约条 12／19／20 规定的 schema（086）
    Registry {
        /// 现有 registry.json
        registry: PathBuf,
        /// 输出 registry.json（缺省覆盖原位，另存 `.bak`）
        #[arg(long)]
        out: Option<PathBuf>,
    },
}

/// 按子命令分派。
pub fn run(what: &WitnessWhat, root: &Path) -> Result<Outcome, AppError> {
    match what {
        WitnessWhat::Extract { pdf, out, pages } => {
            extract_cmd(&resolve(root, pdf), &resolve(root, out), pages.as_deref(), root)
        }
        WitnessWhat::Strip { pdf, out } => strip_cmd(&resolve(root, pdf), &resolve(root, out), root),
        WitnessWhat::Project { pages, out } => project_cmd(&resolve(root, pages), &resolve(root, out), root),
        WitnessWhat::Check {
            registry,
            textfree,
            original,
            archive,
            originals,
        } => check_cmd(
            &resolve(root, registry),
            root,
            textfree.as_ref().map(|path| resolve(root, path)).as_deref(),
            original.as_ref().map(|path| resolve(root, path)).as_deref(),
            archive.as_ref().map(|path| resolve(root, path)).as_deref(),
            originals.as_ref().map(|path| resolve(root, path)).as_deref(),
        ),
        WitnessWhat::Registry { registry, out } => {
            let input = resolve(root, registry);
            let target = out
                .as_ref()
                .map(|path| resolve(root, path))
                .unwrap_or_else(|| input.clone());
            registry_cmd(&input, &target, root)
        }
    }
}

fn resolve(root: &Path, path: &Path) -> PathBuf {
    if path.is_absolute() {
        path.to_path_buf()
    } else {
        root.join(path)
    }
}

fn insert_data(outcome: &mut Outcome, key: &str, value: Value) {
    if let Some(map) = outcome.data.as_object_mut() {
        map.insert(key.to_string(), value);
    }
}

fn data_error(message: impl Into<String>) -> AppError {
    AppError::Data(message.into())
}

fn sha256_hex(bytes: &[u8]) -> String {
    use sha2::{Digest, Sha256};
    let mut hasher = Sha256::new();
    hasher.update(bytes);
    let digest = hasher.finalize();
    digest.iter().map(|byte| format!("{byte:02x}")).collect()
}

fn sha256_text(text: &str) -> String {
    sha256_hex(text.as_bytes())
}

/// 原子写盘统一委托 [`crate::util::write_atomic`]（先建父目录、同目录唯一临时文件、fsync 后直接 rename）。
fn write_atomic(out: &Path, bytes: &[u8]) -> std::io::Result<()> {
    crate::util::write_atomic(out, bytes)
}

// ---------------------------------------------------------------------------
// 抽取
// ---------------------------------------------------------------------------

#[derive(Debug, Clone)]
struct PageRecord {
    scan_page: u32,
    chars: usize,
    lines: usize,
    text: String,
    raw_sha256: String,
    nfc_sha256: String,
    status: String,
    notes: String,
}

impl PageRecord {
    fn to_json(&self) -> Value {
        json!({
            "scan_page": self.scan_page,
            "chars": self.chars,
            "lines": self.lines,
            "text": self.text,
            "raw_sha256": self.raw_sha256,
            "nfc_sha256": self.nfc_sha256,
            "status": self.status,
            "notes": self.notes,
        })
    }
}

/// f64 仿射矩阵 `[a b c d e f]`（行向量约定：`p' = p × M`）。
type Mat = [f64; 6];

const MAT_IDENTITY: Mat = [1.0, 0.0, 0.0, 1.0, 0.0, 0.0];

fn mat_translate(tx: f64, ty: f64) -> Mat {
    [1.0, 0.0, 0.0, 1.0, tx, ty]
}

fn mat_concat(left: Mat, right: Mat) -> Mat {
    [
        left[0] * right[0] + left[1] * right[2],
        left[0] * right[1] + left[1] * right[3],
        left[2] * right[0] + left[3] * right[2],
        left[2] * right[1] + left[3] * right[3],
        left[4] * right[0] + left[5] * right[2] + right[4],
        left[4] * right[1] + left[5] * right[3] + right[5],
    ]
}

fn mat_apply(matrix: Mat, x: f64, y: f64) -> (f64, f64) {
    (
        x * matrix[0] + y * matrix[2] + matrix[4],
        x * matrix[1] + y * matrix[3] + matrix[5],
    )
}

fn mat_scale(matrix: Mat) -> f64 {
    let sum = matrix[0] * matrix[0] + matrix[1] * matrix[1] + matrix[2] * matrix[2] + matrix[3] * matrix[3];
    (sum / 2.0).sqrt().max(1.0e-6)
}

#[derive(Debug, Clone)]
struct TextState {
    ctm: Mat,
    tm: Mat,
    tlm: Mat,
    size: f64,
    leading: f64,
}

impl TextState {
    fn new() -> Self {
        Self {
            ctm: MAT_IDENTITY,
            tm: MAT_IDENTITY,
            tlm: MAT_IDENTITY,
            size: 12.0,
            leading: 0.0,
        }
    }
}

#[derive(Debug, Clone)]
struct Span {
    x: f64,
    y: f64,
    size: f64,
    text: String,
    order: usize,
    /// 解码串在裁掉首尾空白**前**首部是否有空白：词界信号（见 `assemble_lines`）。
    lead_space: bool,
    /// 同上，尾部。
    trail_space: bool,
    /// x 是否来自 PDF 的显式定位（`Tm`／`Td`／`TD`／`T*`／`'`／`"`）。为 false 时 x 由
    /// `estimate_width` 推进得来，带估算偏差，不能直接拿来排序（见 `assemble_lines`）。
    explicit: bool,
}

#[derive(Debug, Default)]
struct WalkCommon {
    spans: Vec<Span>,
    errors: Vec<String>,
    text_ops: usize,
}

struct Walker<'a> {
    doc: &'a Document,
    font_dicts: BTreeMap<Vec<u8>, &'a Dictionary>,
    encodings: HashMap<Vec<u8>, Encoding<'a>>,
    font_errors: BTreeMap<Vec<u8>, String>,
    visited_forms: HashSet<ObjectId>,
    depth_guard: u32,
    active_font: Option<Vec<u8>>,
}

impl<'a> Walker<'a> {
    fn new(doc: &'a Document, font_dicts: BTreeMap<Vec<u8>, &'a Dictionary>) -> Self {
        let (encodings, font_errors) = build_encodings(doc, &font_dicts);
        Self {
            doc,
            font_dicts,
            encodings,
            font_errors,
            visited_forms: HashSet::new(),
            depth_guard: 0,
            active_font: None,
        }
    }

    fn walk_content(
        &mut self,
        data: &[u8],
        resources: Option<&'a Dictionary>,
        mut state: TextState,
        common: &mut WalkCommon,
    ) -> Result<(), String> {
        let content = Content::decode(data).map_err(|err| format!("内容流解析失败：{err}"))?;
        let mut stack: Vec<TextState> = Vec::new();
        // 本 `Tj` 的 x 是否由 PDF 显式给出（`Tm`／`Td` 等）；否则 x 只是按估算字宽累加得来。
        let mut positioned = false;
        for operation in &content.operations {
            match operation.operator.as_str() {
                "q" => {
                    if stack.len() >= MAX_GS_DEPTH {
                        return Err(format!("图形状态栈超过 {MAX_GS_DEPTH} 层"));
                    }
                    stack.push(state.clone());
                }
                "Q" => {
                    if let Some(previous) = stack.pop() {
                        state = previous;
                    }
                }
                "cm" => {
                    if let Some(matrix) = numbers_to_matrix(&operation.operands) {
                        state.ctm = mat_concat(matrix, state.ctm);
                    }
                }
                "BT" => {
                    state.tm = MAT_IDENTITY;
                    state.tlm = MAT_IDENTITY;
                    positioned = true;
                }
                "ET" => {}
                "Tm" => {
                    if let Some(matrix) = numbers_to_matrix(&operation.operands) {
                        state.tm = matrix;
                        state.tlm = matrix;
                        positioned = true;
                    }
                }
                "Td" | "TD" => {
                    let tx = operation
                        .operands
                        .first()
                        .and_then(|object| object.as_float_f64().ok())
                        .unwrap_or(0.0);
                    let ty = operation
                        .operands
                        .get(1)
                        .and_then(|object| object.as_float_f64().ok())
                        .unwrap_or(0.0);
                    state.tlm = mat_concat(mat_translate(tx, ty), state.tlm);
                    state.tm = state.tlm;
                    positioned = true;
                    if operation.operator == "TD" {
                        state.leading = -ty;
                    }
                }
                "T*" => {
                    state.tlm = mat_concat(mat_translate(0.0, -state.leading), state.tlm);
                    state.tm = state.tlm;
                    positioned = true;
                }
                "TL" => {
                    if let Some(leading) = operation.operands.first().and_then(|object| object.as_float_f64().ok()) {
                        state.leading = leading;
                    }
                }
                "Tf" => {
                    let name = operation.operands.first().and_then(|object| object.as_name().ok());
                    let size = operation.operands.get(1).and_then(|object| object.as_float_f64().ok());
                    self.active_font = name.map(<[u8]>::to_vec);
                    if let Some(size) = size
                        && size > 0.0
                    {
                        state.size = size;
                    }
                }
                "Tj" | "TJ" | "'" | "\"" => {
                    common.text_ops += 1;
                    if operation.operator == "'" || operation.operator == "\"" {
                        state.tlm = mat_concat(mat_translate(0.0, -state.leading), state.tlm);
                        state.tm = state.tlm;
                        positioned = true;
                    }
                    let decoded = self.decode_into(operation, common);
                    let lead_space = decoded.starts_with([' ', '\t']);
                    let trail_space = decoded.ends_with([' ', '\t']);
                    let trimmed = decoded.trim_matches(|c: char| c == ' ' || c == '\t');
                    if !trimmed.is_empty() {
                        let (x, y) = mat_apply(state.ctm, state.tm[4], state.tm[5]);
                        let size = state.size * mat_scale(state.ctm);
                        let advance = estimate_width(trimmed, size);
                        common.spans.push(Span {
                            x,
                            y,
                            size,
                            text: trimmed.to_string(),
                            order: common.spans.len(),
                            lead_space,
                            trail_space,
                            explicit: positioned,
                        });
                        state.tm[4] += advance.max(0.0) / mat_scale(state.ctm).max(1.0e-6);
                        state.tlm = state.tm;
                        // 后续 span 若不再显式定位，其 x 只由本次估算推进累加而来。
                        positioned = false;
                    }
                }
                "Do" => {
                    if let Some(name) = operation.operands.first().and_then(|object| object.as_name().ok()) {
                        self.draw_xobject(name, resources, &state, common)?;
                    }
                }
                _ => {}
            }
        }
        Ok(())
    }

    fn decode_into(&self, operation: &Operation, common: &mut WalkCommon) -> String {
        let Some(name) = self.active_font.as_ref() else {
            common.errors.push("文字算子前缺少 Tf 字体选择".to_string());
            return String::new();
        };
        let Some(encoding) = self.encodings.get(name) else {
            let reason = self
                .font_errors
                .get(name)
                .cloned()
                .unwrap_or_else(|| "字体不可解码".to_string());
            common
                .errors
                .push(format!("字体 {} 无法解码：{reason}", String::from_utf8_lossy(name)));
            return String::new();
        };
        let mut text = String::new();
        let operands: Vec<&Object> = match operation.operator.as_str() {
            "TJ" => match operation.operands.first().and_then(|object| object.as_array().ok()) {
                Some(array) => array.iter().collect(),
                None => {
                    common.errors.push("TJ 操作数不是数组".to_string());
                    return String::new();
                }
            },
            "\"" => operation.operands.get(2).into_iter().collect(),
            _ => operation.operands.first().into_iter().collect(),
        };
        for operand in operands {
            match operand {
                Object::String(bytes, _) => match encoding.bytes_to_string(bytes) {
                    Ok(decoded) => {
                        if decoded.contains('\u{FFFD}') {
                            common.errors.push("字体映射含 U+FFFD（CMap 覆盖缺口）".to_string());
                        }
                        text.push_str(&decoded);
                    }
                    Err(err) => common.errors.push(format!("字符串解码失败：{err}")),
                },
                Object::Integer(number) if *number < -120 => push_space(&mut text),
                Object::Real(number) if *number < -120.0 => push_space(&mut text),
                _ => {}
            }
        }
        text
    }

    fn draw_xobject(
        &mut self,
        name: &[u8],
        resources: Option<&'a Dictionary>,
        state: &TextState,
        common: &mut WalkCommon,
    ) -> Result<(), String> {
        if self.depth_guard >= MAX_FORM_DEPTH {
            return Err("Form XObject 递归超限".to_string());
        }
        let Some(resources) = resources else {
            return Ok(());
        };
        let Some(xobjects) = dict_entry(self.doc, resources, b"XObject") else {
            return Ok(());
        };
        let Some(entry) = xobjects.get(name).ok() else {
            return Ok(());
        };
        let Some(id) = entry.as_reference().ok() else {
            return Ok(());
        };
        let Ok(object) = self.doc.get_object(id) else {
            return Ok(());
        };
        let Ok(stream) = object.as_stream() else {
            return Ok(());
        };
        let is_form = stream
            .dict
            .get(b"Subtype")
            .ok()
            .and_then(|object| object.as_name().ok())
            .is_some_and(|subtype| subtype == b"Form");
        if !is_form || !self.visited_forms.insert(id) {
            return Ok(());
        }
        let data = stream
            .decompressed_content()
            .map_err(|err| format!("Form XObject 解压失败：{err}"))?;
        let matrix = stream
            .dict
            .get(b"Matrix")
            .ok()
            .and_then(|object| object.as_array().ok())
            .and_then(|array| array_numbers(array))
            .unwrap_or(MAT_IDENTITY);
        let mut nested_fonts = self.font_dicts.clone();
        let form_resources = dict_entry(self.doc, &stream.dict, b"Resources").or(Some(resources));
        collect_font_dicts(self.doc, form_resources, &mut nested_fonts);
        let (nested_encodings, nested_errors) = build_encodings(self.doc, &nested_fonts);
        let mut nested = Walker {
            doc: self.doc,
            font_dicts: nested_fonts,
            encodings: nested_encodings,
            font_errors: nested_errors,
            visited_forms: std::mem::take(&mut self.visited_forms),
            depth_guard: self.depth_guard + 1,
            active_font: self.active_font.clone(),
        };
        let nested_ctm = mat_concat(matrix, state.ctm);
        let nested_state = TextState {
            ctm: nested_ctm,
            tm: MAT_IDENTITY,
            tlm: MAT_IDENTITY,
            size: state.size,
            leading: state.leading,
        };
        let result = nested.walk_content(&data, form_resources, nested_state, common);
        self.visited_forms = std::mem::take(&mut nested.visited_forms);
        // 递归返回后移出活跃集合：同一页多次 `Do` 同一 Form XObject 时每次都要抽取其文字；
        // 仅递归栈上的祖先需要防环。
        self.visited_forms.remove(&id);
        result?;
        Ok(())
    }
}

fn page_resources(doc: &Document, page_id: ObjectId) -> Option<&Dictionary> {
    let (dict, ids) = doc.get_page_resources(page_id).ok()?;
    dict.or_else(|| ids.first().and_then(|id| doc.get_dictionary(*id).ok()))
}

fn dict_entry<'a>(doc: &'a Document, dict: &'a Dictionary, key: &[u8]) -> Option<&'a Dictionary> {
    match dict.get(key).ok()? {
        Object::Dictionary(nested) => Some(nested),
        Object::Reference(id) => doc.get_dictionary(*id).ok(),
        _ => None,
    }
}

fn numbers_to_matrix(operands: &[Object]) -> Option<Mat> {
    if operands.len() < 6 {
        return None;
    }
    let mut matrix = MAT_IDENTITY;
    for (index, operand) in operands.iter().take(6).enumerate() {
        matrix[index] = operand.as_float_f64().ok()?;
    }
    Some(matrix)
}

fn array_numbers(array: &[Object]) -> Option<Mat> {
    if array.len() < 6 {
        return None;
    }
    let mut matrix = MAT_IDENTITY;
    for (index, operand) in array.iter().take(6).enumerate() {
        matrix[index] = operand.as_float_f64().ok()?;
    }
    Some(matrix)
}

fn collect_font_dicts<'a>(
    doc: &'a Document,
    resources: Option<&'a Dictionary>,
    fonts: &mut BTreeMap<Vec<u8>, &'a Dictionary>,
) {
    let Some(resources) = resources else {
        return;
    };
    let Some(font_object) = resources.get(b"Font").ok() else {
        return;
    };
    let font_dict = match font_object {
        Object::Dictionary(dict) => Some(dict),
        Object::Reference(id) => doc.get_dictionary(*id).ok(),
        _ => None,
    };
    let Some(font_dict) = font_dict else {
        return;
    };
    for (name, value) in font_dict.iter() {
        let font = match value {
            Object::Dictionary(dict) => Some(dict),
            Object::Reference(id) => doc.get_dictionary(*id).ok(),
            _ => None,
        };
        if let Some(font) = font {
            fonts.insert(name.clone(), font);
        }
    }
}

/// 复合字体声明 Identity-H/V 却没有 ToUnicode CMap 时，lopdf 会静默回退到单字节
/// StandardEncoding，把双字节 CID 解成看似合法的乱码。此情形必须显式判为不可解码。
fn identity_font_without_cmap(font: &Dictionary) -> bool {
    let is_type0 = font.get(b"Subtype").and_then(Object::as_name).ok() == Some(b"Type0".as_slice());
    if !is_type0 {
        return false;
    }
    let identity = matches!(
        font.get(b"Encoding").and_then(Object::as_name),
        Ok(b"Identity-H" | b"Identity-V")
    );
    identity && font.get(b"ToUnicode").is_err()
}

fn build_encodings<'a>(
    doc: &'a Document,
    fonts: &BTreeMap<Vec<u8>, &'a Dictionary>,
) -> (HashMap<Vec<u8>, Encoding<'a>>, BTreeMap<Vec<u8>, String>) {
    let mut encodings = HashMap::new();
    let mut errors = BTreeMap::new();
    for (name, font) in fonts {
        if identity_font_without_cmap(font) {
            errors.insert(name.clone(), "Identity-H/V 复合字体缺 ToUnicode CMap".to_string());
            continue;
        }
        match font.get_font_encoding_with_limit(doc, MAX_DECOMPRESSED) {
            Ok(encoding) => {
                encodings.insert(name.clone(), encoding);
            }
            Err(err) => {
                errors.insert(name.clone(), err.to_string());
            }
        }
    }
    (encodings, errors)
}

fn push_space(text: &mut String) {
    if !text.ends_with(' ') {
        text.push(' ');
    }
}

fn estimate_width(text: &str, size: f64) -> f64 {
    let em: f64 = text
        .chars()
        .map(|character| {
            if character == ' ' || character == '\t' {
                0.25
            } else if character.is_uppercase() {
                0.68
            } else if character.is_lowercase() || character.is_ascii_digit() {
                0.5
            } else if character.is_ascii_punctuation() {
                0.35
            } else if (character as u32) >= 0x2E80 {
                1.0
            } else {
                0.55
            }
        })
        .sum();
    em * size
}

fn is_private_use(character: char) -> bool {
    matches!(character as u32,
        0xE000..=0xF8FF | 0xF0000..=0xFFFFD | 0x100000..=0x10FFFD)
}

fn is_terminal(character: char) -> bool {
    matches!(character, '.' | '!' | '?' | ':' | ';' | '。' | '！' | '？')
}

fn is_dash(text: &str) -> bool {
    matches!(text, "-" | "—" | "–" | "‐" | "‑")
}

fn starts_with_attach(text: &str) -> bool {
    matches!(
        text.chars().next(),
        Some(
            ',' | '.'
                | ';'
                | ':'
                | '!'
                | '?'
                | ')'
                | ']'
                | '}'
                | '”'
                | '’'
                | '…'
                | '。'
                | '，'
                | '；'
                | '：'
                | '！'
                | '？'
        )
    )
}

/// 逐字形件的行内词界阈值（单位 em，乘当前 span 字号）。
///
/// 仅用于「整页 span 中位长度 ≤2 字符」的逐字形 PDF（ABBYY FineReader 一类）：
/// 这类件把每个字形单独成一个 `Tj`，词界只能靠 x 间距判，取 0.20 em
/// （实测：词内间距中位 −0.05 em、词界 +0.38 em；最窄词末字母 0.277＋空格 0.44−估宽 0.5≈0.217，
/// 故上限 0.20）。整词件（PDFKit 一类，中位长度 >2）不用本阈值，显式重定位即词界。
const SPAN_GLYPH_GAP_EM: f64 = 0.20;

/// 极端字号缺失时的兜底 em（PDF 文字状态初值为 12，正常路径不会用到）。
const SPAN_JOIN_FALLBACK_SIZE: f64 = 12.0;

fn assemble_lines(spans: &[Span]) -> Vec<String> {
    if spans.is_empty() {
        return Vec::new();
    }
    // span 粒度决定词界判据：逐字形件（中位长度 ≤2 字符）几何间距可用；整词件不可用
    // （估宽误差会把真实词界算成负间距，实测卷 I 前 12 页少 60–107 词）。
    let glyph_mode = {
        let mut lens: Vec<usize> = spans.iter().map(|span| span.text.chars().count()).collect();
        lens.sort_unstable();
        let mid = lens[lens.len() / 2];
        mid <= 2
    };
    let mut sorted: Vec<&Span> = spans.iter().collect();
    sorted.sort_by(|left, right| {
        right
            .y
            .total_cmp(&left.y)
            .then(left.x.total_cmp(&right.x))
            .then(left.order.cmp(&right.order))
    });
    let mut raw_lines: Vec<Vec<&Span>> = Vec::new();
    let mut current: Vec<&Span> = vec![sorted[0]];
    let mut line_y = sorted[0].y;
    for span in sorted.into_iter().skip(1) {
        let tolerance = (0.3 * current.iter().map(|item| item.size).fold(0.0, f64::max)).max(2.0);
        if (span.y - line_y).abs() <= tolerance {
            current.push(span);
        } else {
            raw_lines.push(std::mem::take(&mut current));
            current.push(span);
            line_y = span.y;
        }
    }
    raw_lines.push(current);
    // 行内排序锚点：显式定位的 span 用真实 `x`；隐式推进的 span（同一 `Tj` 串的后续片段）
    // 的 x 只是「上一 span ＋ 估算字宽」，偏差可达 ±0.3 em，用它排序会把词序颠倒
    // （`Scriptoris — List of` 排成 `...List osf`、`attitude to` 排成 `attitud teo`）。
    // 故隐式 span 继承所属串的锚点，靠 `order` 在锚点内保持内容序。
    let mut anchors: Vec<f64> = Vec::with_capacity(spans.len());
    let mut last_anchor = 0.0f64;
    for (index, span) in spans.iter().enumerate() {
        let anchor = if span.explicit || index == 0 {
            span.x
        } else {
            last_anchor
        };
        anchors.push(anchor);
        last_anchor = anchor;
    }
    let mut lines = Vec::new();
    for group in raw_lines {
        let mut ordered = group;
        ordered.sort_by(|left, right| {
            let anchor_left = anchors.get(left.order).copied().unwrap_or(left.x);
            let anchor_right = anchors.get(right.order).copied().unwrap_or(right.x);
            anchor_left.total_cmp(&anchor_right).then(left.order.cmp(&right.order))
        });
        let mut line = String::new();
        let mut previous = String::new();
        let mut previous_trail_space = false;
        let mut previous_end_x: Option<f64> = None;
        for span in ordered {
            if let Some(end_x) = previous_end_x {
                let ends_open = matches!(previous.chars().last(), Some('(' | '[' | '{' | '“' | '‘'));
                let prev_is_dash = is_dash(&previous);
                let compound = !prev_is_dash
                    && previous
                        .chars()
                        .last()
                        .is_some_and(|c| matches!(c, '-' | '\u{00AD}' | '\u{2010}' | '\u{2011}'));
                let attach = starts_with_attach(&span.text) || ends_open;
                // 词界二信号：① 原始解码串首／尾的空格（逐字形 PDF 的唯一词界来源）；
                // ② 显式定位件的几何间距（见 SPAN_EXPLICIT_GAP_EM）；隐式推进件只认串内空格。
                let marked_space = previous_trail_space || span.lead_space;
                let em = if span.size.is_finite() && span.size > 0.0 {
                    span.size
                } else {
                    SPAN_JOIN_FALLBACK_SIZE
                };
                // 两类 PDF 的 span 结构不同，词界判据必须分治：
                // * **显式定位**（`Tm`／`Td`／`TD`／`T*`／`'`／`"`，PDFKit 等「一词一 span」）：
                //   每次显式重定位就是新词起点，直接判词界。实测卷 I 前 12 页若改用间距判据
                //   （无论 0.20 还是 0.05 em）都会少 60–107 词，因为 `end_x` 由
                //   `estimate_width` 粗估（一律 0.5 em／字符），宽字母高估、窄字母低估。
                // * **隐式推进**（同一串后续片段、无显式定位，ABBYY 逐字形件）：x 只是估算累加，
                //   几何间距恒为 0，词界**只能**由串内空格给出。
                let gap = span.x - end_x;
                let boundary = if !span.explicit {
                    marked_space
                } else if glyph_mode {
                    marked_space || gap > SPAN_GLYPH_GAP_EM * em
                } else {
                    true
                };
                if !attach && !compound && boundary {
                    line.push(' ');
                }
                if prev_is_dash && !line.ends_with(' ') {
                    line.push(' ');
                }
            }
            line.push_str(&span.text);
            previous = span.text.clone();
            previous_trail_space = span.trail_space;
            previous_end_x = Some(span.x + estimate_width(&span.text, span.size));
        }
        let cleaned = clean_line(&line);
        if !cleaned.is_empty() {
            lines.push(cleaned);
        }
    }
    lines
}

fn clean_line(line: &str) -> String {
    let mut out = String::with_capacity(line.len());
    let mut last_space = false;
    for character in line.chars() {
        if character == '\u{FFFD}' || character.is_control() || is_private_use(character) {
            continue;
        }
        if character == ' ' || character == '\t' {
            if last_space {
                continue;
            }
            out.push(' ');
            last_space = true;
        } else {
            out.push(character);
            last_space = false;
        }
    }
    out.trim().to_string()
}

fn extract_page(doc: &Document, page_id: ObjectId, scan_page: u32) -> PageRecord {
    let mut common = WalkCommon::default();
    let mut fatal: Vec<String> = Vec::new();
    let fonts = match doc.get_page_fonts(page_id) {
        Ok(fonts) => fonts,
        Err(err) => {
            fatal.push(format!("字体资源解析失败：{err}"));
            BTreeMap::new()
        }
    };
    let resources = match doc.get_page_resources(page_id) {
        Ok((dict, ids)) => dict.or_else(|| ids.first().and_then(|id| doc.get_dictionary(*id).ok())),
        Err(err) => {
            fatal.push(format!("页面资源解析失败：{err}"));
            None
        }
    };
    let mut walker = Walker::new(doc, fonts);
    let content = match doc.get_page_content_with_limit(page_id, MAX_DECOMPRESSED) {
        Ok(content) => content,
        Err(err) => {
            fatal.push(format!("页面内容流解压失败：{err}"));
            Vec::new()
        }
    };
    if !content.is_empty()
        && let Err(err) = walker.walk_content(&content, resources, TextState::new(), &mut common)
    {
        fatal.push(err);
    }
    let mut assemble_errors = std::mem::take(&mut common.errors);
    let lines = assemble_lines(&common.spans);
    let raw_text = lines.join("\n");
    let nfc_text: String = raw_text.nfc().collect();
    let mut notes: Vec<String> = fatal.into_iter().chain(assemble_errors.drain(..)).collect();
    if common.text_ops == 0 {
        notes.push("无文字绘制算子（无文本层）".to_string());
    }
    let status = if !notes.is_empty()
        && (common.text_ops > 0
            || notes
                .iter()
                .any(|note| note.contains("解析失败") || note.contains("解压失败") || note.contains("递归超限")))
    {
        "garbage"
    } else if nfc_text.trim().is_empty() {
        if common.text_ops > 0 {
            notes.push("文字算子存在但无可解码字符".to_string());
        }
        "empty"
    } else {
        "ok"
    };
    let chars = nfc_text.chars().count();
    let lines_count = if nfc_text.is_empty() {
        0
    } else {
        nfc_text.lines().count()
    };
    let raw_hash = sha256_text(&raw_text);
    let nfc_hash = sha256_text(&nfc_text);
    PageRecord {
        scan_page,
        chars,
        lines: lines_count,
        text: nfc_text,
        raw_sha256: raw_hash,
        nfc_sha256: nfc_hash,
        status: status.to_string(),
        notes: notes.join("；"),
    }
}

fn parse_page_spec(spec: Option<&str>, total: u32) -> Result<Vec<u32>, AppError> {
    if total == 0 {
        return Err(data_error("PDF 无页面"));
    }
    let Some(spec) = spec else {
        return Ok((1..=total).collect());
    };
    let mut pages = Vec::new();
    for part in spec.split(',') {
        let part = part.trim();
        if part.is_empty() {
            return Err(data_error(format!("非法页范围：{spec}")));
        }
        if let Some((start, end)) = part.split_once('-') {
            let start = parse_page_number(start)?;
            let end = parse_page_number(end)?;
            if start > end {
                return Err(data_error(format!("页范围倒置：{part}")));
            }
            if end > total {
                return Err(data_error(format!("页号 {end} 超出 1–{total}")));
            }
            for page in start..=end {
                pages.push(page);
            }
        } else {
            let page = parse_page_number(part)?;
            if page > total {
                return Err(data_error(format!("页号 {page} 超出 1–{total}")));
            }
            pages.push(page);
        }
    }
    if pages.is_empty() {
        return Err(data_error(format!("空页范围：{spec}")));
    }
    let mut sorted = pages.clone();
    sorted.sort_unstable();
    sorted.dedup();
    if sorted.len() != pages.len() {
        return Err(data_error(format!("页范围有重复：{spec}")));
    }
    for page in &pages {
        if *page == 0 || *page > total {
            return Err(data_error(format!("页号 {page} 超出 1–{total}")));
        }
    }
    Ok(pages)
}

fn parse_page_number(text: &str) -> Result<u32, AppError> {
    let trimmed = text.trim();
    let value = trimmed
        .parse::<u32>()
        .map_err(|_| data_error(format!("非法页号 {trimmed:?}")))?;
    if value == 0 {
        return Err(data_error("页号从 1 起，不接受 0"));
    }
    Ok(value)
}

fn extract_cmd(pdf: &Path, out: &Path, pages: Option<&str>, root: &Path) -> Result<Outcome, AppError> {
    if !pdf.is_file() {
        return Err(AppError::Missing(format!("PDF 不存在：{}", rel(root, pdf))));
    }
    if crate::util::same_file(pdf, out) {
        return Err(data_error(format!("extract 输出不得覆盖源 PDF：{}", rel(root, out))));
    }
    let doc = Document::load(pdf).map_err(|err| data_error(format!("PDF 读取失败 {}：{err}", rel(root, pdf))))?;
    let pages_map = doc.get_pages();
    let total = u32::try_from(pages_map.len()).map_err(|_| data_error("页数溢出"))?;
    let selected = parse_page_spec(pages, total)?;
    let mut records = Vec::with_capacity(selected.len());
    let mut statuses: BTreeMap<String, usize> = BTreeMap::new();
    for scan_page in selected {
        let Some(page_id) = pages_map.get(&scan_page).copied() else {
            return Err(data_error(format!("页号 {scan_page} 不存在")));
        };
        let record = extract_page(&doc, page_id, scan_page);
        *statuses.entry(record.status.clone()).or_default() += 1;
        records.push(record);
    }
    let mut content = String::new();
    for record in &records {
        content.push_str(&serde_json::to_string(&record.to_json()).map_err(|err| data_error(err.to_string()))?);
        content.push('\n');
    }
    let mut outcome = Outcome::new(json!({}));
    insert_data(&mut outcome, "pdf", json!(rel(root, pdf)));
    insert_data(&mut outcome, "out", json!(rel(root, out)));
    insert_data(&mut outcome, "pdf_pages", json!(total));
    insert_data(&mut outcome, "pages", json!(records.len()));
    insert_data(&mut outcome, "statuses", json!(statuses));
    if !outcome.is_ok() {
        insert_data(&mut outcome, "written", json!(false));
        return Ok(outcome);
    }
    write_atomic(out, content.as_bytes()).map_err(|err| data_error(format!("写 {} 失败：{err}", rel(root, out))))?;
    insert_data(&mut outcome, "written", json!(true));
    insert_data(&mut outcome, "bytes", json!(content.len()));
    Ok(outcome)
}

// ---------------------------------------------------------------------------
// 剥离
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
struct ImageFingerprint {
    page: u32,
    width: i64,
    height: i64,
    bits: i64,
    color_space: String,
    sha256: String,
}

#[derive(Debug, Clone, PartialEq)]
struct PageBoxes {
    page: u32,
    values: BTreeMap<String, Vec<f64>>,
}

fn page_boxes(doc: &Document, pages: &BTreeMap<u32, ObjectId>) -> Vec<PageBoxes> {
    let mut result = Vec::new();
    for (page, page_id) in pages {
        let mut values = BTreeMap::new();
        if let Ok(dict) = doc.get_dictionary(*page_id) {
            for key in ["MediaBox", "CropBox", "BleedBox", "TrimBox", "ArtBox"] {
                let Ok(object) = dict.get(key.as_bytes()) else {
                    continue;
                };
                let resolved = match object {
                    Object::Reference(id) => doc.get_object(*id).unwrap_or(object),
                    _ => object,
                };
                let Ok(array) = resolved.as_array() else {
                    continue;
                };
                let mut numbers = Vec::new();
                let mut valid = true;
                for item in array {
                    match item {
                        Object::Integer(value) => numbers.push(*value as f64),
                        Object::Real(value) => numbers.push(*value),
                        _ => {
                            valid = false;
                            break;
                        }
                    }
                }
                if valid {
                    values.insert(key.to_string(), numbers);
                }
            }
        }
        result.push(PageBoxes { page: *page, values });
    }
    result
}

fn collect_images_from_resources(
    doc: &Document,
    resources: Option<&Dictionary>,
    page: u32,
    visited: &mut HashSet<ObjectId>,
    images: &mut Vec<ImageFingerprint>,
) {
    let Some(resources) = resources else {
        return;
    };
    let Some(xobjects) = dict_entry(doc, resources, b"XObject") else {
        return;
    };
    for (_name, entry) in xobjects.iter() {
        let Ok(id) = entry.as_reference() else {
            continue;
        };
        if !visited.insert(id) {
            continue;
        }
        let Ok(object) = doc.get_object(id) else {
            continue;
        };
        let Ok(stream) = object.as_stream() else {
            continue;
        };
        let subtype = stream
            .dict
            .get(b"Subtype")
            .ok()
            .and_then(|object| object.as_name().ok())
            .unwrap_or_default();
        if subtype == b"Image" {
            let width = stream
                .dict
                .get(b"Width")
                .ok()
                .and_then(|object| object.as_i64().ok())
                .unwrap_or(0);
            let height = stream
                .dict
                .get(b"Height")
                .ok()
                .and_then(|object| object.as_i64().ok())
                .unwrap_or(0);
            let bits = stream
                .dict
                .get(b"BitsPerComponent")
                .ok()
                .and_then(|object| object.as_i64().ok())
                .unwrap_or(0);
            let color_space = stream
                .dict
                .get(b"ColorSpace")
                .ok()
                .and_then(|object| match object {
                    Object::Name(name) => Some(String::from_utf8_lossy(name).to_string()),
                    Object::Array(array) => array
                        .first()
                        .and_then(|first| first.as_name().ok())
                        .map(|name| String::from_utf8_lossy(name).to_string()),
                    _ => None,
                })
                .unwrap_or_default();
            images.push(ImageFingerprint {
                page,
                width,
                height,
                bits,
                color_space,
                sha256: sha256_hex(&stream.content),
            });
        } else if subtype == b"Form" {
            let form_resources = dict_entry(doc, &stream.dict, b"Resources").or(Some(resources));
            collect_images_from_resources(doc, form_resources, page, visited, images);
        }
    }
}

fn image_fingerprints(doc: &Document, pages: &BTreeMap<u32, ObjectId>) -> Vec<ImageFingerprint> {
    let mut images = Vec::new();
    let mut visited = HashSet::new();
    for (page, page_id) in pages {
        let resources = page_resources(doc, *page_id);
        collect_images_from_resources(doc, resources, *page, &mut visited, &mut images);
    }
    images.sort();
    images
}

fn collect_form_ids(
    doc: &Document,
    resources: Option<&Dictionary>,
    visited: &mut HashSet<ObjectId>,
    forms: &mut Vec<ObjectId>,
) {
    let Some(resources) = resources else {
        return;
    };
    let Some(xobjects) = dict_entry(doc, resources, b"XObject") else {
        return;
    };
    for (_name, entry) in xobjects.iter() {
        let Ok(id) = entry.as_reference() else {
            continue;
        };
        if !visited.insert(id) {
            continue;
        }
        let Ok(object) = doc.get_object(id) else {
            continue;
        };
        let Ok(stream) = object.as_stream() else {
            continue;
        };
        let subtype = stream
            .dict
            .get(b"Subtype")
            .ok()
            .and_then(|object| object.as_name().ok())
            .unwrap_or_default();
        if subtype == b"Form" {
            forms.push(id);
            if let Some(nested) = dict_entry(doc, &stream.dict, b"Resources") {
                collect_form_ids(doc, Some(nested), visited, forms);
            } else {
                collect_form_ids(doc, Some(resources), visited, forms);
            }
        }
    }
}

fn is_text_show(operator: &str) -> bool {
    matches!(operator, "Tj" | "TJ" | "'" | "\"")
}

/// 剥离后复检：页面内容流与 Form XObject 中不得再残留文字绘制算子。
fn residual_text_ops(doc: &Document, pages: &BTreeMap<u32, ObjectId>) -> Result<Vec<String>, String> {
    let mut residual = Vec::new();
    for (page, page_id) in pages {
        let content = doc
            .get_page_content_with_limit(*page_id, MAX_DECOMPRESSED)
            .map_err(|err| format!("页 {page} 内容流解压失败：{err}"))?;
        if content.is_empty() {
            continue;
        }
        let decoded = Content::decode(&content).map_err(|err| format!("页 {page} 内容流解析失败：{err}"))?;
        if decoded
            .operations
            .iter()
            .any(|operation| is_text_show(&operation.operator))
        {
            residual.push(format!("页 {page}"));
        }
    }
    let mut visited = HashSet::new();
    let mut forms = Vec::new();
    for page_id in pages.values() {
        collect_form_ids(doc, page_resources(doc, *page_id), &mut visited, &mut forms);
    }
    for form_id in forms {
        let Ok(object) = doc.get_object(form_id) else {
            continue;
        };
        let Ok(stream) = object.as_stream() else {
            continue;
        };
        let data = stream
            .decompressed_content()
            .map_err(|err| format!("Form {form_id:?} 内容流解压失败：{err}"))?;
        let decoded = Content::decode(&data).map_err(|err| format!("Form {form_id:?} 内容流解析失败：{err}"))?;
        if decoded
            .operations
            .iter()
            .any(|operation| is_text_show(&operation.operator))
        {
            residual.push(format!("Form {form_id:?}"));
        }
    }
    Ok(residual)
}

fn strip_cmd(pdf: &Path, out: &Path, root: &Path) -> Result<Outcome, AppError> {
    if !pdf.is_file() {
        return Err(AppError::Missing(format!("PDF 不存在：{}", rel(root, pdf))));
    }
    if crate::util::same_file(pdf, out) {
        return Err(data_error("strip 输出不得覆盖源 PDF"));
    }
    let mut doc = Document::load(pdf).map_err(|err| data_error(format!("PDF 读取失败 {}：{err}", rel(root, pdf))))?;
    let pages = doc.get_pages();
    let page_count = pages.len();
    let boxes_before = page_boxes(&doc, &pages);
    let images_before = image_fingerprints(&doc, &pages);
    let mut removed = 0usize;
    for page_id in pages.values() {
        let content = doc
            .get_page_content_with_limit(*page_id, MAX_DECOMPRESSED)
            .map_err(|err| data_error(format!("页面内容流解压失败：{err}")))?;
        if content.is_empty() {
            continue;
        }
        let mut decoded = Content::decode(&content).map_err(|err| data_error(format!("内容流解析失败：{err}")))?;
        let before = decoded.operations.len();
        decoded
            .operations
            .retain(|operation: &Operation| !is_text_show(&operation.operator));
        let after = decoded.operations.len();
        removed += before - after;
        if after < before {
            let bytes = decoded
                .encode()
                .map_err(|err| data_error(format!("内容流重编码失败：{err}")))?;
            doc.change_page_content(*page_id, bytes)
                .map_err(|err| data_error(format!("替换页面内容流失败：{err}")))?;
        }
    }
    let mut visited = HashSet::new();
    let mut forms = Vec::new();
    for page_id in pages.values() {
        let resources = page_resources(&doc, *page_id);
        collect_form_ids(&doc, resources, &mut visited, &mut forms);
    }
    for form_id in forms {
        let data = {
            let Ok(object) = doc.get_object(form_id) else {
                continue;
            };
            let Ok(stream) = object.as_stream() else {
                continue;
            };
            stream
                .decompressed_content()
                .map_err(|err| data_error(format!("Form XObject 解压失败：{err}")))?
        };
        let mut decoded = Content::decode(&data).map_err(|err| data_error(format!("Form 内容流解析失败：{err}")))?;
        let before = decoded.operations.len();
        decoded
            .operations
            .retain(|operation: &Operation| !is_text_show(&operation.operator));
        let after = decoded.operations.len();
        removed += before - after;
        if after < before {
            let bytes = decoded
                .encode()
                .map_err(|err| data_error(format!("Form 内容流重编码失败：{err}")))?;
            let Ok(object) = doc.get_object_mut(form_id) else {
                continue;
            };
            let Ok(stream) = object.as_stream_mut() else {
                continue;
            };
            stream.set_plain_content(bytes);
        }
    }

    // 多内容流页面的旧流会因换入新流而成为不可达对象；剪除它们，避免文字层字节残留在副本中。
    let pruned = doc.prune_objects().len();

    let tmp = unique_temp_path(out)?;
    if let Some(parent) = tmp.parent()
        && !parent.as_os_str().is_empty()
    {
        fs::create_dir_all(parent).map_err(|err| data_error(format!("创建输出目录失败：{err}")))?;
    }
    if let Err(err) = doc.save(&tmp) {
        let _ = fs::remove_file(&tmp);
        return Err(data_error(format!("写出 PDF 失败：{err}")));
    }
    drop(doc);

    let stripped = match Document::load(&tmp) {
        Ok(stripped) => stripped,
        Err(err) => {
            let _ = fs::remove_file(&tmp);
            return Err(data_error(format!("剥离副本无法重新载入：{err}")));
        }
    };

    let pages_after = stripped.get_pages();
    let boxes_after = page_boxes(&stripped, &pages_after);
    let images_after = image_fingerprints(&stripped, &pages_after);
    let residual = residual_text_ops(&stripped, &pages_after).map_err(data_error)?;
    let mut problems = Vec::new();
    if !residual.is_empty() {
        problems.push(format!("仍有文字绘制算子残留：{}", residual.join("、")));
    }
    if pages_after.len() != page_count {
        problems.push(format!("页数不守恒：{} → {}", page_count, pages_after.len()));
    }
    if boxes_after != boxes_before {
        problems.push("页框不守恒".to_string());
    }
    if images_after != images_before {
        problems.push(format!(
            "图像对象不守恒：{} → {}",
            images_before.len(),
            images_after.len()
        ));
    }
    if !problems.is_empty() {
        let _ = fs::remove_file(&tmp);
        return Err(data_error(problems.join("；")));
    }
    drop(stripped);
    let (sha256, bytes) = sha256_file(&tmp).map_err(|err| data_error(format!("剥离副本哈希失败：{err}")))?;
    fs::rename(&tmp, out).map_err(|err| data_error(format!("落盘失败 {}：{err}", rel(root, out))))?;
    let mut outcome = Outcome::new(json!({}));
    insert_data(&mut outcome, "pdf", json!(rel(root, pdf)));
    insert_data(&mut outcome, "out", json!(rel(root, out)));
    insert_data(&mut outcome, "pdf_pages", json!(page_count));
    insert_data(&mut outcome, "text_ops_removed", json!(removed));
    insert_data(&mut outcome, "images", json!(images_before.len()));
    insert_data(&mut outcome, "boxes_preserved", json!(true));
    insert_data(&mut outcome, "objects_pruned", json!(pruned));
    insert_data(&mut outcome, "residual_text_ops", json!(0));
    insert_data(&mut outcome, "sha256", json!(sha256));
    insert_data(&mut outcome, "bytes", json!(bytes));
    Ok(outcome)
}

// ---------------------------------------------------------------------------
// 投影
// ---------------------------------------------------------------------------

#[derive(Debug, Clone)]
struct FlowRecord {
    from_scan_page: u32,
    to_scan_page: u32,
    text: String,
}

impl FlowRecord {
    fn to_json(&self) -> Value {
        json!({
            "from_scan_page": self.from_scan_page,
            "to_scan_page": self.to_scan_page,
            "text": self.text,
        })
    }
}

fn strip_line_hyphen(line: &str) -> Option<String> {
    let trimmed = line.trim_end();
    let mut chars = trimmed.chars();
    let last = chars.next_back()?;
    let hyphen = matches!(last, '-' | '\u{00AD}' | '\u{2010}' | '\u{2011}');
    if !hyphen {
        return None;
    }
    let rest = trimmed[..trimmed.len() - last.len_utf8()].to_string();
    Some(rest)
}

fn join_lines_dehyphenated(lines: &[&str]) -> String {
    let mut text = String::new();
    let mut pending_hyphen: Option<String> = None;
    for line in lines {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        if let Some(prefix) = pending_hyphen.take() {
            let first = line.chars().next().unwrap_or(' ');
            if first.is_lowercase() && first.is_alphabetic() {
                text.push_str(prefix.trim_end_matches(['-', '\u{00AD}', '\u{2010}', '\u{2011}']));
            } else {
                text.push_str(&prefix);
            }
            text.push_str(line);
            continue;
        }
        if let Some(prefix) = strip_line_hyphen(line) {
            if !text.is_empty() {
                text.push(' ');
            }
            pending_hyphen = Some(prefix);
            continue;
        }
        if text.is_empty() {
            text.push_str(line);
        } else {
            text.push(' ');
            text.push_str(line);
        }
    }
    if let Some(prefix) = pending_hyphen {
        if !text.is_empty() {
            text.push(' ');
        }
        text.push_str(&prefix);
    }
    text
}

fn parse_page_record(value: &Value, path: &str, index: usize) -> Result<(u32, String, String), AppError> {
    let Some(object) = value.as_object() else {
        return Err(data_error(format!("{path}:{index}: 行不是 JSON 对象")));
    };
    let scan_page = object
        .get("scan_page")
        .and_then(Value::as_u64)
        .ok_or_else(|| data_error(format!("{path}:{index}: 缺 scan_page")))?;
    let status = object
        .get("status")
        .and_then(Value::as_str)
        .ok_or_else(|| data_error(format!("{path}:{index}: 缺 status")))?;
    let text = object
        .get("text")
        .and_then(Value::as_str)
        .ok_or_else(|| data_error(format!("{path}:{index}: 缺 text")))?;
    let scan_page = u32::try_from(scan_page).map_err(|_| data_error(format!("{path}:{index}: scan_page 溢出")))?;
    if scan_page == 0 {
        return Err(data_error(format!("{path}:{index}: scan_page 须从 1 起")));
    }
    if !PAGE_STATUSES.contains(&status) {
        return Err(data_error(format!("{path}:{index}: 未知 status {status}")));
    }
    Ok((scan_page, status.to_string(), text.to_string()))
}

fn project_cmd(pages_path: &Path, out: &Path, root: &Path) -> Result<Outcome, AppError> {
    if !pages_path.is_file() {
        return Err(AppError::Missing(format!(
            "pages.jsonl 不存在：{}",
            rel(root, pages_path)
        )));
    }
    let content = fs::read_to_string(pages_path)
        .map_err(|err| data_error(format!("读取 {} 失败：{err}", rel(root, pages_path))))?;
    let relpath = rel(root, pages_path);
    let mut records = Vec::new();
    for (index, line) in content.lines().enumerate() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        let value: Value = serde_json::from_str(line)
            .map_err(|err| data_error(format!("{relpath}:{}: 非法 JSON：{err}", index + 1)))?;
        records.push(parse_page_record(&value, &relpath, index + 1)?);
    }
    if records.is_empty() {
        return Err(data_error(format!("{relpath}: 无页面记录")));
    }
    records.sort_by_key(|record| record.0);
    let mut gaps: Vec<String> = Vec::new();
    for pair in records.windows(2) {
        if pair[0].0 == pair[1].0 {
            return Err(data_error(format!("{relpath}: 重复 scan_page {}", pair[0].0)));
        }
        if pair[0].0.saturating_add(1) != pair[1].0 {
            gaps.push(format!("{}→{}", pair[0].0, pair[1].0));
        }
    }
    if !gaps.is_empty() {
        // 页序不连续即拒绝投影：投影以「上一段末页 + 1」为跨页合并条件，缺页会静默分段。
        let mut outcome = Outcome::new(json!({}));
        let shown = gaps.iter().take(10).cloned().collect::<Vec<_>>().join("、");
        let tail = if gaps.len() > 10 {
            format!("……另有 {} 处断点", gaps.len() - 10)
        } else {
            String::new()
        };
        outcome.err(
            "E_WIT_PAGE_SEQ",
            format!("{relpath}: scan_page 不连续（{shown}{tail}），须逐页连续后再投影"),
        );
        insert_data(&mut outcome, "pages", json!(records.len()));
        insert_data(&mut outcome, "records", json!(0));
        insert_data(&mut outcome, "out", json!(rel(root, out)));
        insert_data(&mut outcome, "written", json!(false));
        return Ok(outcome);
    }
    let mut flows: Vec<FlowRecord> = Vec::new();
    for (scan_page, status, page_text) in &records {
        let lines: Vec<&str> = page_text.lines().collect();
        let joined = join_lines_dehyphenated(&lines);
        if status != "ok" || joined.is_empty() {
            continue;
        }
        match flows.last_mut() {
            Some(flow) if flow.to_scan_page + 1 == *scan_page => {
                let first = joined.chars().next().unwrap_or(' ');
                let last = flow.text.chars().last().unwrap_or(' ');
                let terminal = is_terminal(last) || matches!(last, '"' | '\'' | '”' | '’' | ')' | ']' | '}');
                if !terminal && first.is_lowercase() {
                    if let Some(prefix) = strip_line_hyphen(&flow.text) {
                        if first.is_alphabetic() {
                            flow.text = prefix;
                        } else {
                            flow.text.push(' ');
                        }
                    } else {
                        flow.text.push(' ');
                    }
                    flow.text.push_str(&joined);
                    flow.to_scan_page = *scan_page;
                } else {
                    flows.push(FlowRecord {
                        from_scan_page: *scan_page,
                        to_scan_page: *scan_page,
                        text: joined,
                    });
                }
            }
            _ => flows.push(FlowRecord {
                from_scan_page: *scan_page,
                to_scan_page: *scan_page,
                text: joined,
            }),
        }
    }
    let mut output = String::new();
    for flow in &flows {
        output.push_str(&serde_json::to_string(&flow.to_json()).map_err(|err| data_error(err.to_string()))?);
        output.push('\n');
    }
    let mut outcome = Outcome::new(json!({}));
    insert_data(&mut outcome, "pages", json!(records.len()));
    insert_data(&mut outcome, "records", json!(flows.len()));
    insert_data(&mut outcome, "out", json!(rel(root, out)));
    if !outcome.is_ok() {
        insert_data(&mut outcome, "written", json!(false));
        return Ok(outcome);
    }
    write_atomic(out, output.as_bytes()).map_err(|err| data_error(format!("写 {} 失败：{err}", rel(root, out))))?;
    insert_data(&mut outcome, "written", json!(true));
    insert_data(&mut outcome, "bytes", json!(output.len()));
    Ok(outcome)
}

// ---------------------------------------------------------------------------
// 登记校验
// ---------------------------------------------------------------------------

struct RegistryContext<'a> {
    root: &'a Path,
}

struct RegisteredFiles {
    textfree: BTreeMap<String, String>,
    pages: BTreeMap<String, String>,
    /// 已登记剥离副本的绝对路径，供 `--textfree` 抽检核对归属。
    textfree_paths: Vec<PathBuf>,
}

fn is_sha256_hex(text: &str) -> bool {
    text.len() == 64
        && text.bytes().all(|byte| byte.is_ascii_hexdigit())
        && text.bytes().all(|byte| !byte.is_ascii_uppercase())
}

fn check_text_characters(text: &str, label: &str, outcome: &mut Outcome) -> bool {
    let before = outcome.errors.len();
    for (index, character) in text.chars().enumerate() {
        if character == '\n' {
            continue;
        }
        if character.is_control() {
            outcome.err(
                "E_WIT_CONTROL",
                format!("{label}: 第 {index} 个字符为控制字符 U+{:04X}", character as u32),
            );
        } else if is_private_use(character) {
            outcome.err(
                "E_WIT_PUA",
                format!("{label}: 第 {index} 个字符为私用区字符 U+{:04X}", character as u32),
            );
        } else if character == '\u{FFFD}' {
            outcome.err(
                "E_WIT_REPLACEMENT",
                format!("{label}: 第 {index} 个字符为替换符 U+FFFD"),
            );
        }
    }
    outcome.errors.len() == before
}

fn require_object<'a>(
    object: &'a Map<String, Value>,
    key: &str,
    label: &str,
) -> Result<&'a Map<String, Value>, AppError> {
    object
        .get(key)
        .and_then(Value::as_object)
        .ok_or_else(|| data_error(format!("{label}: 缺对象字段 {key}")))
}

fn require_string<'a>(object: &'a Map<String, Value>, key: &str, label: &str) -> Result<&'a str, AppError> {
    object
        .get(key)
        .and_then(Value::as_str)
        .ok_or_else(|| data_error(format!("{label}: 缺字符串字段 {key}")))
}

fn require_u64(object: &Map<String, Value>, key: &str, label: &str) -> Result<u64, AppError> {
    object
        .get(key)
        .and_then(Value::as_u64)
        .ok_or_else(|| data_error(format!("{label}: 缺非负整数字段 {key}")))
}

/// 唯一临时文件路径：`create_new` 占位（防可预测名被抢占或跟随符号链接）。
fn unique_temp_path(out: &Path) -> Result<PathBuf, AppError> {
    let file_name = out.file_name().and_then(|n| n.to_str()).unwrap_or("witness-tmp");
    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_nanos());
    for attempt in 0..16u32 {
        let tmp = out.with_file_name(format!(".{file_name}.tmp-{}-{stamp}-{attempt}", std::process::id()));
        match fs::OpenOptions::new().write(true).create_new(true).open(&tmp) {
            Ok(file) => {
                drop(file);
                return Ok(tmp);
            }
            Err(err) if err.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(err) => return Err(data_error(format!("创建临时文件失败：{err}"))),
        }
    }
    Err(data_error("创建临时文件失败：重名重试超限"))
}

/// 校验注册表路径字符串为安全相对路径，并在 canonicalize 后确认仍位于 `root` 内。
fn safe_join_root(root: &Path, path_text: &str, label: &str, field: &str) -> Result<PathBuf, AppError> {
    if path_text.is_empty() {
        return Err(data_error(format!("{label}: {field} 为空")));
    }
    if path_text.starts_with('/') || path_text.starts_with('\\') || path_text.contains('\\') {
        return Err(data_error(format!("{label}: {field} 须为 POSIX 相对路径：{path_text}")));
    }
    if path_text.chars().any(char::is_control) {
        return Err(data_error(format!("{label}: {field} 含控制字符：{path_text}")));
    }
    if path_text
        .split('/')
        .any(|segment| segment.is_empty() || segment == "." || segment == "..")
    {
        return Err(data_error(format!("{label}: {field} 含非法路径段：{path_text}")));
    }
    let path = root.join(path_text);
    let canonical_root =
        fs::canonicalize(root).map_err(|err| data_error(format!("{label}: 无法解析仓库根目录：{err}")))?;
    // 文件不存在（如已按 ADR-0155 归档）时退回字符串级校验：已排除 `..`／绝对路径／盘符
    // 与控制字符，故 `root.join` 的结果不会逃逸；存在性由调用方按 archived 口径判。
    let Ok(canonical_path) = fs::canonicalize(&path) else {
        return Ok(path);
    };
    if !canonical_path.starts_with(&canonical_root) {
        return Err(data_error(format!("{label}: {field} 逃逸仓库根目录：{path_text}")));
    }
    Ok(path)
}

fn registry_file_path(
    context: &RegistryContext,
    object: &Map<String, Value>,
    dir: &str,
    label: &str,
    extension: &str,
) -> Result<(PathBuf, String), AppError> {
    let path_text = require_string(object, "path", label)?;
    let path = safe_join_root(context.root, path_text, label, "path")?;
    let file_name = path
        .file_name()
        .and_then(|name| name.to_str())
        .ok_or_else(|| data_error(format!("{label}: path 无文件名")))?
        .to_string();
    // 契约条 20：`path` 相对 `--root`，其父目录须以 `dir` 结尾。比对须在同一形态上进行：
    // `path` 已 join 成绝对路径，故先把两侧都规范为斜杠分隔的相对形式再判包含。
    // 契约条 20（2026-12-27 澄清）：`path` 相对 `--root`，且须**位于 `dir` 子树内**
    // （递归包含，而非仅限直属目录）。实际布局为 `textlayer/<copy_id>/pages.jsonl`，
    // 按字面「父目录等于 dir」无法满足任何多副本登记册。
    let rel_path = rel(context.root, &path);
    let dir_norm = dir.trim_matches('/').replace('\\', "/");
    let under_dir = dir_norm.is_empty() || rel_path == dir_norm || rel_path.starts_with(&format!("{dir_norm}/"));
    if !under_dir {
        return Err(data_error(format!(
            "{label}: path 须位于 {dir} 子树内（实际 {rel_path}）"
        )));
    }
    if !file_name.ends_with(extension) {
        return Err(data_error(format!("{label}: path 扩展名须为 {extension}")));
    }
    Ok((path, file_name))
}

fn load_pdf_pages(path: &Path, root: &Path, outcome: &mut Outcome, label: &str) -> Option<u32> {
    match Document::load(path) {
        Ok(doc) => {
            let count = doc.get_pages().len();
            u32::try_from(count).ok()
        }
        Err(err) => {
            outcome.err(
                "E_WIT_PDF_LOAD",
                format!("{label}: 读取 PDF 失败（{}）：{err}", rel(root, path)),
            );
            None
        }
    }
}

fn check_pages_file(
    path: &Path,
    context: &RegistryContext,
    from: u32,
    to: u32,
    expected_records: u64,
    text_layer: &str,
    outcome: &mut Outcome,
) -> usize {
    let label = rel(context.root, path);
    let content = match fs::read_to_string(path) {
        Ok(content) => content,
        Err(err) => {
            outcome.err("E_WIT_FILE", format!("{label}: 读取失败：{err}"));
            return 0;
        }
    };
    let mut count = 0usize;
    let mut expected_page = from;
    for (line_index, line) in content.lines().enumerate() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        count += 1;
        let value: Value = match serde_json::from_str(line) {
            Ok(value) => value,
            Err(err) => {
                outcome.err(
                    "E_WIT_PAGE_JSON",
                    format!("{label}:{}: 非法 JSON：{err}", line_index + 1),
                );
                continue;
            }
        };
        let Some(object) = value.as_object() else {
            outcome.err(
                "E_WIT_PAGE_JSON",
                format!("{label}:{}: 行不是 JSON 对象", line_index + 1),
            );
            continue;
        };
        let page = match require_u64(object, "scan_page", &label) {
            Ok(page) if page >= 1 => match u32::try_from(page) {
                Ok(page) => page,
                Err(_) => {
                    outcome.err(
                        "E_WIT_PAGE_FIELD",
                        format!("{label}:{}: scan_page 超出 u32 范围", line_index + 1),
                    );
                    continue;
                }
            },
            _ => {
                outcome.err(
                    "E_WIT_PAGE_FIELD",
                    format!("{label}:{}: scan_page 缺失或为 0", line_index + 1),
                );
                continue;
            }
        };
        if page != expected_page {
            outcome.err(
                "E_WIT_PAGE_SEQ",
                format!("{label}: 页序不连续：期望 {expected_page}，实际 {page}"),
            );
        }
        expected_page = page.saturating_add(1);
        if page > to {
            outcome.err("E_WIT_PAGE_SEQ", format!("{label}: 页号 {page} 超出上界 {to}"));
        }
        let status = object.get("status").and_then(Value::as_str).unwrap_or("");
        if !PAGE_STATUSES.contains(&status) {
            outcome.err("E_WIT_STATUS", format!("{label}:{page}: 未知 status {status:?}"));
        }
        let text = object.get("text").and_then(Value::as_str).unwrap_or("");
        check_text_characters(text, &format!("{label}:{page}"), outcome);
        let chars = require_u64(object, "chars", &label).unwrap_or(u64::MAX);
        let lines_count = require_u64(object, "lines", &label).unwrap_or(u64::MAX);
        let raw_sha = object.get("raw_sha256").and_then(Value::as_str).unwrap_or("");
        let nfc_sha = object.get("nfc_sha256").and_then(Value::as_str).unwrap_or("");
        let notes = object.get("notes").and_then(Value::as_str).unwrap_or("");
        if !is_sha256_hex(raw_sha) {
            outcome.err(
                "E_WIT_HASH",
                format!("{label}:{page}: raw_sha256 须为 64 位小写十六进制"),
            );
        }
        if !is_sha256_hex(nfc_sha) {
            outcome.err(
                "E_WIT_HASH",
                format!("{label}:{page}: nfc_sha256 须为 64 位小写十六进制"),
            );
        }
        let actual_chars = text.chars().count() as u64;
        if chars != actual_chars {
            outcome.err(
                "E_WIT_CHARS",
                format!("{label}:{page}: chars 声明 {chars}，实测 {actual_chars}"),
            );
        }
        let actual_lines = if text.is_empty() {
            0
        } else {
            text.lines().count() as u64
        };
        if lines_count != actual_lines {
            outcome.err(
                "E_WIT_LINES",
                format!("{label}:{page}: lines 声明 {lines_count}，实测 {actual_lines}"),
            );
        }
        if text.ends_with('\n') {
            outcome.err("E_WIT_LINES", format!("{label}:{page}: text 不得以换行结尾"));
        }
        let normalized: String = text.nfc().collect();
        if normalized != text {
            outcome.err("E_WIT_NFC", format!("{label}:{page}: text 不是 NFC 归一化形式"));
        }
        if sha256_text(text) != nfc_sha {
            outcome.err("E_WIT_HASH", format!("{label}:{page}: nfc_sha256 与 text 不符"));
        }
        match status {
            "ok" if text.trim().is_empty() => {
                outcome.err("E_WIT_STATUS", format!("{label}:{page}: status=ok 但 text 为空"));
            }
            "empty" if !text.is_empty() => {
                outcome.err("E_WIT_STATUS", format!("{label}:{page}: status=empty 但 text 非空"));
            }
            "garbage" if notes.trim().is_empty() => {
                outcome.err(
                    "E_WIT_STATUS",
                    format!("{label}:{page}: status=garbage 须在 notes 记原因"),
                );
            }
            _ => {}
        }
        if text_layer == "no" && status != "empty" {
            outcome.err(
                "E_WIT_TEXTLAYER",
                format!("{label}:{page}: text_layer=no 但页状态为 {status}"),
            );
        }
    }
    if expected_page != to.saturating_add(1) {
        outcome.err(
            "E_WIT_PAGE_SEQ",
            format!(
                "{label}: 页序未覆盖 {from}–{to}（最后为 {}）",
                expected_page.saturating_sub(1)
            ),
        );
    }
    if count as u64 != expected_records {
        outcome.err(
            "E_WIT_PAGES_COUNT",
            format!("{label}: 记录数 {count} 与登记 {expected_records} 不符"),
        );
    }
    count
}

/// 递归收集目录下指定扩展名的文件，键为**相对 `root` 的斜杠路径**（契约条 34 互查用）。
///
/// 实际布局为 `textlayer/<copy_id>/pages.jsonl` 与 `textfree/*.pdf`（后者平铺），
/// 故须递归；按键用相对路径才能与登记侧（按相对路径判重）同尺度比。
fn directory_files(dir: &Path, extension: &str, root: &Path, outcome: &mut Outcome) -> BTreeMap<String, ()> {
    let mut files = BTreeMap::new();
    if !dir.is_dir() {
        return files;
    }
    let mut found: Vec<PathBuf> = Vec::new();
    crate::util::collect_files(dir, extension, &mut found);
    for path in found {
        files.insert(rel(root, &path), ());
    }
    let _ = outcome;
    files
}

/// 由现有登记册重塑为契约条 12／19／20 规定的 schema（086）。
///
/// **只重塑形态，不改事实**：`source_sha256`、`textfree.sha256`、页数、`archive_path` 等
/// 原值原样搬运；新增 `textfree_dir`／`pages_dir`／`source` 对象／`scope`／`pages` 对象。
/// 非契约字段（`role`／`producer`／`calibration`／`status_counts`／`evidence` 等）保留。
fn registry_cmd(input: &Path, target: &Path, root: &Path) -> Result<Outcome, AppError> {
    let text = crate::util::read_text(input, &rel(root, input))?;
    let old: Value = serde_json::from_str(&text).map_err(|err| data_error(format!("登记册解析失败：{err}")))?;
    let obj = old.as_object().ok_or_else(|| data_error("登记册顶层须为 JSON 对象"))?;

    let copies = obj
        .get("copies")
        .and_then(Value::as_array)
        .ok_or_else(|| data_error("登记册缺 copies 数组"))?;
    if copies.is_empty() {
        return Err(data_error("登记册 copies 为空"));
    }

    // 目录：优先取原字段，否则由各条目路径推导（与 check 的容错口径一致）
    let textfree_dir = obj
        .get("textfree_dir")
        .and_then(Value::as_str)
        .map(ToString::to_string)
        .or_else(|| derive_dir_from_map(obj, "textfree"))
        .ok_or_else(|| data_error("无法确定 textfree_dir（原字段缺失且条目 path 无法推导）"))?;
    let pages_dir = obj
        .get("pages_dir")
        .and_then(Value::as_str)
        .map(ToString::to_string)
        .or_else(|| derive_dir_from_map(obj, "pages"))
        .unwrap_or_else(|| "baseline/witnesses/textlayer".to_string());

    let mut new_copies = Vec::with_capacity(copies.len());
    let mut problems: Vec<String> = Vec::new();
    let mut full_count = 0usize;
    let mut no_layer = 0usize;
    let mut registered_ids: HashSet<String> = HashSet::new();
    let mut registered_textfree: HashSet<String> = HashSet::new();
    // 2026-12-30 审计 C-09：`excluded` 是“盘上有副本但不纳入 copies”的显式裁定，
    // 补登扫描必须跳过，否则 `vol4_1934_spread` 会被同时写进 copies 与 excluded
    // 并带上与 sources.json 相反的 role/text_layer。
    let excluded_ids: HashSet<String> = obj
        .get("excluded")
        .and_then(Value::as_array)
        .map(|items| {
            items
                .iter()
                .filter_map(|item| item.get("copy_id").and_then(Value::as_str))
                .map(ToString::to_string)
                .collect()
        })
        .unwrap_or_default();

    for (index, copy) in copies.iter().enumerate() {
        let Some(c) = copy.as_object() else {
            problems.push(format!("#{index}: copies[] 元素非对象"));
            continue;
        };
        let label = format!("#{index}");
        let copy_id = c.get("copy_id").and_then(Value::as_str).unwrap_or("");
        if copy_id.is_empty() {
            problems.push(format!("{label}: 缺 copy_id"));
        }
        let volume = c.get("volume").and_then(Value::as_u64).unwrap_or(0);
        let text_layer = c.get("text_layer").and_then(Value::as_str).unwrap_or("yes");
        if text_layer == "no" {
            no_layer += 1;
        }

        // pdf_pages：原 `pages` 若为整数即为页数
        let pdf_pages = c
            .get("pages")
            .and_then(Value::as_u64)
            .or_else(|| {
                c.get("textfree")
                    .and_then(|t| t.get("pdf_pages"))
                    .and_then(Value::as_u64)
            })
            .unwrap_or(0);

        // source 对象：由 source_file / source_sha256 包装
        let source_path = c
            .get("source_file")
            .and_then(Value::as_str)
            .or_else(|| c.get("source").and_then(|s| s.get("path")).and_then(Value::as_str))
            .unwrap_or("");
        let source_sha = c
            .get("source_sha256")
            .and_then(Value::as_str)
            .or_else(|| c.get("source").and_then(|s| s.get("sha256")).and_then(Value::as_str))
            .unwrap_or("");
        let source = json!({"path": source_path, "sha256": source_sha, "pdf_pages": pdf_pages});

        // textfree 对象：保留原有全部子字段（含 bytes／sha256_source 等），确保 pdf_pages 齐备
        let mut textfree = c
            .get("textfree")
            .and_then(Value::as_object)
            .cloned()
            .unwrap_or_default();
        textfree.entry("pdf_pages".to_string()).or_insert(json!(pdf_pages));

        // pages 对象（契约条 19）：path 取 archive_path；records 取 status_counts 之和或页数。
        //
        // 注意：`page_label_start` 是**原书印刷页码起点**（如 46），不是扫描页序号；
        // 扫描页恒从 1 起。故 from_scan_page 取 1，to = records。
        let records = c
            .get("status_counts")
            .and_then(Value::as_object)
            .map(|m| m.values().filter_map(Value::as_u64).sum::<u64>())
            .filter(|n| *n > 0)
            .unwrap_or(pdf_pages);
        let from = c
            .get("pages")
            .and_then(|p| p.get("from_scan_page"))
            .and_then(Value::as_u64)
            .unwrap_or(1);
        let to = from.saturating_add(records).saturating_sub(1);
        // scope：records 覆盖 1..=pdf_pages 即 full，否则 sample
        let full_cover = from == 1 && records == pdf_pages && pdf_pages > 0;
        let scope = if full_cover { "full" } else { "sample" };
        if full_cover {
            full_count += 1;
        }
        if !full_cover && text_layer == "yes" {
            problems.push(format!(
                "{label}({copy_id}): records={records} pdf_pages={pdf_pages} from={from} 未全覆盖，记 sample"
            ));
        }
        let pages_path = c
            .get("archive_path")
            .and_then(Value::as_str)
            .or_else(|| c.get("pages").and_then(|p| p.get("path")).and_then(Value::as_str))
            .unwrap_or("");
        let pages = if text_layer == "no" {
            // 无文本层副本按契约条 32／ADR-0150 条 2.4 不要求 pages 对象
            Value::Null
        } else {
            json!({
                "path": pages_path,
                "records": records,
                "from_scan_page": from,
                "to_scan_page": to,
            })
        };

        let mut out = c.clone();
        out.insert("copy_id".to_string(), json!(copy_id));
        out.insert("volume".to_string(), json!(volume));
        out.insert("scope".to_string(), json!(scope));
        out.insert("source".to_string(), source);
        out.insert("textfree".to_string(), Value::Object(textfree));
        out.insert("pages".to_string(), pages);
        out.insert("text_layer".to_string(), json!(text_layer));
        out.remove("source_file");
        out.remove("source_sha256");
        out.remove("archive_path");
        registered_ids.insert(copy_id.to_string());
        if let Some(path) = out.get("textfree").and_then(|t| t.get("path")).and_then(Value::as_str) {
            registered_textfree.insert(path.replace('\\', "/"));
        }
        new_copies.push(Value::Object(out));
    }

    // 目录互查补登（契约条 34：盘上每个 `.pdf` 都必须登记）。
    // 实测旧 registry 漏登 3 本 `strip=no-op` 的副本（无文本层，不产 pages.jsonl）。
    // 补登时以**实测**填 source（原件路径与 SHA-256 现场计算），不以空值占位。
    let textfree_abs = root.join(&textfree_dir);
    let mut disk_pdfs: Vec<PathBuf> = Vec::new();
    crate::util::collect_files(&textfree_abs, "pdf", &mut disk_pdfs);
    let mut adopted = 0usize;
    for path in disk_pdfs {
        let rel_key = rel(root, &path);
        if registered_textfree.contains(&rel_key) {
            continue;
        }
        let Some(stem) = path.file_stem().and_then(|s| s.to_str()) else {
            continue;
        };
        if registered_ids.contains(stem) || excluded_ids.contains(stem) {
            continue;
        }
        // 原件路径解析：底本在 `_sources/` 根，对校在 `_sources/alt/vol<N>/`
        let volume = stem
            .strip_prefix("vol")
            .and_then(|rest| rest.split('_').next())
            .and_then(|v| v.parse::<u64>().ok())
            .unwrap_or(0);
        let candidates = [
            format!("_sources/{stem}.pdf"),
            format!("_sources/alt/vol{volume}/{stem}.pdf"),
        ];
        let mut source_rel = String::new();
        let mut source_sha = String::new();
        let mut source_pages = 0u64;
        for candidate in &candidates {
            let abs = root.join(candidate);
            if !abs.is_file() {
                continue;
            }
            source_rel = candidate.clone();
            let (sha, _) = sha256_file(&abs).map_err(|err| data_error(format!("补登源哈希失败 {candidate}：{err}")))?;
            source_sha = sha;
            if let Ok(doc) = Document::load(&abs) {
                source_pages = u64::try_from(doc.get_pages().len()).unwrap_or(0);
            }
            break;
        }
        if source_rel.is_empty() {
            problems.push(format!("{rel_key}: 补登时未找到原件，source 留空待人工核"));
        }
        let (sha, bytes) = sha256_file(&path).map_err(|err| data_error(format!("补登哈希失败 {}：{err}", rel_key)))?;
        new_copies.push(json!({
            "copy_id": stem,
            "volume": volume,
            "scope": "full",
            "role": "alt",
            "source": {"path": source_rel, "sha256": source_sha, "pdf_pages": source_pages},
            "textfree": {"path": rel_key, "sha256": sha, "pdf_pages": source_pages, "bytes": bytes},
            "pages": Value::Null,
            "text_layer": "no",
            "adopted_from_disk": true,
            "adoption_note": "086 目录互查补登：盘上有剥离副本但旧 registry 未登记（无文本层，strip=no-op）；source 取实测",
        }));
        adopted += 1;
    }

    let mut new_obj = obj.clone();
    new_obj.insert("schema".to_string(), json!(REGISTRY_SCHEMA));
    new_obj.insert("textfree_dir".to_string(), json!(textfree_dir));
    new_obj.insert("pages_dir".to_string(), json!(pages_dir));
    new_obj.insert("copies".to_string(), Value::Array(new_copies.clone()));
    new_obj.remove("field_notes");
    let rendered = serde_json::to_string_pretty(&Value::Object(new_obj))
        .map_err(|err| data_error(format!("重塑结果序列化失败：{err}")))?;

    crate::util::write_atomic(target, rendered.as_bytes())
        .map_err(|err| data_error(format!("写入失败 {}：{err}", rel(root, target))))?;

    let mut outcome = Outcome::new(json!({}));
    insert_data(&mut outcome, "copies", json!(new_copies.len()));
    insert_data(&mut outcome, "adopted_from_disk", json!(adopted));
    insert_data(&mut outcome, "scope_full", json!(full_count));
    insert_data(&mut outcome, "text_layer_no", json!(no_layer));
    insert_data(&mut outcome, "textfree_dir", json!(textfree_dir));
    insert_data(&mut outcome, "pages_dir", json!(pages_dir));
    insert_data(&mut outcome, "out", json!(rel(root, target)));
    for problem in &problems {
        outcome.warn("W_WIT_REGISTRY", problem.clone());
    }
    Ok(outcome)
}

/// 由各条目 `<field>.path` 推导公共目录前缀（registry 重塑用）。
fn derive_dir_from_map(registry: &Map<String, Value>, field: &str) -> Option<String> {
    let copies = registry.get("copies").and_then(Value::as_array)?;
    let mut paths: Vec<&str> = copies
        .iter()
        .filter_map(|copy| copy.get(field)?.get("path")?.as_str())
        .collect();
    // pages 字段在旧 schema 里不存在，退回 archive_path
    if paths.is_empty() && field == "pages" {
        paths = copies
            .iter()
            .filter_map(|copy| copy.get("archive_path")?.as_str())
            .collect();
    }
    let first = paths.first()?;
    let mut prefix = first.to_string();
    while let Some(pos) = prefix.rfind('/') {
        prefix.truncate(pos);
        if paths.iter().all(|p| p.starts_with(&format!("{prefix}/"))) {
            return Some(prefix);
        }
        if prefix.is_empty() {
            break;
        }
    }
    None
}

/// `textfree.path` → 归档 tar 成员路径：去掉 `_sources/` 前缀、统一 `/`。
fn archive_member_path(path_text: &str) -> String {
    let normalized = path_text.replace('\\', "/");
    normalized.strip_prefix("_sources/").unwrap_or(&normalized).to_string()
}

/// `source.path` → 正本归档 tar 成员名（归档按文件名平铺）。
fn original_member_path(path_text: &str) -> String {
    path_text.rsplit(['/', '\\']).next().unwrap_or(path_text).to_string()
}

fn tar_field_string(field: &[u8]) -> String {
    let end = field.iter().position(|b| *b == 0).unwrap_or(field.len());
    String::from_utf8_lossy(&field[..end]).into_owned()
}

/// 解析 tar 数值字段：八进制 ASCII（去空格／NUL）或 GNU base-256。
fn tar_number(field: &[u8]) -> Result<u64, String> {
    if field.first().is_some_and(|b| b & 0x80 != 0) {
        let mut value = u64::from(field[0] & 0x7f);
        for byte in &field[1..] {
            value = value
                .checked_shl(8)
                .and_then(|shifted| shifted.checked_add(u64::from(*byte)))
                .ok_or_else(|| "tar 数值溢出".to_string())?;
        }
        return Ok(value);
    }
    let text: String = field.iter().map(|byte| *byte as char).collect();
    let text = text.trim_matches(|ch| ch == '\0' || ch == ' ');
    if text.is_empty() {
        return Ok(0);
    }
    u64::from_str_radix(text, 8).map_err(|_| format!("tar 数值字段非法：{text:?}"))
}

fn skip_archive_bytes(reader: &mut BufReader<File>, count: u64) -> Result<(), String> {
    let mut remaining = count;
    let mut buf = [0u8; 8192];
    while remaining > 0 {
        let take = remaining.min(buf.len() as u64) as usize;
        reader
            .read_exact(&mut buf[..take])
            .map_err(|err| format!("跳过归档数据失败：{err}"))?;
        remaining -= take as u64;
    }
    Ok(())
}

/// 顺序扫描 tar 包，对 `wanted` 成员流式计算 SHA-256（返回 成员→(sha256, 字节数)）。
///
/// 支持 POSIX ustar（含 prefix）、GNU 长文件名（`L`）与 PAX 头（`x`／`g`，跳过数据）；
/// 校验头校验和（无符号或带符号两种口径），截断或字段非法一律报错。
pub(crate) fn tar_member_sha256(
    path: &Path,
    wanted: &HashSet<String>,
) -> Result<HashMap<String, (String, u64)>, String> {
    use sha2::{Digest, Sha256};
    let file = File::open(path).map_err(|err| format!("无法打开：{err}"))?;
    let total = file.metadata().map_err(|err| format!("无法读取元数据：{err}"))?.len();
    let mut reader = BufReader::new(file);
    let mut pos = 0u64;
    let mut pending_long_name: Option<String> = None;
    let mut out = HashMap::new();
    let mut header = [0u8; 512];
    let mut buf = vec![0u8; 64 * 1024];
    loop {
        if pos + 512 > total {
            return Err(format!("归档包截断于偏移 {pos}（缺 512 字节块）"));
        }
        reader
            .read_exact(&mut header)
            .map_err(|err| format!("读取归档头失败：{err}"))?;
        pos += 512;
        if header.iter().all(|byte| *byte == 0) {
            break;
        }
        let stored = tar_number(&header[148..156])?;
        let mut unsigned = 0u64;
        let mut signed = 0i64;
        for (index, byte) in header.iter().enumerate() {
            let value = if (148..156).contains(&index) { b' ' } else { *byte };
            unsigned += u64::from(value);
            signed += i64::from(value as i8);
        }
        if stored != unsigned && stored as i64 != signed {
            return Err(format!("归档头校验和不符（偏移 {}）", pos - 512));
        }
        let size = tar_number(&header[124..136])?;
        let typeflag = header[156];
        let padded = size.checked_add(511).ok_or_else(|| "归档成员过大".to_string())? / 512 * 512;
        let mut name = tar_field_string(&header[0..100]);
        if header[257..263].starts_with(b"ustar") {
            let prefix = tar_field_string(&header[345..500]);
            if !prefix.is_empty() {
                name = format!("{prefix}/{name}");
            }
        }
        if typeflag == b'L' {
            if size > 1024 * 1024 {
                return Err(format!("GNU 长文件名异常（{size} 字节）"));
            }
            let mut data = vec![0u8; size as usize];
            reader
                .read_exact(&mut data)
                .map_err(|err| format!("读取长文件名失败：{err}"))?;
            pos += size;
            pending_long_name = Some(tar_field_string(&data));
            skip_archive_bytes(&mut reader, padded - size)?;
            pos += padded - size;
            continue;
        }
        if typeflag == b'0' || typeflag == 0 {
            if let Some(long) = pending_long_name.take() {
                name = long;
            }
            if wanted.contains(&name) {
                let mut hasher = Sha256::new();
                let mut remaining = size;
                while remaining > 0 {
                    let take = remaining.min(buf.len() as u64) as usize;
                    reader
                        .read_exact(&mut buf[..take])
                        .map_err(|err| format!("读取归档成员失败：{err}"))?;
                    hasher.update(&buf[..take]);
                    remaining -= take as u64;
                }
                let digest: String = hasher.finalize().iter().map(|byte| format!("{byte:02x}")).collect();
                out.insert(name, (digest, size));
                skip_archive_bytes(&mut reader, padded - size)?;
                pos += padded;
                continue;
            }
        }
        skip_archive_bytes(&mut reader, padded)?;
        pos += padded;
    }
    Ok(out)
}

fn check_cmd(
    registry_path: &Path,
    root: &Path,
    textfree_audit: Option<&Path>,
    original: Option<&Path>,
    archive: Option<&Path>,
    originals_archive: Option<&Path>,
) -> Result<Outcome, AppError> {
    if !registry_path.is_file() {
        return Err(AppError::Missing(format!("登记册不存在：{}", rel(root, registry_path))));
    }
    if let Some(path) = textfree_audit
        && !path.is_file()
    {
        return Err(AppError::Missing(format!("抽检副本不存在：{}", rel(root, path))));
    }
    if let Some(path) = original
        && !path.is_file()
    {
        return Err(AppError::Missing(format!("对照原件不存在：{}", rel(root, path))));
    }
    if let Some(path) = archive
        && !path.is_file()
    {
        return Err(AppError::Missing(format!("归档包不存在：{}", rel(root, path))));
    }
    if let Some(path) = originals_archive
        && !path.is_file()
    {
        return Err(AppError::Missing(format!("正本归档包不存在：{}", rel(root, path))));
    }
    if original.is_some() && textfree_audit.is_none() {
        return Err(data_error("--original 须与 --textfree 同用：页框比对以抽检副本为对象"));
    }
    let content = fs::read_to_string(registry_path).map_err(|err| data_error(format!("读取登记册失败：{err}")))?;
    let value: Value = serde_json::from_str(&content).map_err(|err| data_error(format!("登记册非法 JSON：{err}")))?;
    let relpath = rel(root, registry_path);
    let Some(registry) = value.as_object() else {
        return Err(data_error("登记册顶层须为 JSON 对象"));
    };
    let schema = registry.get("schema").and_then(Value::as_str).unwrap_or("");
    if schema != REGISTRY_SCHEMA {
        return Err(data_error(format!(
            "登记册 schema 须为 {REGISTRY_SCHEMA}，实际 {schema:?}"
        )));
    }
    let textfree_dir = require_string(registry, "textfree_dir", &relpath)?.to_string();
    let pages_dir = require_string(registry, "pages_dir", &relpath)?.to_string();
    let Some(copies) = registry.get("copies").and_then(Value::as_array) else {
        return Err(data_error("登记册缺 copies 数组"));
    };
    if copies.is_empty() {
        return Err(data_error("登记册 copies 为空"));
    }
    // 归档包（tar）索引：只对明文不在盘上的 textfree 条目流式计算 SHA-256（一次顺序扫描）。
    let archive_index: Option<HashMap<String, (String, u64)>> = match archive {
        Some(path) => {
            let mut wanted = HashSet::new();
            for copy in copies {
                let Some(object) = copy.as_object() else {
                    continue;
                };
                let Some(path_text) = object
                    .get("textfree")
                    .and_then(Value::as_object)
                    .and_then(|textfree| textfree.get("path"))
                    .and_then(Value::as_str)
                else {
                    continue;
                };
                if !root.join(path_text).is_file() {
                    wanted.insert(archive_member_path(path_text));
                }
            }
            let index = tar_member_sha256(path, &wanted)
                .map_err(|err| data_error(format!("归档包读取失败（{}）：{err}", rel(root, path))))?;
            Some(index)
        }
        None => None,
    };
    let mut archive_verified = 0usize;
    let originals_index: Option<HashMap<String, (String, u64)>> = match originals_archive {
        Some(path) => {
            let mut wanted = HashSet::new();
            for copy in copies {
                let Some(object) = copy.as_object() else {
                    continue;
                };
                let Some(path_text) = object
                    .get("source")
                    .and_then(Value::as_object)
                    .and_then(|source| source.get("path"))
                    .and_then(Value::as_str)
                else {
                    continue;
                };
                if !root.join(path_text).is_file() {
                    wanted.insert(original_member_path(path_text));
                }
            }
            let index = tar_member_sha256(path, &wanted)
                .map_err(|err| data_error(format!("正本归档包读取失败（{}）：{err}", rel(root, path))))?;
            Some(index)
        }
        None => None,
    };
    let mut originals_verified = 0usize;
    let context = RegistryContext { root };
    let mut outcome = Outcome::new(json!({}));
    let mut registered = RegisteredFiles {
        textfree: BTreeMap::new(),
        pages: BTreeMap::new(),
        textfree_paths: Vec::new(),
    };
    let mut copy_ids = HashSet::new();
    let mut statuses: BTreeMap<String, usize> = BTreeMap::new();
    let mut pages_total = 0usize;
    for (index, copy) in copies.iter().enumerate() {
        let label = format!("{relpath}#{index}");
        let Some(object) = copy.as_object() else {
            outcome.err("E_WIT_REG_OBJECT", format!("{label}: copy 须为对象"));
            continue;
        };
        let copy_id = object.get("copy_id").and_then(Value::as_str).unwrap_or("");
        if copy_id.trim().is_empty() {
            outcome.err("E_WIT_REG_COPY", format!("{label}: 缺 copy_id"));
            continue;
        }
        if !copy_ids.insert(copy_id.to_string()) {
            outcome.err("E_WIT_REG_DUP", format!("{label}: copy_id 重复 {copy_id}"));
        }
        let volume = require_u64(object, "volume", &label).unwrap_or(0);
        if !(1..=8).contains(&volume) {
            outcome.err("E_WIT_REG_COPY", format!("{label}: volume 须在 1–8，实际 {volume}"));
        }
        let scope = object.get("scope").and_then(Value::as_str).unwrap_or("");
        if scope != "full" && scope != "sample" {
            outcome.err(
                "E_WIT_SCOPE",
                format!("{label}: scope 须为 full/sample，实际 {scope:?}"),
            );
        }
        let text_layer = object.get("text_layer").and_then(Value::as_str).unwrap_or("");
        if text_layer != "yes" && text_layer != "no" {
            outcome.err("E_WIT_TEXTLAYER", format!("{label}: text_layer 须为 yes/no"));
        }
        let source = match require_object(object, "source", &label) {
            Ok(source) => source,
            Err(err) => {
                outcome.err("E_WIT_REG_FIELD", err.message().to_string());
                continue;
            }
        };
        let textfree = match require_object(object, "textfree", &label) {
            Ok(textfree) => textfree,
            Err(err) => {
                outcome.err("E_WIT_REG_FIELD", err.message().to_string());
                continue;
            }
        };
        // 无文本层副本（strip=no-op）按契约条 32 与 ADR-0150 条 2.4 **不要求 `pages` 对象**：
        // 其 `pages` 为 null，只登记 `textfree` 以便目录互查（否则盘上该件必被判未登记）。
        let pages_object = if text_layer == "no" {
            None
        } else {
            match require_object(object, "pages", &label) {
                Ok(pages_object) => Some(pages_object),
                Err(err) => {
                    outcome.err("E_WIT_REG_FIELD", err.message().to_string());
                    continue;
                }
            }
        };
        let source_path_text = require_string(source, "path", &label).unwrap_or("");
        let source_path = match safe_join_root(root, source_path_text, &label, "source.path") {
            Ok(path) => path,
            Err(err) => {
                outcome.err("E_WIT_PATH", err.message().to_string());
                continue;
            }
        };
        let source_sha = require_string(source, "sha256", &label).unwrap_or("");
        if !source_path.is_file() {
            if let Some(index) = &originals_index {
                let member = original_member_path(source_path_text);
                match index.get(&member) {
                    Some((sha, bytes)) => {
                        if sha != source_sha {
                            outcome.err(
                                "E_WIT_SHA",
                                format!("{label}: 正本归档成员 source.sha256 与实测不符（{member}，{bytes} 字节）"),
                            );
                        } else {
                            originals_verified += 1;
                        }
                    }
                    None => outcome.err("E_WIT_FILE", format!("{label}: 正本归档包缺成员 {member}")),
                }
            } else {
                outcome.err("E_WIT_FILE", format!("{label}: 源 PDF 不存在：{source_path_text}"));
            }
        }
        let textfree_path = match require_string(textfree, "path", &label) {
            Ok(path) => path,
            Err(_) => {
                outcome.err("E_WIT_REG_FIELD", format!("{label}: textfree 缺 path"));
                continue;
            }
        };
        let textfree_file = root.join(textfree_path);
        // 路径与扩展名校验（返回值不再按文件名判重，故只需成功与否）
        if let Err(err) = registry_file_path(&context, textfree, &textfree_dir, &label, ".pdf") {
            outcome.err("E_WIT_PATH", err.message().to_string());
            continue;
        }
        let textfree_sha = require_string(textfree, "sha256", &label).unwrap_or("");
        // 剥离副本已被归档（ADR-0155：明文删除、tar 内保留）：
        // * 给出 `--archive` 时从归档包内校验成员 SHA-256（一次流式扫描，索引已建）；
        // * 未给出时维持原行为：显式 `W_WIT_ARCHIVED` 告警，不判错。
        if !textfree_file.is_file() {
            if let Some(index) = &archive_index {
                let member = archive_member_path(textfree_path);
                match index.get(&member) {
                    Some((sha, bytes)) => {
                        if sha != textfree_sha {
                            outcome.err(
                                "E_WIT_SHA",
                                format!("{label}: 归档成员 textfree.sha256 与实测不符（{member}，{bytes} 字节）"),
                            );
                        } else {
                            archive_verified += 1;
                        }
                    }
                    None => {
                        outcome.err("E_WIT_FILE", format!("{label}: 归档包缺成员 {member}"));
                    }
                }
            } else {
                outcome.warn(
                    "W_WIT_ARCHIVED",
                    format!("{label}: 剥离副本已归档（明文不存在）：{textfree_path}"),
                );
            }
        }
        // 无文本层副本无 pages 对象：跳过 pages 路径校验与登记，只登 textfree（供互查）。
        let pages_path_text = if let Some(pages_object) = pages_object {
            let path_text = require_string(pages_object, "path", &label).unwrap_or("");
            let pages_file = root.join(path_text);
            if let Err(err) = registry_file_path(&context, pages_object, &pages_dir, &label, ".jsonl") {
                outcome.err("E_WIT_PATH", err.message().to_string());
                continue;
            }
            if !pages_file.is_file() {
                outcome.err("E_WIT_FILE", format!("{label}: pages.jsonl 不存在：{path_text}"));
            }
            if registered
                .pages
                .insert(rel(context.root, &pages_file), copy_id.to_string())
                .is_some()
            {
                outcome.err("E_WIT_REG_DUP", format!("{label}: 重复登记 pages {path_text}"));
            }
            Some(path_text.to_string())
        } else {
            None
        };
        if registered
            .textfree
            .insert(rel(context.root, &textfree_file), copy_id.to_string())
            .is_some()
        {
            outcome.err("E_WIT_REG_DUP", format!("{label}: 重复登记剥离副本 {textfree_path}"));
        }
        registered.textfree_paths.push(textfree_file.clone());
        // pages 的重复登记检查已在上面的 pages 分支内完成（无 pages 对象者不参与）。
        if !is_sha256_hex(source_sha) || !is_sha256_hex(textfree_sha) {
            outcome.err("E_WIT_HASH", format!("{label}: sha256 须为 64 位小写十六进制"));
        }
        if source_path.is_file() {
            match sha256_file(&source_path) {
                Ok((actual, _)) if actual != source_sha => {
                    outcome.err("E_WIT_SHA", format!("{label}: source.sha256 与实测不符"));
                }
                Ok(_) => {}
                Err(err) => outcome.err("E_WIT_FILE", format!("{label}: 源 PDF 哈希失败：{err}")),
            }
        }
        if textfree_file.is_file() {
            match sha256_file(&textfree_file) {
                Ok((actual, _)) if actual != textfree_sha => {
                    outcome.err("E_WIT_SHA", format!("{label}: textfree.sha256 与实测不符"));
                }
                Ok(_) => {}
                Err(err) => outcome.err("E_WIT_FILE", format!("{label}: 剥离副本哈希失败：{err}")),
            }
        }
        let source_pages = source.get("pdf_pages").and_then(Value::as_u64).unwrap_or(0);
        let textfree_pages = textfree.get("pdf_pages").and_then(Value::as_u64).unwrap_or(0);
        let actual_source = if source_path.is_file() {
            load_pdf_pages(&source_path, root, &mut outcome, &format!("{label}: source"))
        } else {
            None
        };
        let actual_textfree = if textfree_file.is_file() {
            load_pdf_pages(&textfree_file, root, &mut outcome, &format!("{label}: textfree"))
        } else {
            None
        };
        if let Some(actual) = actual_source
            && source_pages != u64::from(actual)
        {
            outcome.err(
                "E_WIT_PAGES_COUNT",
                format!("{label}: source.pdf_pages 登记 {source_pages}，实测 {actual}"),
            );
        }
        if let Some(actual) = actual_textfree
            && textfree_pages != u64::from(actual)
        {
            outcome.err(
                "E_WIT_PAGES_COUNT",
                format!("{label}: textfree.pdf_pages 登记 {textfree_pages}，实测 {actual}"),
            );
        }
        if source_pages != 0 && textfree_pages != 0 && source_pages != textfree_pages {
            outcome.err(
                "E_WIT_PAGES_COUNT",
                format!("{label}: 页数不守恒（{source_pages} → {textfree_pages}）"),
            );
        }
        // pages 相关校验只对有 pages 对象的副本执行（无文本层 strips=no-op 者跳过）。
        if let (Some(pages_object), Some(pages_path)) = (pages_object, pages_path_text.as_deref()) {
            let pages_file = root.join(pages_path);
            let from = u32::try_from(require_u64(pages_object, "from_scan_page", &label).unwrap_or(0)).unwrap_or(0);
            let to = u32::try_from(require_u64(pages_object, "to_scan_page", &label).unwrap_or(0)).unwrap_or(0);
            let records = require_u64(pages_object, "records", &label).unwrap_or(u64::MAX);
            if from == 0 || to == 0 || from > to {
                outcome.err("E_WIT_PAGE_SEQ", format!("{label}: pages 页范围非法（{from}–{to}）"));
            }
            if let Some(actual) = actual_textfree {
                if scope == "full" && (from != 1 || to != actual || records != u64::from(actual)) {
                    outcome.err(
                        "E_WIT_SCOPE",
                        format!("{label}: scope=full 须覆盖 1–{actual} 共 {actual} 页（登记 {from}–{to}/{records}）"),
                    );
                }
                if to > actual {
                    outcome.err(
                        "E_WIT_PAGE_SEQ",
                        format!("{label}: 页范围上界 {to} 超出 PDF 页数 {actual}"),
                    );
                }
            }
            if from == 1 && to.saturating_sub(from).saturating_add(1) as u64 != records {
                outcome.err(
                    "E_WIT_PAGES_COUNT",
                    format!("{label}: 页跨度 {from}–{to} 与记录数 {records} 不符"),
                );
            }
            let counted = if pages_file.is_file() {
                check_pages_file(&pages_file, &context, from, to, records, text_layer, &mut outcome)
            } else {
                0
            };
            pages_total += counted;
            if let Ok(pages_content) = fs::read_to_string(&pages_file) {
                for line in pages_content.lines() {
                    if let Ok(Value::Object(object)) = serde_json::from_str::<Value>(line)
                        && let Some(status) = object.get("status").and_then(Value::as_str)
                    {
                        *statuses.entry(status.to_string()).or_default() += 1;
                    }
                }
            }
        }
    }
    let textfree_dir_path = root.join(&textfree_dir);
    let pages_dir_path = root.join(&pages_dir);
    let textfree_files = if textfree_dir_path.is_dir() {
        directory_files(&textfree_dir_path, "pdf", root, &mut outcome)
    } else if archive_index.is_some() {
        // 明文全部归档后目录可缺省；缺件由逐条归档校验负责。
        BTreeMap::new()
    } else {
        outcome.err("E_WIT_FILE", format!("textfree_dir 不存在：{textfree_dir}"));
        BTreeMap::new()
    };
    let pages_files = if pages_dir_path.is_dir() {
        directory_files(&pages_dir_path, "jsonl", root, &mut outcome)
    } else {
        outcome.err("E_WIT_FILE", format!("pages_dir 不存在：{pages_dir}"));
        BTreeMap::new()
    };
    // 目录互查（契约条 34）：登记侧按**相对路径**建键，故磁盘侧也须以相对路径为键，
    // 否则逐本子目录内的同名 `pages.jsonl` 会与登记键不同尺度而全部误报未登记。
    for rel_key in textfree_files.keys() {
        if !registered.textfree.contains_key(rel_key) {
            outcome.err("E_WIT_UNREGISTERED", format!("{rel_key}: 未登记"));
        }
    }
    for rel_key in registered.textfree.keys() {
        if !textfree_files.contains_key(rel_key) && archive_index.is_none() {
            // 已归档（ADR-0155）的剥离副本不在盘上属预期，降为告警而非错误；
            // 给了 `--archive` 时由逐条归档校验负责（不再重复告警）。
            outcome.warn("W_WIT_ARCHIVED", format!("{rel_key}: 登记但明文已归档"));
        }
    }
    for rel_key in pages_files.keys() {
        if !registered.pages.contains_key(rel_key) {
            outcome.err("E_WIT_UNREGISTERED", format!("{rel_key}: 未登记"));
        }
    }
    for name in registered.pages.keys() {
        if !pages_files.contains_key(name) {
            outcome.err("E_WIT_FILE", format!("{pages_dir}/{name}: 登记但不存在"));
        }
    }
    insert_data(&mut outcome, "registry", json!(relpath));
    insert_data(&mut outcome, "copies", json!(copies.len()));
    insert_data(&mut outcome, "textfree_files", json!(textfree_files.len()));
    insert_data(&mut outcome, "archive_verified", json!(archive_verified));
    if let Some(path) = archive {
        insert_data(&mut outcome, "archive", json!(rel(root, path)));
    }
    insert_data(&mut outcome, "originals_verified", json!(originals_verified));
    if let Some(path) = originals_archive {
        insert_data(&mut outcome, "originals_archive", json!(rel(root, path)));
    }
    insert_data(&mut outcome, "pages_files", json!(pages_files.len()));
    insert_data(&mut outcome, "pages", json!(pages_total));
    insert_data(&mut outcome, "statuses", json!(statuses));
    let audit = textfree_audit.map(|path| audit_textfree(path, original, root, &registered, &mut outcome));
    if let Some(audit) = audit {
        insert_data(&mut outcome, "textfree_audit", audit);
    }
    Ok(outcome)
}

/// 两路径是否指向同一文件（规范化失败时退回字面比较）。
fn same_path(left: &Path, right: &Path) -> bool {
    match (fs::canonicalize(left), fs::canonicalize(right)) {
        (Ok(left), Ok(right)) => left == right,
        _ => left == right,
    }
}

/// 解一层间接引用（解析失败时保留原对象）。
fn resolve_indirect<'a>(doc: &'a Document, object: &'a Object) -> &'a Object {
    match object {
        Object::Reference(id) => doc.get_object(*id).unwrap_or(object),
        _ => object,
    }
}

/// 逐页统计 `/Annots` 条目数；注释外观流 `/AP` 可藏文字而 `strip` 不清除。
fn annot_counts(doc: &Document, pages: &BTreeMap<u32, ObjectId>) -> Vec<(u32, usize)> {
    let mut counts = Vec::new();
    for (page, page_id) in pages {
        let count = doc
            .get_dictionary(*page_id)
            .ok()
            .and_then(|dict| dict.get(b"Annots").ok())
            .map(|object| resolve_indirect(doc, object))
            .and_then(|object| object.as_array().ok())
            .map_or(0, Vec::len);
        if count > 0 {
            counts.push((*page, count));
        }
    }
    counts
}

/// 名称树条目数：`/Names` 为「键／值」成对数组，取半；`/Kids` 递归。
fn name_tree_entries(doc: &Document, node: &Dictionary, depth: u32) -> usize {
    if depth > MAX_FORM_DEPTH {
        return 0;
    }
    let mut count = node
        .get(b"Names")
        .ok()
        .map(|object| resolve_indirect(doc, object))
        .and_then(|object| object.as_array().ok())
        .map_or(0, |names| names.len() / 2);
    if let Some(kids) = node
        .get(b"Kids")
        .ok()
        .map(|object| resolve_indirect(doc, object))
        .and_then(|object| object.as_array().ok())
    {
        for kid in kids {
            if let Ok(dict) = resolve_indirect(doc, kid).as_dict() {
                count += name_tree_entries(doc, dict, depth + 1);
            }
        }
    }
    count
}

/// 文档级嵌入附件数（`/Root /Names /EmbeddedFiles` 名称树条目）；OCR 结果可作附件嵌入。
fn embedded_file_count(doc: &Document) -> usize {
    doc.catalog()
        .ok()
        .and_then(|catalog| dict_entry(doc, catalog, b"Names"))
        .and_then(|names| dict_entry(doc, names, b"EmbeddedFiles"))
        .map_or(0, |tree| name_tree_entries(doc, tree, 0))
}

fn property_dict_has_actualtext(doc: &Document, object: &Object) -> bool {
    resolve_indirect(doc, object)
        .as_dict()
        .is_ok_and(|dict| dict.get(b"ActualText").is_ok())
}

fn named_property_object<'a>(doc: &'a Document, resources: Option<&'a Dictionary>, name: &[u8]) -> Option<&'a Object> {
    let properties = dict_entry(doc, resources?, b"Properties")?;
    properties.get(name).ok()
}

/// 统计一段内容流里带 `/ActualText` 的标记内容（`BDC`／`DP`；属性可内联，或经 `/Properties` 命名）。
fn count_actualtext(doc: &Document, resources: Option<&Dictionary>, data: &[u8]) -> usize {
    let Ok(content) = Content::decode(data) else {
        // 解不开时退回字节探测：宁可误报，不可漏报。
        return data
            .windows(b"/ActualText".len())
            .filter(|window| *window == b"/ActualText")
            .count();
    };
    let mut count = 0;
    for operation in &content.operations {
        if !matches!(operation.operator.as_str(), "BDC" | "DP") {
            continue;
        }
        let Some(property) = operation.operands.get(1) else {
            continue;
        };
        let hit = match property {
            Object::Name(name) => named_property_object(doc, resources, name)
                .is_some_and(|object| property_dict_has_actualtext(doc, object)),
            _ => property_dict_has_actualtext(doc, property),
        };
        if hit {
            count += 1;
        }
    }
    count
}

#[derive(Debug, Default)]
struct ActualTextFindings {
    total: usize,
    pages: Vec<(u32, usize)>,
    forms: usize,
    unscanned: Vec<String>,
}

/// 按页递归收集可达 Form XObject 及其生效资源字典（Form 无 `/Resources` 时沿用引用方）。
fn collect_forms_with_resources<'a>(
    doc: &'a Document,
    resources: Option<&'a Dictionary>,
    visited: &mut HashSet<ObjectId>,
    forms: &mut Vec<(ObjectId, Option<&'a Dictionary>)>,
) {
    let Some(resources) = resources else {
        return;
    };
    let Some(xobjects) = dict_entry(doc, resources, b"XObject") else {
        return;
    };
    for (_name, entry) in xobjects.iter() {
        let Ok(id) = entry.as_reference() else {
            continue;
        };
        if !visited.insert(id) {
            continue;
        }
        let Ok(object) = doc.get_object(id) else {
            continue;
        };
        let Ok(stream) = object.as_stream() else {
            continue;
        };
        let subtype = stream
            .dict
            .get(b"Subtype")
            .ok()
            .and_then(|object| object.as_name().ok())
            .unwrap_or_default();
        if subtype == b"Form" {
            let own = dict_entry(doc, &stream.dict, b"Resources").or(Some(resources));
            forms.push((id, own));
            collect_forms_with_resources(doc, own, visited, forms);
        }
    }
}

fn actualtext_findings(doc: &Document, pages: &BTreeMap<u32, ObjectId>) -> ActualTextFindings {
    let mut findings = ActualTextFindings::default();
    for (page, page_id) in pages {
        let resources = page_resources(doc, *page_id);
        match doc.get_page_content_with_limit(*page_id, MAX_DECOMPRESSED) {
            Ok(content) => {
                let count = count_actualtext(doc, resources, &content);
                if count > 0 {
                    findings.pages.push((*page, count));
                    findings.total += count;
                }
            }
            Err(err) => findings.unscanned.push(format!("页 {page}：{err}")),
        }
    }
    let mut visited = HashSet::new();
    let mut forms: Vec<(ObjectId, Option<&Dictionary>)> = Vec::new();
    for page_id in pages.values() {
        collect_forms_with_resources(doc, page_resources(doc, *page_id), &mut visited, &mut forms);
    }
    for (form_id, form_resources) in forms {
        let Ok(object) = doc.get_object(form_id) else {
            continue;
        };
        let Ok(stream) = object.as_stream() else {
            continue;
        };
        match stream.decompressed_content() {
            Ok(data) => {
                let count = count_actualtext(doc, form_resources, &data);
                if count > 0 {
                    findings.forms += count;
                    findings.total += count;
                }
            }
            Err(err) => findings.unscanned.push(format!("Form {form_id:?}：{err}")),
        }
    }
    findings
}

/// 逐页比对两份文档的页框直接值（MediaBox／CropBox／BleedBox／TrimBox／ArtBox）。
fn box_differences(original: &[PageBoxes], copy: &[PageBoxes]) -> Vec<String> {
    if original.len() != copy.len() {
        return vec![format!("页数不一致：原件 {}，副本 {}", original.len(), copy.len())];
    }
    let mut diffs = Vec::new();
    for (left, right) in original.iter().zip(copy) {
        if left.values == right.values {
            continue;
        }
        for key in ["MediaBox", "CropBox", "BleedBox", "TrimBox", "ArtBox"] {
            match (left.values.get(key), right.values.get(key)) {
                (None, None) => {}
                (Some(value), Some(other)) if value == other => {}
                (Some(value), None) => diffs.push(format!("页 {} {key}：原件 {value:?}／副本缺省", left.page)),
                (None, Some(other)) => diffs.push(format!("页 {} {key}：原件缺省／副本 {other:?}", left.page)),
                (Some(value), Some(other)) => {
                    diffs.push(format!("页 {} {key}：原件 {value:?}／副本 {other:?}", left.page));
                }
            }
        }
    }
    diffs
}

/// `check --textfree`：对已登记的剥离副本做残留审计（契约条 35 的五类谓词）。
///
/// 五类谓词：重抽后仍有非空文字 `E_WIT_RESIDUAL_TEXT`；页面注释 > 0 `E_WIT_TEXTFREE_ANNOT`；
/// `/Names/EmbeddedFiles` 非空 `E_WIT_TEXTFREE_EMBED`；内容流（含 Form）出现 `/ActualText`
/// `E_WIT_TEXTFREE_ACTUALTEXT`；给 `--original` 时逐页页框不一致 `E_WIT_TEXTFREE_BOX`。
/// 后四类载体均可能藏文字而 `strip` 不清除，故须在副本上单独查。`garbage` 页（解码失败、
/// 文本为空）无法证明无文字，记告警不判违例。
fn audit_textfree(
    path: &Path,
    original: Option<&Path>,
    root: &Path,
    registered: &RegisteredFiles,
    outcome: &mut Outcome,
) -> Value {
    let label = rel(root, path);
    if !registered.textfree_paths.iter().any(|known| same_path(known, path)) {
        outcome.err("E_WIT_UNREGISTERED", format!("{label}: 抽检对象未登记为剥离副本"));
        return json!({"path": label, "registered": false, "audited": false});
    }
    // 页框只取原件的直接值、算完即放，避免同时持有两份整本 PDF。
    let original_boxes = original.and_then(|path| match Document::load(path) {
        Ok(doc) => Some(page_boxes(&doc, &doc.get_pages())),
        Err(err) => {
            outcome.err(
                "E_WIT_PDF_LOAD",
                format!("{}: 对照原件读取失败：{err}", rel(root, path)),
            );
            None
        }
    });
    let doc = match Document::load(path) {
        Ok(doc) => doc,
        Err(err) => {
            outcome.err("E_WIT_PDF_LOAD", format!("{label}: 读取 PDF 失败：{err}"));
            return json!({"path": label, "registered": true, "audited": false});
        }
    };
    let pages = doc.get_pages();

    let (boxes_match, box_check) = if original.is_none() {
        (Value::Null, "skipped")
    } else if let Some(before) = &original_boxes {
        let diffs = box_differences(before, &page_boxes(&doc, &pages));
        if diffs.is_empty() {
            (json!(true), "ok")
        } else {
            let shown = diffs.iter().take(10).cloned().collect::<Vec<_>>().join("；");
            let tail = if diffs.len() > 10 {
                format!("……另有 {} 处", diffs.len() - 10)
            } else {
                String::new()
            };
            outcome.err(
                "E_WIT_TEXTFREE_BOX",
                format!("{label}: 页框与原件不一致：{shown}{tail}"),
            );
            (json!(false), "mismatch")
        }
    } else {
        (Value::Null, "error")
    };

    let annots = annot_counts(&doc, &pages);
    let annot_total: usize = annots.iter().map(|(_page, count)| count).sum();
    if annot_total > 0 {
        let shown = annots
            .iter()
            .take(10)
            .map(|(page, count)| format!("第 {page} 页 {count} 个"))
            .collect::<Vec<_>>()
            .join("、");
        outcome.err(
            "E_WIT_TEXTFREE_ANNOT",
            format!("{label}: 剥离副本仍有 {annot_total} 个页面注释（{shown}），注释外观流可藏文本"),
        );
    }

    let embedded_files = embedded_file_count(&doc);
    if embedded_files > 0 {
        outcome.err(
            "E_WIT_TEXTFREE_EMBED",
            format!("{label}: 剥离副本 /Names/EmbeddedFiles 非空（{embedded_files} 项），OCR 结果可作附件嵌入"),
        );
    }

    let marked = actualtext_findings(&doc, &pages);
    if marked.total > 0 {
        let mut shown = marked
            .pages
            .iter()
            .take(10)
            .map(|(page, count)| format!("第 {page} 页 {count} 处"))
            .collect::<Vec<_>>();
        if marked.forms > 0 {
            shown.push(format!("Form 内 {} 处", marked.forms));
        }
        outcome.err(
            "E_WIT_TEXTFREE_ACTUALTEXT",
            format!(
                "{label}: 内容流含 /ActualText 标记内容共 {} 处（{}）",
                marked.total,
                shown.join("、")
            ),
        );
    }
    if !marked.unscanned.is_empty() {
        let shown = marked.unscanned.iter().take(10).cloned().collect::<Vec<_>>().join("；");
        outcome.warn(
            "W_WIT_TEXTFREE_SCAN",
            format!("{label}: 部分内容流无法扫描 /ActualText：{shown}"),
        );
    }

    let mut residual: Vec<(u32, usize)> = Vec::new();
    let mut undecoded: Vec<u32> = Vec::new();
    let mut residual_chars = 0usize;
    for (scan_page, page_id) in &pages {
        let record = extract_page(&doc, *page_id, *scan_page);
        if !record.text.trim().is_empty() {
            residual_chars += record.chars;
            residual.push((*scan_page, record.chars));
            if residual.len() >= 10 {
                break;
            }
        } else if record.status == "garbage" {
            undecoded.push(*scan_page);
        }
    }
    if !residual.is_empty() {
        let shown = residual
            .iter()
            .map(|(page, chars)| format!("第 {page} 页 {chars} 字符"))
            .collect::<Vec<_>>()
            .join("、");
        let capped = if residual.len() >= 10 {
            "（已达 10 页上限，其余未列）"
        } else {
            ""
        };
        outcome.err(
            "E_WIT_RESIDUAL_TEXT",
            format!("{label}: 剥离副本仍抽出非空文字：{shown}{capped}"),
        );
    }
    if !undecoded.is_empty() {
        let shown = undecoded
            .iter()
            .take(10)
            .map(u32::to_string)
            .collect::<Vec<_>>()
            .join("、");
        outcome.warn(
            "W_WIT_TEXTFREE_UNDECODED",
            format!("{label}: 页 {shown} 状态 garbage（不可解码），无法确认无文字"),
        );
    }
    json!({
        "path": label,
        "registered": true,
        "audited": true,
        "original": original.map(|path| rel(root, path)),
        "pdf_pages": pages.len(),
        "pages": pages.len(),
        "annots": annot_total,
        "embedded_files": embedded_files,
        "actualtext": marked.total,
        "boxes_match": boxes_match,
        "box_check": box_check,
        "residual_pages": residual.len(),
        "residual_chars": residual_chars,
        "undecoded_pages": undecoded.len(),
    })
}

// ---------------------------------------------------------------------------
// 测试
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;
    use lopdf::Stream;
    use lopdf::dictionary;

    fn temp_dir(tag: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("thorndike-witness-{tag}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn build_pdf(path: &Path, with_text: bool, with_form_text: bool) {
        let mut doc = Document::new();
        let pages_id = doc.new_object_id();
        let font_id = doc.add_object(dictionary! {
            "Type" => "Font",
            "Subtype" => "Type1",
            "BaseFont" => "Helvetica",
            "Encoding" => "WinAnsiEncoding",
        });
        let image_id = doc.add_object(Stream::new(
            dictionary! {
                "Type" => "XObject",
                "Subtype" => "Image",
                "Width" => 2,
                "Height" => 2,
                "ColorSpace" => "DeviceGray",
                "BitsPerComponent" => 8,
            },
            vec![0u8, 64, 128, 255],
        ));
        let form_id = if with_form_text {
            let content =
                b"q 1 0 0 1 10 10 cm 100 0 0 100 0 0 cm /Im1 Do Q BT /F1 12 Tf 20 20 Td (Form) Tj ET".to_vec();
            Some(doc.add_object(Stream::new(
                dictionary! {
                    "Type" => "XObject",
                    "Subtype" => "Form",
                    "FormType" => 1,
                    "BBox" => Object::Array(vec![Object::Integer(0), Object::Integer(0), Object::Integer(200), Object::Integer(200)]),
                    "Resources" => dictionary! { "Font" => dictionary! { "F1" => font_id }, "XObject" => dictionary! { "Im1" => image_id } },
                },
                content,
            )))
        } else {
            None
        };
        let mut xobjects = dictionary! { "Im1" => image_id };
        if let Some(form_id) = form_id {
            xobjects.set("Fm1", form_id);
        }
        let resources_id = doc.add_object(dictionary! {
            "Font" => dictionary! { "F1" => font_id },
            "XObject" => xobjects,
        });
        let content_text = if with_form_text {
            "q 1 0 0 1 0 0 cm /Fm1 Do Q"
        } else if with_text {
            "BT /F1 12 Tf 72 720 Td (Hello witness) Tj ET q 100 0 0 100 10 10 cm /Im1 Do Q"
        } else {
            "q 100 0 0 100 10 10 cm /Im1 Do Q"
        };
        let content_id = doc.add_object(Stream::new(dictionary! {}, content_text.as_bytes().to_vec()));
        let page_id = doc.add_object(dictionary! {
            "Type" => "Page",
            "Parent" => pages_id,
            "MediaBox" => Object::Array(vec![Object::Integer(0), Object::Integer(0), Object::Integer(612), Object::Integer(792)]),
            "CropBox" => Object::Array(vec![Object::Integer(10), Object::Integer(10), Object::Integer(600), Object::Integer(780)]),
            "Contents" => content_id,
            "Resources" => resources_id,
        });
        doc.objects.insert(
            pages_id,
            Object::Dictionary(dictionary! {
                "Type" => "Pages",
                "Kids" => Object::Array(vec![Object::Reference(page_id)]),
                "Count" => 1,
            }),
        );
        let catalog_id = doc.add_object(dictionary! {
            "Type" => "Catalog",
            "Pages" => pages_id,
        });
        doc.trailer.set("Root", catalog_id);
        doc.save(path).unwrap();
    }

    /// 单页、Type0／Identity-H 字体但故意不带 ToUnicode CMap。
    fn build_type0_no_cmap_pdf(path: &Path) {
        let mut doc = Document::new();
        let pages_id = doc.new_object_id();
        let cid_font_id = doc.add_object(dictionary! {
            "Type" => "Font",
            "Subtype" => "CIDFontType2",
            "BaseFont" => "FakeCID",
            "CIDSystemInfo" => dictionary! {
                "Registry" => Object::string_literal("Adobe"),
                "Ordering" => Object::string_literal("Identity"),
                "Supplement" => 0,
            },
        });
        let font_id = doc.add_object(dictionary! {
            "Type" => "Font",
            "Subtype" => "Type0",
            "BaseFont" => "FakeCID",
            "Encoding" => "Identity-H",
            "DescendantFonts" => Object::Array(vec![Object::Reference(cid_font_id)]),
        });
        let resources_id = doc.add_object(dictionary! {
            "Font" => dictionary! { "F1" => font_id },
        });
        let content_id = doc.add_object(Stream::new(
            dictionary! {},
            b"BT /F1 12 Tf 72 720 Td <00410042> Tj ET".to_vec(),
        ));
        let page_id = doc.add_object(dictionary! {
            "Type" => "Page",
            "Parent" => pages_id,
            "MediaBox" => Object::Array(vec![Object::Integer(0), Object::Integer(0), Object::Integer(612), Object::Integer(792)]),
            "Contents" => content_id,
            "Resources" => resources_id,
        });
        doc.objects.insert(
            pages_id,
            Object::Dictionary(dictionary! {
                "Type" => "Pages",
                "Kids" => Object::Array(vec![Object::Reference(page_id)]),
                "Count" => 1,
            }),
        );
        let catalog_id = doc.add_object(dictionary! {
            "Type" => "Catalog",
            "Pages" => pages_id,
        });
        doc.trailer.set("Root", catalog_id);
        doc.save(path).unwrap();
    }

    #[test]
    fn extract_marks_identity_font_without_cmap_as_garbage_not_guessed() {
        let root = temp_dir("extract-nocmap");
        let pdf = root.join("nocmap.pdf");
        build_type0_no_cmap_pdf(&pdf);
        let out = root.join("pages.jsonl");
        let outcome = run(
            &WitnessWhat::Extract {
                pdf,
                out: out.clone(),
                pages: Some("1".to_string()),
            },
            &root,
        )
        .unwrap();
        assert!(outcome.is_ok());
        assert_eq!(outcome.data["statuses"]["garbage"], 1);
        let value: Value = serde_json::from_str(fs::read_to_string(&out).unwrap().trim()).unwrap();
        assert_eq!(value["status"], "garbage");
        assert_eq!(value["text"], "");
        assert!(value["notes"].as_str().unwrap().contains("CMap"), "{}", value["notes"]);
        let _ = fs::remove_dir_all(&root);
    }

    fn read_page_content(path: &Path) -> Vec<u8> {
        let doc = Document::load(path).unwrap();
        let pages = doc.get_pages();
        let page_id = *pages.get(&1).unwrap();
        doc.get_page_content(page_id)
    }

    /// 单页、`/Contents` 为两个流的数组：文字在一个流，图像在另一个流。
    fn build_multi_stream_pdf(path: &Path) {
        let mut doc = Document::new();
        let pages_id = doc.new_object_id();
        let font_id = doc.add_object(dictionary! {
            "Type" => "Font",
            "Subtype" => "Type1",
            "BaseFont" => "Helvetica",
            "Encoding" => "WinAnsiEncoding",
        });
        let image_id = doc.add_object(Stream::new(
            dictionary! {
                "Type" => "XObject",
                "Subtype" => "Image",
                "Width" => 2,
                "Height" => 2,
                "ColorSpace" => "DeviceGray",
                "BitsPerComponent" => 8,
            },
            vec![0u8, 64, 128, 255],
        ));
        let resources_id = doc.add_object(dictionary! {
            "Font" => dictionary! { "F1" => font_id },
            "XObject" => dictionary! { "Im1" => image_id },
        });
        let text_id = doc.add_object(Stream::new(
            dictionary! {},
            b"BT /F1 12 Tf 72 720 Td (Secret text) Tj ET".to_vec(),
        ));
        let image_content_id = doc.add_object(Stream::new(
            dictionary! {},
            b"q 100 0 0 100 10 10 cm /Im1 Do Q".to_vec(),
        ));
        let page_id = doc.add_object(dictionary! {
            "Type" => "Page",
            "Parent" => pages_id,
            "MediaBox" => Object::Array(vec![Object::Integer(0), Object::Integer(0), Object::Integer(612), Object::Integer(792)]),
            "CropBox" => Object::Array(vec![Object::Integer(10), Object::Integer(10), Object::Integer(600), Object::Integer(780)]),
            "Contents" => Object::Array(vec![Object::Reference(text_id), Object::Reference(image_content_id)]),
            "Resources" => resources_id,
        });
        doc.objects.insert(
            pages_id,
            Object::Dictionary(dictionary! {
                "Type" => "Pages",
                "Kids" => Object::Array(vec![Object::Reference(page_id)]),
                "Count" => 1,
            }),
        );
        let catalog_id = doc.add_object(dictionary! {
            "Type" => "Catalog",
            "Pages" => pages_id,
        });
        doc.trailer.set("Root", catalog_id);
        doc.save(path).unwrap();
    }

    #[test]
    fn strip_prunes_orphaned_text_stream_without_breaking_other_content() {
        let root = temp_dir("strip-multi");
        let pdf = root.join("scan.pdf");
        build_multi_stream_pdf(&pdf);
        let out = root.join("textfree.pdf");
        let outcome = run(
            &WitnessWhat::Strip {
                pdf: pdf.clone(),
                out: out.clone(),
            },
            &root,
        )
        .unwrap();
        assert!(outcome.is_ok(), "{:?}", outcome.errors);
        assert_eq!(outcome.data["pdf_pages"], 1);
        assert_eq!(outcome.data["boxes_preserved"], true);
        assert_eq!(outcome.data["images"], 1);
        assert!(outcome.data["objects_pruned"].as_u64().unwrap() >= 1);
        // 旧文字流被剪除：输出中任何可解压流都不再含 Tj。
        let doc = Document::load(&out).unwrap();
        for object in doc.objects.values() {
            if let Ok(stream) = object.as_stream()
                && let Ok(data) = stream.decompressed_content()
            {
                assert!(!data.windows(2).any(|window| window == b"Tj"), "残留文字流：{data:?}");
            }
        }
        // 另一条流（图像绘制）仍在，且页数、页框、图像保持。
        let content = read_page_content(&out);
        assert!(content.windows(2).any(|window| window == b"Do"));
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn extract_reports_text_and_absence_of_text_layer() {
        let root = temp_dir("extract");
        let pdf = root.join("scan.pdf");
        build_pdf(&pdf, true, false);
        let out = root.join("pages.jsonl");
        let outcome = run(
            &WitnessWhat::Extract {
                pdf: pdf.clone(),
                out: out.clone(),
                pages: Some("1".to_string()),
            },
            &root,
        )
        .unwrap();
        assert!(outcome.is_ok());
        assert_eq!(outcome.data["pages"], 1);
        let line = fs::read_to_string(&out).unwrap();
        let value: Value = serde_json::from_str(line.trim()).unwrap();
        assert_eq!(value["scan_page"], 1);
        assert_eq!(value["status"], "ok");
        assert!(value["text"].as_str().unwrap().contains("Hello witness"));
        assert_eq!(value["chars"], value["text"].as_str().unwrap().chars().count());
        assert_eq!(value["lines"], 1);

        let blank = root.join("blank.pdf");
        build_pdf(&blank, false, false);
        let out_blank = root.join("blank.jsonl");
        let outcome = run(
            &WitnessWhat::Extract {
                pdf: blank,
                out: out_blank.clone(),
                pages: Some("1".to_string()),
            },
            &root,
        )
        .unwrap();
        assert!(outcome.is_ok());
        let value: Value = serde_json::from_str(fs::read_to_string(&out_blank).unwrap().trim()).unwrap();
        assert_eq!(value["status"], "empty");
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn strip_preserves_pages_boxes_and_images_and_removes_text_ops() {
        let root = temp_dir("strip");
        let pdf = root.join("scan.pdf");
        build_pdf(&pdf, true, false);
        let out = root.join("textfree.pdf");
        let outcome = run(
            &WitnessWhat::Strip {
                pdf: pdf.clone(),
                out: out.clone(),
            },
            &root,
        )
        .unwrap();
        assert!(outcome.is_ok(), "{:?}", outcome.errors);
        assert_eq!(outcome.data["pdf_pages"], 1);
        assert_eq!(outcome.data["boxes_preserved"], true);
        assert_eq!(outcome.data["images"], 1);
        let original = read_page_content(&pdf);
        let stripped = read_page_content(&out);
        assert!(original.windows(2).any(|window| window == b"Tj"));
        assert!(!stripped.windows(2).any(|window| window == b"Tj"));
        assert!(!stripped.windows(2).any(|window| window == b"TJ"));
        let doc = Document::load(&out).unwrap();
        let pages = doc.get_pages();
        let page_id = *pages.get(&1).unwrap();
        let images = doc.get_page_images(page_id).unwrap();
        assert_eq!(images.len(), 1);
        assert_eq!(images[0].width, 2);
        assert_eq!(images[0].height, 2);
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn strip_recurses_into_form_xobjects() {
        let root = temp_dir("strip-form");
        let pdf = root.join("scan.pdf");
        build_pdf(&pdf, false, true);
        let out = root.join("textfree.pdf");
        let outcome = run(
            &WitnessWhat::Strip {
                pdf: pdf.clone(),
                out: out.clone(),
            },
            &root,
        )
        .unwrap();
        assert!(outcome.is_ok(), "{:?}", outcome.errors);
        assert!(outcome.data["text_ops_removed"].as_u64().unwrap() >= 1);
        let doc = Document::load(&out).unwrap();
        let pages = doc.get_pages();
        let page_id = *pages.get(&1).unwrap();
        let resources = page_resources(&doc, page_id).unwrap();
        let xobjects = dict_entry(&doc, resources, b"XObject").unwrap();
        let form_id = xobjects.get(b"Fm1").unwrap().as_reference().unwrap();
        let form = doc.get_object(form_id).unwrap().as_stream().unwrap();
        let form_content = form.decompressed_content().unwrap();
        assert!(!form_content.windows(2).any(|window| window == b"Tj"));
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn project_is_deterministic_and_dehyphenates_across_pages() {
        let root = temp_dir("project");
        let pages = root.join("pages.jsonl");
        let mut content = String::new();
        for (page, text, status) in [
            (1u32, "experi-\nmental magic continues", "ok"),
            (2, "on the next page.", "ok"),
            (3, "fresh paragraph", "ok"),
            (4, "", "empty"),
        ] {
            content.push_str(
                &json!({
                    "scan_page": page,
                    "chars": text.chars().count(),
                    "lines": if text.is_empty() { 0 } else { text.lines().count() },
                    "text": text,
                    "raw_sha256": sha256_text(text),
                    "nfc_sha256": sha256_text(text),
                    "status": status,
                    "notes": "",
                })
                .to_string(),
            );
            content.push('\n');
        }
        fs::write(&pages, content).unwrap();
        let out1 = root.join("flow1.jsonl");
        let out2 = root.join("flow2.jsonl");
        let outcome = run(
            &WitnessWhat::Project {
                pages: pages.clone(),
                out: out1.clone(),
            },
            &root,
        )
        .unwrap();
        assert!(outcome.is_ok());
        run(
            &WitnessWhat::Project {
                pages,
                out: out2.clone(),
            },
            &root,
        )
        .unwrap();
        let first = fs::read_to_string(&out1).unwrap();
        let second = fs::read_to_string(&out2).unwrap();
        assert_eq!(first, second, "project 必须幂等");
        let value: Value = serde_json::from_str(first.lines().next().unwrap()).unwrap();
        assert_eq!(value["from_scan_page"], 1);
        assert_eq!(value["to_scan_page"], 2, "跨页段落合并");
        assert_eq!(value["text"], "experimental magic continues on the next page.");
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn project_rejects_non_contiguous_scan_pages() {
        let root = temp_dir("project-gap");
        let pages = root.join("pages.jsonl");
        let mut content = String::new();
        for (page, text) in [
            (1u32, "first page ends"),
            (2, "second page ends"),
            (4, "fourth page after a gap"),
        ] {
            content.push_str(
                &json!({
                    "scan_page": page,
                    "chars": text.chars().count(),
                    "lines": 1,
                    "text": text,
                    "raw_sha256": sha256_text(text),
                    "nfc_sha256": sha256_text(text),
                    "status": "ok",
                    "notes": "",
                })
                .to_string(),
            );
            content.push('\n');
        }
        fs::write(&pages, content).unwrap();
        let out = root.join("flow.jsonl");
        let outcome = run(
            &WitnessWhat::Project {
                pages,
                out: out.clone(),
            },
            &root,
        )
        .unwrap();
        assert_eq!(outcome.exit_code(), 1);
        assert!(
            outcome.errors.iter().any(|finding| finding.code == "E_WIT_PAGE_SEQ"),
            "{:?}",
            outcome.errors
        );
        assert_eq!(outcome.data["written"], false);
        assert!(!out.exists(), "页序不连续时不得产出投影");
        let _ = fs::remove_dir_all(&root);
    }

    /// 临时调试：打印真实 PDF 的 span 序列（用完即删）。
    #[test]
    #[ignore]
    fn debug_dump_spans() {
        let path = Path::new("../_sources/vol4_1934_spread.pdf");
        let doc = Document::load(path).unwrap();
        let pages = doc.get_pages();
        for pno in [1u32, 3, 5] {
            let page_id = *pages.get(&pno).unwrap();
            let mut common = WalkCommon::default();
            let fonts = doc.get_page_fonts(page_id).unwrap();
            let resources = doc
                .get_page_resources(page_id)
                .ok()
                .and_then(|(d, ids)| d.or_else(|| ids.first().and_then(|id| doc.get_dictionary(*id).ok())));
            let mut walker = Walker::new(&doc, fonts);
            let content = doc.get_page_content(page_id);
            walker
                .walk_content(&content, resources, TextState::new(), &mut common)
                .unwrap();
            println!("===== page {pno} spans={}", common.spans.len());
            for span in common.spans.iter().take(120) {
                println!(
                    "x={:8.2} y={:8.2} sz={:6.2} lead={} trail={} {:?}",
                    span.x, span.y, span.size, span.lead_space as u8, span.trail_space as u8, span.text
                );
            }
        }
    }

    #[test]
    fn page_spec_rejects_huge_ranges_before_expansion() {
        let err = parse_page_spec(Some("1-4000000000"), 10).unwrap_err();
        assert_eq!(err.exit_code(), 3);
        assert!(err.message().contains("超出"));
        assert!(parse_page_spec(Some("999999999999"), 10).is_err());
        assert!(parse_page_spec(Some("11"), 10).is_err());
        assert_eq!(parse_page_spec(Some("3,5-7"), 10).unwrap(), vec![3, 5, 6, 7]);
    }

    #[test]
    fn extract_and_strip_refuse_overwriting_source_pdf() {
        let root = temp_dir("overwrite");
        let pdf = root.join("doc.pdf");
        build_pdf(&pdf, true, false);
        assert_eq!(extract_cmd(&pdf, &pdf, None, &root).unwrap_err().exit_code(), 3);
        assert_eq!(
            extract_cmd(&pdf, &root.join("./doc.pdf"), None, &root)
                .unwrap_err()
                .exit_code(),
            3
        );
        assert_eq!(strip_cmd(&pdf, &pdf, &root).unwrap_err().exit_code(), 3);
        assert_eq!(
            strip_cmd(&pdf, &root.join("./doc.pdf"), &root).unwrap_err().exit_code(),
            3
        );
        assert!(pdf.is_file(), "源 PDF 不得被破坏");
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn extract_and_project_write_to_missing_nested_parent_dirs() {
        let root = temp_dir("nested-out");
        let pdf = root.join("fresh_src.pdf");
        build_pdf(&pdf, true, false);
        let ledger = root.join("out/a/b/res.jsonl");
        assert!(!ledger.parent().unwrap().exists());

        let outcome = extract_cmd(&pdf, &ledger, None, &root).unwrap();
        assert!(outcome.is_ok(), "错误：{:?}", outcome.errors);
        assert_eq!(outcome.data["written"], true);
        let ledger_text = fs::read_to_string(&ledger).unwrap();
        assert!(!ledger_text.trim().is_empty());
        for line in ledger_text.lines() {
            let _: Value = serde_json::from_str(line).unwrap();
        }

        // 再次覆盖同一已存在目标（原子替换）并验证流式投影同样支持多级新目录
        let outcome2 = extract_cmd(&pdf, &ledger, Some("1"), &root).unwrap();
        assert!(outcome2.is_ok());
        let project_out = root.join("proj/new/deep/proj.jsonl");
        let p_outcome = project_cmd(&ledger, &project_out, &root).unwrap();
        assert!(p_outcome.is_ok(), "投影错误：{:?}", p_outcome.errors);
        assert_eq!(p_outcome.data["written"], true);
        let proj_text = fs::read_to_string(&project_out).unwrap();
        assert!(!proj_text.trim().is_empty());
        for line in proj_text.lines() {
            let _: Value = serde_json::from_str(line).unwrap();
        }

        // 无 .tmp 残留
        let mut stack = vec![root.join("out"), root.join("proj")];
        while let Some(dir) = stack.pop() {
            for entry in fs::read_dir(dir).unwrap().flatten() {
                let p = entry.path();
                if p.is_dir() {
                    stack.push(p);
                } else {
                    assert!(
                        !entry.file_name().to_string_lossy().contains(".tmp-"),
                        "残留临时文件：{}",
                        p.display()
                    );
                }
            }
        }
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn shared_form_xobject_drawn_twice_yields_text_twice() {
        let root = temp_dir("form-twice");
        let pdf = root.join("doc.pdf");
        build_pdf(&pdf, false, true);
        let mut doc = Document::load(&pdf).unwrap();
        let page_id = *doc.get_pages().get(&1).unwrap();
        doc.change_page_content(page_id, b"q 1 0 0 1 0 0 cm /Fm1 Do /Fm1 Do Q".to_vec())
            .unwrap();
        doc.save(&pdf).unwrap();
        let doc = Document::load(&pdf).unwrap();
        let record = extract_page(&doc, page_id, 1);
        assert_eq!(record.text.matches("Form").count(), 2, "{}", record.text);
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn page_spec_parses_ranges_and_rejects_bad_ones() {
        assert_eq!(parse_page_spec(None, 3).unwrap(), vec![1, 2, 3]);
        assert_eq!(parse_page_spec(Some("2-3"), 3).unwrap(), vec![2, 3]);
        assert_eq!(parse_page_spec(Some("1,3"), 3).unwrap(), vec![1, 3]);
        assert!(parse_page_spec(Some("0-2"), 3).is_err());
        assert!(parse_page_spec(Some("3-1"), 3).is_err());
        assert!(parse_page_spec(Some("1-1,1"), 3).is_err());
        assert!(parse_page_spec(Some("4"), 3).is_err());
    }

    /// 同一行上的 span 夹具：`y` 固定，仅按 x 与文本区分；两个空格标记缺省为 false。
    fn span_at(x: f64, size: f64, text: &str, order: usize) -> Span {
        Span {
            x,
            y: 700.0,
            size,
            text: text.to_string(),
            order,
            lead_space: false,
            trail_space: false,
            explicit: true,
        }
    }

    /// 第二个 span 的 x：紧接上一 span 的估算终点偏移 `gap_em` 个 em。
    fn next_x(prev: &Span, gap_em: f64) -> f64 {
        prev.x + estimate_width(&prev.text, prev.size) + gap_em * prev.size
    }

    #[test]
    fn assemble_lines_joins_touching_glyph_spans_without_space() {
        // 逐字形定位（ABBYY 类）：第二个字形起点距上一字形估算终点仅 0.05 em，
        // 属同一词内推进，须直接拼接，不得插空格。
        let prev = span_at(72.0, 12.0, "th", 0);
        let next = span_at(next_x(&prev, 0.05), 12.0, "e", 1);
        assert_eq!(assemble_lines(&[prev, next]), vec!["the".to_string()]);
    }

    #[test]
    fn assemble_lines_inserts_space_across_word_gap() {
        // 词界（实测中位 0.38 em）：间距 0.4 em 远宽于同词推进，须插空格。
        let prev = span_at(72.0, 12.0, "th", 0);
        let next = span_at(next_x(&prev, 0.4), 12.0, "e", 1);
        assert_eq!(assemble_lines(&[prev, next]), vec!["th e".to_string()]);
    }

    #[test]
    fn assemble_lines_keeps_punctuation_attached_even_at_wide_gap() {
        // 标点附着规则优先于几何间距：间距同为 0.4 em，但下一 span 以逗号起，
        // 仍不得插空格（`starts_with_attach` 先判）。
        let prev = span_at(72.0, 12.0, "th", 0);
        let next = span_at(next_x(&prev, 0.4), 12.0, ",", 1);
        assert_eq!(assemble_lines(&[prev, next]), vec!["th,".to_string()]);
    }

    #[test]
    fn assemble_lines_uses_space_inside_string_as_word_boundary() {
        // 逐字形 PDF 的词界写在 Tj 串里（`(A) Tj ( HISTOR) Tj`）：trim 后间距为 0，
        // 但下一个 span 的原始解码串以空格起（lead_space），仍须插空格。
        let prev = span_at(72.0, 12.0, "A", 0);
        let mut next = span_at(next_x(&prev, 0.0), 12.0, "HISTOR", 1);
        next.lead_space = true;
        assert_eq!(assemble_lines(&[prev, next]), vec!["A HISTOR".to_string()]);
        // 反向：上一 span 的原始解码串以空格收尾（`(C ) Tj`）亦为词界。
        let mut prev = span_at(72.0, 12.0, "MAGIC", 0);
        prev.trail_space = true;
        let mut next = span_at(next_x(&prev, 0.0), 12.0, "OF", 1);
        next.lead_space = true;
        assert_eq!(assemble_lines(&[prev, next]), vec!["MAGIC OF".to_string()]);
    }

    fn write_registry(root: &Path, source: &Path, textfree: &Path, pages: &Path, records: u64) -> PathBuf {
        let (source_sha, _) = sha256_file(source).unwrap();
        let (textfree_sha, _) = sha256_file(textfree).unwrap();
        let value = json!({
            "schema": REGISTRY_SCHEMA,
            "textfree_dir": "textfree",
            "pages_dir": "pages",
            "copies": [{
                "copy_id": "unit_test",
                "volume": 1,
                "scope": "full",
                "source": {"path": source.strip_prefix(root).unwrap().to_string_lossy().to_string(), "sha256": source_sha, "pdf_pages": 1},
                "textfree": {"path": textfree.strip_prefix(root).unwrap().to_string_lossy().to_string(), "sha256": textfree_sha, "pdf_pages": 1},
                "pages": {"path": pages.strip_prefix(root).unwrap().to_string_lossy().to_string(), "records": records, "from_scan_page": 1, "to_scan_page": 1},
                "text_layer": "yes",
                "producer": "unit-test",
                "tool": "thorndike witness",
            }],
        });
        let path = root.join("registry.json");
        fs::write(&path, serde_json::to_string_pretty(&value).unwrap()).unwrap();
        path
    }

    fn write_pages_jsonl(path: &Path, text: &str) {
        let value = json!({
            "scan_page": 1,
            "chars": text.chars().count(),
            "lines": if text.is_empty() { 0 } else { text.lines().count() },
            "text": text,
            "raw_sha256": sha256_text(text),
            "nfc_sha256": sha256_text(text),
            "status": "ok",
            "notes": "",
        });
        fs::write(path, format!("{value}\n")).unwrap();
    }

    /// 构造 POSIX ustar 成员头（512 B，含校验和）。
    fn tar_header(name: &str, size: usize) -> [u8; 512] {
        let mut header = [0u8; 512];
        let name_bytes = name.as_bytes();
        assert!(name_bytes.len() <= 100);
        header[..name_bytes.len()].copy_from_slice(name_bytes);
        header[100..108].copy_from_slice(b"0000644\0");
        header[108..116].copy_from_slice(b"0000000\0");
        header[116..124].copy_from_slice(b"0000000\0");
        let size_octal = format!("{size:011o}\0");
        header[124..136].copy_from_slice(size_octal.as_bytes());
        header[136..148].copy_from_slice(b"00000000000\0");
        for byte in &mut header[148..156] {
            *byte = b' ';
        }
        header[156] = b'0';
        header[257..263].copy_from_slice(b"ustar\0");
        header[263..265].copy_from_slice(b"00");
        let sum: u32 = header.iter().map(|byte| u32::from(*byte)).sum();
        let checksum = format!("{sum:06o}\0 ");
        header[148..156].copy_from_slice(checksum.as_bytes());
        header
    }

    fn write_tar(path: &Path, members: &[(&str, &[u8])]) {
        let mut bytes = Vec::new();
        for (name, data) in members {
            bytes.extend_from_slice(&tar_header(name, data.len()));
            bytes.extend_from_slice(data);
            let pad = (512 - data.len() % 512) % 512;
            bytes.extend(std::iter::repeat_n(0u8, pad));
        }
        bytes.extend_from_slice(&[0u8; 1024]);
        fs::write(path, bytes).unwrap();
    }

    #[test]
    fn tar_member_sha256_reads_only_wanted_members() {
        let root = temp_dir("tar-hash");
        let tar = root.join("a.tar");
        let data = b"alpha member data";
        write_tar(
            &tar,
            &[("critical/textfree/a.pdf", data), ("critical/other.txt", b"beta")],
        );
        let wanted: HashSet<String> = ["critical/textfree/a.pdf".to_string()].into_iter().collect();
        let index = tar_member_sha256(&tar, &wanted).unwrap();
        assert_eq!(index.len(), 1);
        let (sha, bytes) = &index["critical/textfree/a.pdf"];
        assert_eq!(*bytes, data.len() as u64);
        assert_eq!(sha, &sha256_hex(data));
        assert_eq!(
            archive_member_path("_sources/critical/textfree/a.pdf"),
            "critical/textfree/a.pdf"
        );
        assert_eq!(archive_member_path("textfree/a.pdf"), "textfree/a.pdf");
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn check_verifies_archived_textfree_from_tar() {
        let root = temp_dir("check-archive");
        fs::create_dir_all(root.join("textfree")).unwrap();
        fs::create_dir_all(root.join("pages")).unwrap();
        let source = root.join("source.pdf");
        build_pdf(&source, true, false);
        let textfree = root.join("textfree/copy.pdf");
        fs::copy(&source, &textfree).unwrap();
        let pages = root.join("pages/copy.jsonl");
        write_pages_jsonl(&pages, "Hello witness");
        let registry = write_registry(&root, &source, &textfree, &pages, 1);
        let tar = root.join("derived.tar");
        let bytes = fs::read(&textfree).unwrap();
        write_tar(&tar, &[("textfree/copy.pdf", &bytes)]);
        fs::remove_file(&textfree).unwrap();
        let check = |archive: Option<&Path>| {
            run(
                &WitnessWhat::Check {
                    registry: registry.clone(),
                    textfree: None,
                    original: None,
                    archive: archive.map(Path::to_path_buf),
                    originals: None,
                },
                &root,
            )
            .unwrap()
        };

        // 未给 --archive：保持告警口径（不报错）。
        let warned = check(None);
        assert!(warned.is_ok(), "{:?}", warned.errors);
        assert!(!warned.warnings.is_empty());
        assert!(warned.warnings.iter().all(|finding| finding.code == "W_WIT_ARCHIVED"));

        // 给 --archive：从 tar 内校验 SHA-256，0 error、0 warning。
        let ok = check(Some(&tar));
        assert!(ok.is_ok(), "{:?}", ok.errors);
        assert!(ok.warnings.is_empty(), "{:?}", ok.warnings);
        assert_eq!(ok.data["archive_verified"], 1);
        assert_eq!(ok.data["textfree_files"], 0);
        assert_eq!(ok.data["archive"], "derived.tar");

        // 归档成员内容被篡改 → E_WIT_SHA。
        let tampered = root.join("tampered.tar");
        write_tar(&tampered, &[("textfree/copy.pdf", b"not the same pdf")]);
        let bad = check(Some(&tampered));
        assert_eq!(bad.exit_code(), 1);
        assert!(bad.errors.iter().any(|finding| finding.code == "E_WIT_SHA"));

        // 归档包缺成员 → E_WIT_FILE。
        let partial = root.join("partial.tar");
        write_tar(&partial, &[("textfree/other.pdf", &bytes)]);
        let missing = check(Some(&partial));
        assert_eq!(missing.exit_code(), 1);
        assert!(
            missing
                .errors
                .iter()
                .any(|finding| finding.code == "E_WIT_FILE" && finding.message.contains("归档包缺成员"))
        );

        // 归档包不存在 → 退出 2。
        let absent = run(
            &WitnessWhat::Check {
                registry: registry.clone(),
                textfree: None,
                original: None,
                archive: Some(root.join("nope.tar")),
                originals: None,
            },
            &root,
        )
        .unwrap_err();
        assert_eq!(absent.exit_code(), 2);
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn check_accepts_missing_textfree_dir_when_archive_covers_all() {
        let root = temp_dir("check-archive-nodir");
        fs::create_dir_all(root.join("textfree")).unwrap();
        fs::create_dir_all(root.join("pages")).unwrap();
        let source = root.join("source.pdf");
        build_pdf(&source, true, false);
        let textfree = root.join("textfree/copy.pdf");
        fs::copy(&source, &textfree).unwrap();
        let pages = root.join("pages/copy.jsonl");
        write_pages_jsonl(&pages, "Hello witness");
        let registry = write_registry(&root, &source, &textfree, &pages, 1);
        let tar = root.join("derived.tar");
        let bytes = fs::read(&textfree).unwrap();
        write_tar(&tar, &[("textfree/copy.pdf", &bytes)]);
        fs::remove_dir_all(root.join("textfree")).unwrap();
        let ok = run(
            &WitnessWhat::Check {
                registry,
                textfree: None,
                original: None,
                archive: Some(tar),
                originals: None,
            },
            &root,
        )
        .unwrap();
        assert!(ok.is_ok(), "{:?}", ok.errors);
        assert_eq!(ok.data["archive_verified"], 1);
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn check_verifies_archived_source_from_originals_tar() {
        let root = temp_dir("check-originals");
        fs::create_dir_all(root.join("textfree")).unwrap();
        fs::create_dir_all(root.join("pages")).unwrap();
        let source = root.join("source.pdf");
        build_pdf(&source, true, false);
        let textfree = root.join("textfree/copy.pdf");
        fs::copy(&source, &textfree).unwrap();
        let pages = root.join("pages/copy.jsonl");
        write_pages_jsonl(&pages, "Hello witness");
        let registry = write_registry(&root, &source, &textfree, &pages, 1);
        let originals = root.join("originals.tar");
        let bytes = fs::read(&source).unwrap();
        write_tar(&originals, &[("source.pdf", &bytes)]);
        fs::remove_file(&source).unwrap();

        let check = |archive: Option<&Path>| {
            run(
                &WitnessWhat::Check {
                    registry: registry.clone(),
                    textfree: None,
                    original: None,
                    archive: None,
                    originals: archive.map(Path::to_path_buf),
                },
                &root,
            )
            .unwrap()
        };

        // 未给 --originals：源 PDF 缺失仍报错。
        let missing = check(None);
        assert_eq!(missing.exit_code(), 1);
        assert!(missing.errors.iter().any(|finding| finding.code == "E_WIT_FILE"));

        // 给 --originals：从 tar 内校验 source.sha256，0 error。
        let ok = check(Some(&originals));
        assert!(ok.is_ok(), "{:?}", ok.errors);
        assert_eq!(ok.data["originals_verified"], 1);
        assert_eq!(ok.data["originals_archive"], "originals.tar");

        // 归档包缺成员 → E_WIT_FILE。
        let partial = root.join("partial-originals.tar");
        write_tar(&partial, &[("other.pdf", &bytes)]);
        let bad = check(Some(&partial));
        assert_eq!(bad.exit_code(), 1);
        assert!(
            bad.errors
                .iter()
                .any(|finding| finding.code == "E_WIT_FILE" && finding.message.contains("正本归档包缺成员"))
        );
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn check_accepts_registry_and_rejects_broken_ones() {
        let root = temp_dir("check");
        fs::create_dir_all(root.join("textfree")).unwrap();
        fs::create_dir_all(root.join("pages")).unwrap();
        let source = root.join("source.pdf");
        build_pdf(&source, true, false);
        let textfree = root.join("textfree/copy.pdf");
        run(
            &WitnessWhat::Strip {
                pdf: source.clone(),
                out: textfree.clone(),
            },
            &root,
        )
        .unwrap();
        let pages = root.join("pages/copy.jsonl");
        write_pages_jsonl(&pages, "Hello witness");
        let registry = write_registry(&root, &source, &textfree, &pages, 1);
        let ok = run(
            &WitnessWhat::Check {
                registry: registry.clone(),
                textfree: None,
                original: None,
                archive: None,
                originals: None,
            },
            &root,
        )
        .unwrap();
        assert!(ok.is_ok(), "{:?}", ok.errors);
        assert_eq!(ok.data["copies"], 1);
        assert_eq!(ok.data["pages"], 1);

        write_pages_jsonl(&pages, "Hello\u{7} witness");
        let bad_control = run(
            &WitnessWhat::Check {
                registry: registry.clone(),
                textfree: None,
                original: None,
                archive: None,
                originals: None,
            },
            &root,
        )
        .unwrap();
        assert!(bad_control.errors.iter().any(|finding| finding.code == "E_WIT_CONTROL"));

        write_pages_jsonl(&pages, "Hello \u{E000} witness");
        let bad_pua = run(
            &WitnessWhat::Check {
                registry: registry.clone(),
                textfree: None,
                original: None,
                archive: None,
                originals: None,
            },
            &root,
        )
        .unwrap();
        assert!(bad_pua.errors.iter().any(|finding| finding.code == "E_WIT_PUA"));

        write_pages_jsonl(&pages, "Hello witness");
        fs::write(root.join("textfree/extra.pdf"), b"not a pdf").unwrap();
        let extra = run(
            &WitnessWhat::Check {
                registry: registry.clone(),
                textfree: None,
                original: None,
                archive: None,
                originals: None,
            },
            &root,
        )
        .unwrap();
        assert!(extra.errors.iter().any(|finding| finding.code == "E_WIT_UNREGISTERED"));
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn check_reports_page_gaps_and_sha_mismatch() {
        let root = temp_dir("check-gaps");
        fs::create_dir_all(root.join("textfree")).unwrap();
        fs::create_dir_all(root.join("pages")).unwrap();
        let source = root.join("source.pdf");
        build_pdf(&source, true, false);
        let textfree = root.join("textfree/copy.pdf");
        run(
            &WitnessWhat::Strip {
                pdf: source.clone(),
                out: textfree.clone(),
            },
            &root,
        )
        .unwrap();
        let pages = root.join("pages/copy.jsonl");
        write_pages_jsonl(&pages, "Hello witness");
        let registry = write_registry(&root, &source, &textfree, &pages, 2);
        let outcome = run(
            &WitnessWhat::Check {
                registry,
                textfree: None,
                original: None,
                archive: None,
                originals: None,
            },
            &root,
        )
        .unwrap();
        assert!(
            outcome
                .errors
                .iter()
                .any(|finding| finding.code == "E_WIT_PAGE_SEQ" || finding.code == "E_WIT_PAGES_COUNT"),
            "{:?}",
            outcome.errors
        );
        let mut bad = fs::read(&textfree).unwrap();
        bad.extend_from_slice(b"\n%tamper");
        fs::write(&textfree, bad).unwrap();
        let registry = root.join("registry.json");
        let outcome = run(
            &WitnessWhat::Check {
                registry,
                textfree: None,
                original: None,
                archive: None,
                originals: None,
            },
            &root,
        )
        .unwrap();
        assert!(
            outcome.errors.iter().any(|finding| finding.code == "E_WIT_SHA"),
            "{:?}",
            outcome.errors
        );
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn check_rejects_non_nfc_and_bad_hashes() {
        let root = temp_dir("check-nfc");
        fs::create_dir_all(root.join("textfree")).unwrap();
        fs::create_dir_all(root.join("pages")).unwrap();
        let source = root.join("source.pdf");
        build_pdf(&source, true, false);
        let textfree = root.join("textfree/copy.pdf");
        run(
            &WitnessWhat::Strip {
                pdf: source.clone(),
                out: textfree.clone(),
            },
            &root,
        )
        .unwrap();
        let pages = root.join("pages/copy.jsonl");
        let decomposed = "Cafe\u{301}";
        let value = json!({
            "scan_page": 1,
            "chars": decomposed.chars().count(),
            "lines": 1,
            "text": decomposed,
            "raw_sha256": sha256_text(decomposed),
            "nfc_sha256": sha256_text(decomposed),
            "status": "ok",
            "notes": "",
        });
        fs::write(&pages, format!("{value}\n")).unwrap();
        let registry = write_registry(&root, &source, &textfree, &pages, 1);
        let outcome = run(
            &WitnessWhat::Check {
                registry,
                textfree: None,
                original: None,
                archive: None,
                originals: None,
            },
            &root,
        )
        .unwrap();
        assert!(
            outcome.errors.iter().any(|finding| finding.code == "E_WIT_NFC"),
            "{:?}",
            outcome.errors
        );
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn check_textfree_audit_flags_residual_text_and_accepts_stripped_copy() {
        let root = temp_dir("check-textfree");
        fs::create_dir_all(root.join("textfree")).unwrap();
        fs::create_dir_all(root.join("pages")).unwrap();
        let source = root.join("source.pdf");
        build_pdf(&source, true, false);
        let pages = root.join("pages/copy.jsonl");
        write_pages_jsonl(&pages, "Hello witness");

        let stripped = root.join("textfree/copy.pdf");
        run(
            &WitnessWhat::Strip {
                pdf: source.clone(),
                out: stripped.clone(),
            },
            &root,
        )
        .unwrap();
        let registry = write_registry(&root, &source, &stripped, &pages, 1);
        let clean = run(
            &WitnessWhat::Check {
                registry: registry.clone(),
                textfree: Some(stripped),
                original: None,
                archive: None,
                originals: None,
            },
            &root,
        )
        .unwrap();
        assert!(clean.is_ok(), "{:?}", clean.errors);
        assert_eq!(clean.data["textfree_audit"]["audited"], true);
        assert_eq!(clean.data["textfree_audit"]["residual_pages"], 0);
        assert_eq!(clean.data["textfree_audit"]["annots"], 0);
        assert_eq!(clean.data["textfree_audit"]["embedded_files"], 0);
        assert_eq!(clean.data["textfree_audit"]["actualtext"], 0);
        assert_eq!(clean.data["textfree_audit"]["box_check"], "skipped");
        assert!(clean.data["textfree_audit"]["boxes_match"].is_null());

        // 负控：含文字的副本登记为剥离副本，抽检须报残留。
        let with_text = root.join("textfree/with_text.pdf");
        fs::copy(&source, &with_text).unwrap();
        let registry = write_registry(&root, &source, &with_text, &pages, 1);
        let dirty = run(
            &WitnessWhat::Check {
                registry,
                textfree: Some(with_text),
                original: None,
                archive: None,
                originals: None,
            },
            &root,
        )
        .unwrap();
        assert_eq!(dirty.exit_code(), 1);
        assert!(
            dirty.errors.iter().any(|finding| finding.code == "E_WIT_RESIDUAL_TEXT"),
            "{:?}",
            dirty.errors
        );
        assert_eq!(dirty.data["textfree_audit"]["residual_pages"], 1);
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn check_textfree_audit_rejects_unregistered_and_missing_copies() {
        let root = temp_dir("check-textfree-bad");
        fs::create_dir_all(root.join("textfree")).unwrap();
        fs::create_dir_all(root.join("pages")).unwrap();
        let source = root.join("source.pdf");
        build_pdf(&source, true, false);
        let textfree = root.join("textfree/copy.pdf");
        run(
            &WitnessWhat::Strip {
                pdf: source.clone(),
                out: textfree.clone(),
            },
            &root,
        )
        .unwrap();
        let pages = root.join("pages/copy.jsonl");
        write_pages_jsonl(&pages, "Hello witness");
        let registry = write_registry(&root, &source, &textfree, &pages, 1);
        let plain = run(
            &WitnessWhat::Check {
                registry: registry.clone(),
                textfree: None,
                original: None,
                archive: None,
                originals: None,
            },
            &root,
        )
        .unwrap();
        assert!(plain.is_ok(), "{:?}", plain.errors);

        // 未登记的 PDF（放在 textfree_dir 之外，避开目录互查）不得作为抽检对象。
        let stray = root.join("stray.pdf");
        fs::copy(&textfree, &stray).unwrap();
        let unregistered = run(
            &WitnessWhat::Check {
                registry: registry.clone(),
                textfree: Some(stray),
                original: None,
                archive: None,
                originals: None,
            },
            &root,
        )
        .unwrap();
        assert_eq!(unregistered.exit_code(), 1);
        assert!(
            unregistered
                .errors
                .iter()
                .any(|finding| finding.code == "E_WIT_UNREGISTERED"),
            "{:?}",
            unregistered.errors
        );
        assert_eq!(unregistered.data["textfree_audit"]["audited"], false);

        let missing = run(
            &WitnessWhat::Check {
                registry,
                textfree: Some(root.join("nope.pdf")),
                original: None,
                archive: None,
                originals: None,
            },
            &root,
        )
        .unwrap_err();
        assert_eq!(missing.exit_code(), 2);
        let _ = fs::remove_dir_all(&root);
    }

    /// 残留审计用例的根目录：建好 `textfree/` 与 `pages/` 两个登记目录。
    fn audit_root(tag: &str) -> PathBuf {
        let root = temp_dir(tag);
        fs::create_dir_all(root.join("textfree")).unwrap();
        fs::create_dir_all(root.join("pages")).unwrap();
        root
    }

    /// 把 `source` 剥离到 `root/textfree/copy.pdf`，返回副本与 pages.jsonl 路径。
    fn audit_strip(root: &Path, source: &Path) -> (PathBuf, PathBuf) {
        let textfree = root.join("textfree/copy.pdf");
        let pages = root.join("pages/copy.jsonl");
        write_pages_jsonl(&pages, "Hello witness");
        let outcome = run(
            &WitnessWhat::Strip {
                pdf: source.to_path_buf(),
                out: textfree.clone(),
            },
            root,
        )
        .unwrap();
        assert!(outcome.is_ok(), "{:?}", outcome.errors);
        (textfree, pages)
    }

    /// 在首页挂一个注释（模拟剥离后仍留、外观流可藏文字的注记）。
    fn add_page_annotation(path: &Path) {
        let mut doc = Document::load(path).unwrap();
        let page_id = *doc.get_pages().get(&1).unwrap();
        let annot_id = doc.add_object(dictionary! {
            "Type" => "Annot",
            "Subtype" => "Text",
            "Rect" => Object::Array(vec![
                Object::Integer(72),
                Object::Integer(700),
                Object::Integer(120),
                Object::Integer(740),
            ]),
            "Contents" => Object::string_literal("sticky note"),
            "NM" => Object::string_literal("unit-annot"),
        });
        let page = doc.get_object_mut(page_id).unwrap().as_dict_mut().unwrap();
        page.set("Annots", Object::Array(vec![Object::Reference(annot_id)]));
        doc.save(path).unwrap();
    }

    /// 在文档级 `/Root /Names /EmbeddedFiles` 挂一个附件（模拟 OCR 结果藏于附件）。
    fn add_embedded_file(path: &Path) {
        let mut doc = Document::load(path).unwrap();
        let catalog_id = doc.trailer.get(b"Root").unwrap().as_reference().unwrap();
        let payload_id = doc.add_object(Stream::new(
            dictionary! { "Type" => "EmbeddedFile", "Subtype" => "text/plain" },
            b"OCR text hidden in an attachment".to_vec(),
        ));
        let filespec_id = doc.add_object(dictionary! {
            "Type" => "Filespec",
            "F" => Object::string_literal("ocr.txt"),
            "EF" => dictionary! { "F" => payload_id },
        });
        let names_id = doc.add_object(dictionary! {
            "EmbeddedFiles" => dictionary! {
                "Names" => Object::Array(vec![
                    Object::string_literal("ocr.txt"),
                    Object::Reference(filespec_id),
                ]),
            },
        });
        let catalog = doc.get_object_mut(catalog_id).unwrap().as_dict_mut().unwrap();
        catalog.set("Names", Object::Reference(names_id));
        doc.save(path).unwrap();
    }

    /// 改写首页 `MediaBox`（构造页框不一致的副本）。
    fn set_media_box(path: &Path, values: [i64; 4]) {
        let mut doc = Document::load(path).unwrap();
        let page_id = *doc.get_pages().get(&1).unwrap();
        let page = doc.get_object_mut(page_id).unwrap().as_dict_mut().unwrap();
        page.set(
            "MediaBox",
            Object::Array(values.iter().map(|value| Object::Integer(*value)).collect()),
        );
        doc.save(path).unwrap();
    }

    /// 把首页文字包进带 `/ActualText` 的标记内容：`strip` 只删 `Tj`，标记内容与属性会留下。
    fn set_actualtext_content(path: &Path) {
        let mut doc = Document::load(path).unwrap();
        let page_id = *doc.get_pages().get(&1).unwrap();
        let content = b"q 100 0 0 100 10 10 cm /Im1 Do Q /Span << /ActualText (hidden ocr text) >> BDC \
                        BT /F1 12 Tf 72 720 Td (visible text) Tj ET EMC";
        doc.change_page_content(page_id, content.to_vec()).unwrap();
        doc.save(path).unwrap();
    }

    #[test]
    fn check_textfree_audit_flags_page_annotations() {
        let root = audit_root("check-annot");
        let source = root.join("source.pdf");
        build_pdf(&source, true, false);
        let (textfree, pages) = audit_strip(&root, &source);
        add_page_annotation(&textfree);
        let registry = write_registry(&root, &source, &textfree, &pages, 1);
        let outcome = run(
            &WitnessWhat::Check {
                registry,
                textfree: Some(textfree.clone()),
                original: None,
                archive: None,
                originals: None,
            },
            &root,
        )
        .unwrap();
        assert_eq!(outcome.exit_code(), 1);
        assert!(
            outcome
                .errors
                .iter()
                .any(|finding| finding.code == "E_WIT_TEXTFREE_ANNOT"),
            "{:?}",
            outcome.errors
        );
        assert_eq!(outcome.data["textfree_audit"]["annots"], 1);
        assert_eq!(outcome.data["textfree_audit"]["pages"], 1);
        assert_eq!(outcome.data["textfree_audit"]["embedded_files"], 0);
        assert_eq!(outcome.data["textfree_audit"]["actualtext"], 0);
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn check_textfree_audit_flags_embedded_files() {
        let root = audit_root("check-embed");
        let source = root.join("source.pdf");
        build_pdf(&source, true, false);
        let (textfree, pages) = audit_strip(&root, &source);
        add_embedded_file(&textfree);
        let registry = write_registry(&root, &source, &textfree, &pages, 1);
        let outcome = run(
            &WitnessWhat::Check {
                registry,
                textfree: Some(textfree.clone()),
                original: None,
                archive: None,
                originals: None,
            },
            &root,
        )
        .unwrap();
        assert_eq!(outcome.exit_code(), 1);
        assert!(
            outcome
                .errors
                .iter()
                .any(|finding| finding.code == "E_WIT_TEXTFREE_EMBED"),
            "{:?}",
            outcome.errors
        );
        assert_eq!(outcome.data["textfree_audit"]["embedded_files"], 1);
        assert_eq!(outcome.data["textfree_audit"]["annots"], 0);
        assert_eq!(outcome.data["textfree_audit"]["actualtext"], 0);
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn check_textfree_audit_flags_actualtext_marked_content() {
        let root = audit_root("check-actualtext");
        let source = root.join("source.pdf");
        build_pdf(&source, true, false);
        set_actualtext_content(&source);
        let (textfree, pages) = audit_strip(&root, &source);
        // 剥离只删 Tj：副本仍保留 BDC／EMC 与 /ActualText 属性，文字内容以「不可见却可复制」形式留下。
        let copy_content = read_page_content(&textfree);
        assert!(
            copy_content
                .windows(b"/ActualText".len())
                .any(|window| window == b"/ActualText"),
            "副本应保留标记内容"
        );
        assert!(!copy_content.windows(2).any(|window| window == b"Tj"));
        let registry = write_registry(&root, &source, &textfree, &pages, 1);
        let outcome = run(
            &WitnessWhat::Check {
                registry,
                textfree: Some(textfree.clone()),
                original: None,
                archive: None,
                originals: None,
            },
            &root,
        )
        .unwrap();
        assert_eq!(outcome.exit_code(), 1);
        assert!(
            outcome
                .errors
                .iter()
                .any(|finding| finding.code == "E_WIT_TEXTFREE_ACTUALTEXT"),
            "{:?}",
            outcome.errors
        );
        assert_eq!(outcome.data["textfree_audit"]["actualtext"], 1);
        assert_eq!(outcome.data["textfree_audit"]["residual_pages"], 0);
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn check_textfree_audit_compares_boxes_with_original() {
        let root = audit_root("check-boxes");
        let source = root.join("source.pdf");
        build_pdf(&source, true, false);
        let (textfree, pages) = audit_strip(&root, &source);
        let registry = write_registry(&root, &source, &textfree, &pages, 1);

        // 缺原件：跳过页框比对，字段记为 skipped／null（不判违例）。
        let skipped = run(
            &WitnessWhat::Check {
                registry: registry.clone(),
                textfree: Some(textfree.clone()),
                original: None,
                archive: None,
                originals: None,
            },
            &root,
        )
        .unwrap();
        assert!(skipped.is_ok(), "{:?}", skipped.errors);
        assert_eq!(skipped.data["textfree_audit"]["box_check"], "skipped");
        assert!(skipped.data["textfree_audit"]["boxes_match"].is_null());

        // 原件与副本同框：通过。
        let matching = run(
            &WitnessWhat::Check {
                registry: registry.clone(),
                textfree: Some(textfree.clone()),
                original: Some(source.clone()),
                archive: None,
                originals: None,
            },
            &root,
        )
        .unwrap();
        assert!(matching.is_ok(), "{:?}", matching.errors);
        assert_eq!(matching.data["textfree_audit"]["box_check"], "ok");
        assert_eq!(matching.data["textfree_audit"]["boxes_match"], true);
        assert_eq!(matching.data["textfree_audit"]["original"], "source.pdf");

        // 副本 MediaBox 被改后重新登记：逐页比对必须报。
        set_media_box(&textfree, [0, 0, 600, 800]);
        let registry = write_registry(&root, &source, &textfree, &pages, 1);
        let mismatched = run(
            &WitnessWhat::Check {
                registry: registry.clone(),
                textfree: Some(textfree.clone()),
                original: Some(source.clone()),
                archive: None,
                originals: None,
            },
            &root,
        )
        .unwrap();
        assert_eq!(mismatched.exit_code(), 1);
        assert!(
            mismatched
                .errors
                .iter()
                .any(|finding| finding.code == "E_WIT_TEXTFREE_BOX"),
            "{:?}",
            mismatched.errors
        );
        assert_eq!(mismatched.data["textfree_audit"]["box_check"], "mismatch");
        assert_eq!(mismatched.data["textfree_audit"]["boxes_match"], false);

        // 只给 --original 不给 --textfree 属参数误用（E_DATA，退出 3）。
        let misuse = run(
            &WitnessWhat::Check {
                registry,
                textfree: None,
                original: Some(source),
                archive: None,
                originals: None,
            },
            &root,
        )
        .unwrap_err();
        assert_eq!(misuse.exit_code(), 3);
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn cli_registers_witness_subcommands() {
        use clap::Parser;
        let cli = crate::cli::Cli::try_parse_from([
            "thorndike",
            "witness",
            "extract",
            "a.pdf",
            "--out",
            "b.jsonl",
            "--pages",
            "1-2",
        ])
        .unwrap();
        assert!(matches!(cli.command, crate::cli::Command::Witness { .. }));

        let cli = crate::cli::Cli::try_parse_from([
            "thorndike",
            "witness",
            "check",
            "registry.json",
            "--textfree",
            "textfree/copy.pdf",
            "--original",
            "sources/original.pdf",
            "--archive",
            "archive.tar",
            "--originals",
            "originals.tar",
        ])
        .unwrap();
        match cli.command {
            crate::cli::Command::Witness {
                what:
                    WitnessWhat::Check {
                        textfree,
                        original,
                        archive,
                        originals,
                        ..
                    },
            } => {
                assert_eq!(textfree, Some(PathBuf::from("textfree/copy.pdf")));
                assert_eq!(original, Some(PathBuf::from("sources/original.pdf")));
                assert_eq!(archive, Some(PathBuf::from("archive.tar")));
                assert_eq!(originals, Some(PathBuf::from("originals.tar")));
            }
            _ => panic!("witness check 未注册"),
        }
        let missing = crate::cli::Cli::try_parse_from([
            "thorndike",
            "witness",
            "check",
            "registry.json",
            "--original",
            "sources/original.pdf",
        ]);
        assert!(missing.is_err(), "--original 须与 --textfree 同用");
    }

    #[test]
    fn registry_reshapes_legacy_registry_derives_dirs_and_adopts_disk_pdfs() {
        let root = temp_dir("registry-reshape");
        fs::create_dir_all(root.join("_sources")).unwrap();
        fs::create_dir_all(root.join("textfree")).unwrap();
        let source = root.join("_sources/vol1_sample.pdf");
        build_pdf(&source, true, false);
        let extra_source = root.join("_sources/vol1_extra.pdf");
        build_pdf(&extra_source, true, false);
        let copy = root.join("textfree/copy_main.pdf");
        build_pdf(&copy, false, false);
        let extra_copy = root.join("textfree/vol1_extra.pdf");
        build_pdf(&extra_copy, false, false);
        let orphan_copy = root.join("textfree/vol2_orphan.pdf");
        build_pdf(&orphan_copy, false, false);
        let excluded_copy = root.join("textfree/vol3_excluded.pdf");
        build_pdf(&excluded_copy, false, false);
        let (copy_sha, copy_bytes) = sha256_file(&copy).unwrap();
        let hex_aa = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
        let hex_bb = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";
        let hex_cc = "cccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccc";
        let legay = json!({
            "excluded": [
                {"copy_id": "vol3_excluded", "role": "base", "text_layer": "yes"}
            ],
            "copies": [
                "not-an-object",
                {
                    "copy_id": "vol1_sample",
                    "volume": 1,
                    "pages": 1,
                    "source_file": "_sources/vol1_sample.pdf",
                    "source_sha256": hex_aa,
                    "textfree": {"path": "textfree/copy_main.pdf", "sha256": copy_sha, "bytes": copy_bytes, "pdf_pages": 1},
                    "archive_path": "pages/vol1_sample.jsonl",
                    "status_counts": {"ok": 1},
                    "role": "base",
                    "producer": "unit-test",
                },
                {
                    "copy_id": "vol1_sample_parcial",
                    "volume": 1,
                    "pages": 2,
                    "textfree": {"path": "textfree/other.pdf", "sha256": hex_bb, "pdf_pages": 2},
                    "archive_path": "pages/other.jsonl",
                    "status_counts": {"ok": 1},
                    "text_layer": "yes",
                },
                {
                    "copy_id": "vol2_nolayer",
                    "volume": 2,
                    "text_layer": "no",
                    "textfree": {"path": "textfree/nolayer.pdf", "sha256": hex_cc, "pdf_pages": 1},
                },
                {
                    "volume": 3,
                    "pages": 1,
                    "textfree": {"path": "textfree/missing-id.pdf", "sha256": hex_cc, "pdf_pages": 1},
                },
            ],
        });
        let input = root.join("registry-old.json");
        fs::write(&input, serde_json::to_string_pretty(&legay).unwrap()).unwrap();
        let output = root.join("registry-new.json");
        let outcome = run(
            &WitnessWhat::Registry {
                registry: input,
                out: Some(output.clone()),
            },
            &root,
        )
        .unwrap();
        assert_eq!(outcome.exit_code(), 0);
        assert_eq!(outcome.data["copies"], 6);
        assert_eq!(outcome.data["adopted_from_disk"], 2);
        // excluded 的盘上副本不得被补登进 copies（C-09）。
        let rendered: Value = serde_json::from_str(&fs::read_to_string(&output).unwrap()).unwrap();
        let copies_out = rendered["copies"].as_array().unwrap();
        assert!(
            !copies_out.iter().any(|c| c["copy_id"] == "vol3_excluded"),
            "{rendered}"
        );
        assert!(
            copies_out.iter().any(|c| c["copy_id"] == "vol2_orphan"),
            "补登仍应包含未排除的孤儿副本"
        );
        assert_eq!(outcome.data["scope_full"], 3);
        assert_eq!(outcome.data["text_layer_no"], 1);
        assert_eq!(outcome.data["textfree_dir"], "textfree");
        assert_eq!(outcome.data["pages_dir"], "pages");
        assert!(
            outcome
                .warnings
                .iter()
                .filter(|finding| finding.code == "W_WIT_REGISTRY")
                .count()
                >= 4,
            "{:?}",
            outcome.warnings
        );
        assert!(
            outcome
                .warnings
                .iter()
                .any(|finding| finding.code == "W_WIT_REGISTRY" && finding.message.contains("补登时未找到原件")),
            "{:?}",
            outcome.warnings
        );

        let new_text = fs::read_to_string(&output).unwrap();
        let new_value: Value = serde_json::from_str::<Value>(&new_text).unwrap();
        assert_eq!(new_value["schema"], REGISTRY_SCHEMA);
        assert_eq!(new_value["textfree_dir"], "textfree");
        assert_eq!(new_value["pages_dir"], "pages");
        let new_copies = new_value["copies"].as_array().unwrap();
        assert_eq!(new_copies.len(), 6);
        for (index, entry) in new_copies.iter().enumerate() {
            match index {
                0 => {
                    assert_eq!(entry["copy_id"], "vol1_sample");
                    assert_eq!(entry["scope"], "full");
                    assert_eq!(entry["source"]["path"], "_sources/vol1_sample.pdf");
                    assert_eq!(entry["source"]["sha256"], hex_aa);
                    assert_eq!(entry["pages"]["path"], "pages/vol1_sample.jsonl");
                    assert_eq!(entry["pages"]["records"], 1);
                    assert_eq!(entry["pages"]["from_scan_page"], 1);
                    assert_eq!(entry["pages"]["to_scan_page"], 1);
                    assert_eq!(entry["role"], "base");
                }
                1 => {
                    assert_eq!(entry["copy_id"], "vol1_sample_parcial");
                    assert_eq!(entry["scope"], "sample");
                    assert_eq!(entry["pages"]["records"], 1);
                }
                2 => {
                    assert_eq!(entry["copy_id"], "vol2_nolayer");
                    assert_eq!(entry["text_layer"], "no");
                    assert!(entry["pages"].is_null(), "无文本层不要求 pages 对象");
                }
                3 => {
                    assert_eq!(entry["copy_id"], "");
                    assert_eq!(entry["scope"], "full");
                }
                4 => {
                    assert_eq!(entry["copy_id"], "vol1_extra");
                    assert_eq!(entry["adopted_from_disk"], true);
                    assert_eq!(entry["volume"], 1);
                    assert_eq!(entry["text_layer"], "no");
                    assert_eq!(entry["source"]["path"], "_sources/vol1_extra.pdf");
                    assert_eq!(entry["source"]["pdf_pages"], 1);
                }
                5 => {
                    assert_eq!(entry["copy_id"], "vol2_orphan");
                    assert_eq!(entry["adopted_from_disk"], true);
                    assert_eq!(entry["source"]["path"], "");
                    assert_eq!(entry["source"]["pdf_pages"], 0);
                }
                _ => panic!("多余的登记条目"),
            }
        }
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn registry_rejects_malfolmed_inputs() {
        let root = temp_dir("registry-errors");
        let cases = [
            ("not-object", "[1, 2]"),
            ("missing-copies", "{}"),
            ("empty-copies", "{\"copies\": []}"),
            ("undirivable-textfree-dir", "{\"copies\": [{\"copy_id\": \"x\"}]}"),
        ];
        for (tag, content) in cases {
            let input = root.join(format!("{tag}.json"));
            fs::write(&input, content).unwrap();
            let output = root.join(format!("{tag}-out.json"));
            let err = run(
                &WitnessWhat::Registry {
                    registry: input,
                    out: Some(output),
                },
                &root,
            )
            .unwrap_err();
            assert_eq!(err.exit_code(), 3);
        }
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn check_pages_file_flags_all_malfolmed_records() {
        let root = audit_root("check-bad-pages");
        let source = root.join("source.pdf");
        build_pdf(&source, true, false);
        let textfree = root.join("textfree/copy.pdf");
        build_pdf(&textfree, false, false);
        let pages = root.join("pages/bad.jsonl");
        let mut content = String::new();
        content.push_str("{bad\n");
        content.push_str("[1, 2]\n");
        content.push_str("{\"status\": \"ok\"}\n");
        content.push_str("{\"scan_page\": 5000000000, \"status\": \"ok\"}\n");
        let page1 = json!({
            "scan_page": 1,
            "chars": 5,
            "lines": 1,
            "text": "Hello",
            "raw_sha256": sha256_text("Hello"),
            "nfc_sha256": sha256_text("Hello"),
            "status": "ok",
            "notes": "",
        });
        content.push_str(&page1.to_string());
        content.push('\n');
        let crinkled_text = "e\u{301}\u{0}\u{E000}end\n";
        let page2 = json!({
            "scan_page": 2,
            "chars": 999,
            "lines": 999,
            "text": crinkled_text,
            "raw_sha256": "xy",
            "nfc_sha256": "xy",
            "status": "weird",
            "notes": "",
        });
        content.push_str(&page2.to_string());
        content.push('\n');
        let page3 = json!({
            "scan_page": 3,
            "chars": 0,
            "lines": 0,
            "text": "",
            "raw_sha256": sha256_text(""),
            "nfc_sha256": sha256_text(""),
            "status": "ok",
            "notes": "",
        });
        content.push_str(&page3.to_string());
        content.push('\n');
        let page4 = json!({
            "scan_page": 4,
            "chars": 1,
            "lines": 1,
            "text": "x",
            "raw_sha256": sha256_text("x"),
            "nfc_sha256": sha256_text("x"),
            "status": "empty",
            "notes": "",
        });
        content.push_str(&page4.to_string());
        content.push('\n');
        let page5 = json!({
            "scan_page": 5,
            "chars": 1,
            "lines": 1,
            "text": "g",
            "raw_sha256": sha256_text("g"),
            "nfc_sha256": sha256_text("g"),
            "status": "garbage",
            "notes": "",
        });
        content.push_str(&page5.to_string());
        content.push('\n');
        let page6 = json!({
            "scan_page": 6,
            "chars": 2,
            "lines": 1,
            "text": "ok",
            "raw_sha256": sha256_text("ok"),
            "nfc_sha256": sha256_text("ok"),
            "status": "ok",
            "notes": "",
        });
        content.push_str(&page6.to_string());
        content.push('\n');
        fs::write(&pages, content).unwrap();

        let (source_sha, _) = sha256_file(&source).unwrap();
        let (textfree_sha, _) = sha256_file(&textfree).unwrap();
        let value = json!({
            "schema": REGISTRY_SCHEMA,
            "textfree_dir": "textfree",
            "pages_dir": "pages",
            "copies": [{
                "copy_id": "crinkled",
                "volume": 1,
                "scope": "full",
                "source": {"path": "source.pdf", "sha256": source_sha, "pdf_pages": 1},
                "textfree": {"path": "textfree/copy.pdf", "sha256": textfree_sha, "pdf_pages": 1},
                "pages": {"path": "pages/bad.jsonl", "records": 6, "from_scan_page": 1, "to_scan_page": 6},
                "text_layer": "yes",
            }],
        });
        let registry = root.join("registry.json");
        fs::write(&registry, serde_json::to_string_pretty(&value).unwrap()).unwrap();
        let outcome = run(
            &WitnessWhat::Check {
                registry,
                textfree: None,
                original: None,
                archive: None,
                originals: None,
            },
            &root,
        )
        .unwrap();
        assert_eq!(outcome.exit_code(), 1);
        for code in [
            "E_WIT_PAGE_JSON",
            "E_WIT_PAGE_FIELD",
            "E_WIT_PAGE_SEQ",
            "E_WIT_STATUS",
            "E_WIT_HASH",
            "E_WIT_CHARS",
            "E_WIT_LINES",
            "E_WIT_NFC",
            "E_WIT_CONTROL",
            "E_WIT_PUA",
            "E_WIT_PAGES_COUNT",
        ] {
            assert!(
                outcome.errors.iter().any(|finding| finding.code == code),
                "缺 {code}：{:?}",
                outcome.errors
            );
        }
        let _ = fs::remove_dir_all(&root);
    }
}
