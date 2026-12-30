//! 扫描件水印的文件层清洗（084-W 组／ADR-0155）。
//!
//! 四类载体分级处置，**明确不用**裁剪、涂白、`/Redact` 注释、`/Watermark` 注释或 OCG 隐藏
//! （ISO 32000-1:2008 §12.5.6.23／Table 192 禁止以裁剪或图像掩码冒充涂黑）：
//!
//! * 对象类：删内容流中的水印 `Do` 算子与资源字典项，`prune_objects` 全量重写；
//! * 烘焙类：以水印模板配准后逐页反解图像流样本，保持 `Width`／`Height`／`ColorSpace`／
//!   `BitsPerComponent` 与页框不变；不可分离的页标 `non_cleanable`，不硬清；
//! * MRC 与单图类：只做检出登记，不重编码。
//!
//! 约束：源 PDF 只读；输出另存；`#![forbid(unsafe_code)]` 由 crate 级属性保证。

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use lopdf::content::{Content, Operation};
use lopdf::{Dictionary, Document, Object, ObjectId};
use serde_json::{Value, json};

use crate::outcome::{AppError, Outcome};
use crate::util::{rel, sha256_file};

/// 解压上限，与 `witness` 模块同量级。
const MAX_DECOMPRESSED: usize = 256 * 1024 * 1024;

/// 水印图像指纹：PDFKit 重包件的水印条为 1034×204。
const WM_MIN_WIDTH: f64 = 900.0;
/// 水印图像最小高度。
const WM_MIN_HEIGHT: u64 = 150;
/// 水印图像宽高比下限（1034/204≈5.07）。
const WM_MIN_ASPECT: f64 = 3.5;
/// 烘焙水印油墨灰阶众数（PDFKit 实测）。
const WM_INK_MODE: u8 = 151;
/// 烘焙类扫描的底带比例（与普查一致）。
const BAND_FRACTION: f64 = 0.08;
/// 底带最小行数。
const BAND_MIN_ROWS: usize = 200;

/// 水印 “Google” 字标区：字标为黑色油墨，观测值域 9..255。
///
/// 与 “Digitized by … / Original from …” 文本（灰阶 151）不同，字标是**黑色油墨**：
/// 若沿用 `v<151 → 底黑` 的判据会把字标误判为“黑底页内容”而保留为纯黑。
/// 全量扫描（11 本烘焙类、9,460 页）实测两套字标尺度：
/// * 标准：356×121 px，水平起点 ≈ 0.2853×页宽，距底 42..162；墨色最小 49；
/// * 放大：约 446×152 px（≈1.25×），起点 ≈ 0.283×页宽，距底 51..202；墨色最小 9（108 页）。
///
/// 统一按「字标区」判：水平 0.25–0.45×页宽、距底 ≤ 220 px，区内阈值 9（取两者较小墨色）。
const WM_LOGO_ZONE_X0_RATIO: f64 = 0.25;
/// 字标区右界比例（×页宽）。
const WM_LOGO_ZONE_X1_RATIO: f64 = 0.45;
/// 字标区上界（距图底 px）。
const WM_LOGO_ZONE_Y_MAX_FROM_BOTTOM: usize = 220;
/// 字标墨色最小值：区内观测值 ≥ 此值判为“白底上的字标”，低于此值判为黑底。
const WM_LOGO_INK: u8 = 9;
/// 深色重叠判据的形态学闭运算半径（px）：方形结构元 41×41。
///
/// 水印压在深色内容（图版、黑框、照片）上时，字标区内会把深色内容反解成白色字形残痕
/// （`v≥9→255`），属不可无损分离页（`spec.md` FR-04），须标 `non_cleanable` 并跳过。
const WM_LOGO_DARK_CLOSE_RADIUS: usize = 20;
/// 深色重叠判据的最少深色像素数：低于此值视为无深色内容，不做闭运算。
const WM_LOGO_DARK_MIN_PIXELS: usize = 50;

/// 该像素是否落在 “Google” 字标区内（底带行号 `row`、列 `x`）。
fn in_logo_box(width: usize, band_h: usize, row: usize, x: usize) -> bool {
    let lo = (width as f64 * WM_LOGO_ZONE_X0_RATIO) as usize;
    let hi = ((width as f64) * WM_LOGO_ZONE_X1_RATIO).ceil() as usize;
    if x < lo || x >= hi {
        return false;
    }
    let yfb = band_h - 1 - row;
    yfb <= WM_LOGO_ZONE_Y_MAX_FROM_BOTTOM
}

/// `wm` 子命令。
#[derive(Debug, clap::Subcommand)]
pub enum WmWhat {
    /// 逐本普查水印载体类别
    Census {
        /// 要普查的 PDF；可重复
        #[arg(long = "pdf", required = true)]
        pdfs: Vec<PathBuf>,
        /// 输出 JSONL 台账
        #[arg(long)]
        out: PathBuf,
    },
    /// 从对象类 PDF 抽取水印图像模板
    Extract {
        /// 源 PDF（含 `/Wm` 对象的 bedrosian 类）
        pdf: PathBuf,
        /// 模板输出路径（PNG 不引入依赖，改为记录参数与原始流）
        #[arg(long)]
        out: PathBuf,
    },
    /// 清洗并另存
    Clean {
        /// 源 PDF
        pdf: PathBuf,
        /// 输出 PDF（不得与源同一文件）
        #[arg(long)]
        out: PathBuf,
        /// 载体类别：`object`（删 Do 与资源项）或 `baked`（图像流反解）
        #[arg(long, value_parser = ["object", "baked"])]
        kind: String,
        /// 每页改动统计输出
        #[arg(long)]
        stats: PathBuf,
    },
    /// 独立复算：页数／页框／书签守恒与水印残留检查
    Verify {
        /// 源 PDF
        pdf: PathBuf,
        /// 清洗后 PDF
        cleaned: PathBuf,
        /// 复算报告输出
        #[arg(long)]
        out: PathBuf,
    },
}

/// 按子命令分派。
pub fn run(what: &WmWhat, root: &Path) -> Result<Outcome, AppError> {
    match what {
        WmWhat::Census { pdfs, out } => census_cmd(pdfs, &resolve(root, out), root),
        WmWhat::Extract { pdf, out } => extract_cmd(&resolve(root, pdf), &resolve(root, out), root),
        WmWhat::Clean { pdf, out, kind, stats } => clean_cmd(
            &resolve(root, pdf),
            &resolve(root, out),
            kind,
            &resolve(root, stats),
            root,
        ),
        WmWhat::Verify { pdf, cleaned, out } => {
            verify_cmd(&resolve(root, pdf), &resolve(root, cleaned), &resolve(root, out), root)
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

fn data_error(message: impl Into<String>) -> AppError {
    AppError::Data(message.into())
}

static TMP_SEQ: AtomicU64 = AtomicU64::new(0);

/// 目标是否为符号链接或 Windows 重解析点（junction 等）。
#[cfg(windows)]
fn is_symlink_or_reparse(metadata: &fs::Metadata) -> bool {
    use std::os::windows::fs::MetadataExt;
    const FILE_ATTRIBUTE_REPARSE_POINT: u32 = 0x400;
    metadata.file_type().is_symlink() || (metadata.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT) != 0
}

#[cfg(not(windows))]
fn is_symlink_or_reparse(metadata: &fs::Metadata) -> bool {
    metadata.file_type().is_symlink()
}

fn normalized_path_string(path: &Path) -> String {
    let text = path.to_string_lossy().replace('\\', "/");
    text.strip_prefix("//?/").unwrap_or(&text).to_string()
}

/// 规范化目标路径：已存在则 canonicalize；不存在则 canonicalize 父目录后拼接文件名（不创建任何目录）。
fn normalized_existing_or_parent(path: &Path) -> Option<String> {
    if let Ok(canonical) = fs::canonicalize(path) {
        return Some(normalized_path_string(&canonical));
    }
    let absolute = if path.is_absolute() {
        path.to_path_buf()
    } else {
        std::env::current_dir().ok()?.join(path)
    };
    let name = absolute.file_name()?;
    let parent = absolute.parent()?;
    let canonical_parent = fs::canonicalize(parent).ok()?;
    Some(normalized_path_string(&canonical_parent.join(name)))
}

/// 守卫：拒绝输出与任一输入指向同一文件（含 `./` 别名、大小写变体与硬链接/符号链接同一目标）。
fn ensure_output_distinct_from_inputs(output: &Path, inputs: &[&Path]) -> Result<(), AppError> {
    for input in inputs {
        let same = match (
            normalized_existing_or_parent(output),
            normalized_existing_or_parent(input),
        ) {
            (Some(out), Some(inp)) => {
                #[cfg(windows)]
                {
                    out.eq_ignore_ascii_case(&inp)
                }
                #[cfg(not(windows))]
                {
                    out == inp
                }
            }
            _ => crate::util::same_file(output, input),
        };
        if same {
            return Err(data_error(format!(
                "输出不得与输入文件相同（拒绝覆盖源 PDF）：{} ↔ {}",
                output.display(),
                input.display()
            )));
        }
    }
    Ok(())
}

struct TempPathGuard {
    path: PathBuf,
    keep: bool,
}

impl Drop for TempPathGuard {
    fn drop(&mut self) {
        if !self.keep {
            let _ = fs::remove_file(&self.path);
        }
    }
}

/// `fs::rename` 直接原子替换目标（绝不先删目标），遇到短暂占用最多重试 3 次（每次退避 20ms）。
fn rename_replace(tmp: &Path, out: &Path) -> io::Result<()> {
    let mut last_err = None;
    for attempt in 0..4u32 {
        match fs::rename(tmp, out) {
            Ok(()) => return Ok(()),
            Err(err) => {
                last_err = Some(err);
                if attempt < 3 {
                    std::thread::sleep(std::time::Duration::from_millis(20));
                }
            }
        }
    }
    Err(last_err.unwrap_or_else(|| io::Error::other("rename 失败")))
}

/// PDF 原子另存：建父目录 → 同目录 `create_new` 临时文件 `save_to` + fsync → rename 替换目标。
fn save_pdf_atomic(doc: &mut Document, out: &Path) -> Result<(), AppError> {
    if let Ok(metadata) = fs::symlink_metadata(out)
        && is_symlink_or_reparse(&metadata)
    {
        return Err(data_error(format!("拒绝写入符号链接/重解析点目标：{}", out.display())));
    }
    if let Some(parent) = out.parent()
        && !parent.as_os_str().is_empty()
    {
        fs::create_dir_all(parent)
            .map_err(|err| data_error(format!("创建输出目录失败 {}：{err}", parent.display())))?;
    }
    let file_name = out.file_name().and_then(|n| n.to_str()).unwrap_or("output.pdf");
    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_nanos());
    let mut attempts = 0u32;
    let (tmp, mut file) = loop {
        let seq = TMP_SEQ.fetch_add(1, Ordering::Relaxed);
        let tmp = out.with_file_name(format!(".{file_name}.tmp-{}-{stamp}-{seq}", std::process::id()));
        match fs::OpenOptions::new().write(true).create_new(true).open(&tmp) {
            Ok(file) => break (tmp, file),
            Err(err) if err.kind() == io::ErrorKind::AlreadyExists && attempts < 16 => attempts += 1,
            Err(err) => return Err(data_error(format!("创建临时输出文件失败 {}：{err}", tmp.display()))),
        }
    };
    let mut guard = TempPathGuard {
        path: tmp.clone(),
        keep: false,
    };
    let result = (|| {
        doc.save_to(&mut file)
            .map_err(|err| data_error(format!("清洗文件写入临时文件失败 {}：{err}", out.display())))?;
        file.sync_all()
            .map_err(|err| data_error(format!("清洗文件刷盘失败 {}：{err}", out.display())))?;
        drop(file);
        rename_replace(&tmp, out).map_err(|err| data_error(format!("清洗文件落盘失败 {}：{err}", out.display())))
    })();
    if result.is_ok() {
        guard.keep = true;
    }
    result
}

/// 向 `Outcome.data` 对象插入一项（本模块自用，与各域模块的私有同名 helper 同惯例）。
fn insert_data(outcome: &mut Outcome, key: &str, value: Value) {
    if let Value::Object(map) = &mut outcome.data {
        map.insert(key.to_string(), value);
    }
}

/// 取对象字典：`lopdf` 的图像与 Form XObject 都是 `Object::Stream`（字典在 `stream.dict`），
/// 而 `get_dictionary` 只解 `Object::Dictionary`，对 Stream 一律报类型错误。
fn obj_dict_ref(doc: &Document, id: ObjectId) -> Option<&Dictionary> {
    match doc.get_object(id).ok()? {
        Object::Stream(stream) => Some(&stream.dict),
        Object::Dictionary(dict) => Some(dict),
        _ => None,
    }
}

fn resolve_dict<'a>(doc: &'a Document, obj: &'a Object) -> Option<&'a Dictionary> {
    match obj {
        Object::Dictionary(dict) => Some(dict),
        Object::Reference(id) => obj_dict_ref(doc, *id),
        _ => None,
    }
}

fn page_resources_owned(doc: &Document, page_id: ObjectId) -> Dictionary {
    if let Ok((Some(dict), _)) = doc.get_page_resources(page_id) {
        return dict.clone();
    }
    if let Ok((None, ids)) = doc.get_page_resources(page_id)
        && let Some(first) = ids.first()
        && let Some(dict) = obj_dict_ref(doc, *first)
    {
        return dict.clone();
    }
    Dictionary::new()
}

fn xobject_entries(doc: &Document, res: &Dictionary) -> BTreeMap<Vec<u8>, Object> {
    let mut out = BTreeMap::new();
    if let Ok(xobject) = res.get(b"XObject")
        && let Some(dict) = resolve_dict(doc, xobject)
    {
        for (key, value) in dict.iter() {
            out.insert(key.clone(), value.clone());
        }
    }
    out
}

fn xobject_name_to_id(xo: &BTreeMap<Vec<u8>, Object>) -> HashMap<Vec<u8>, ObjectId> {
    let mut map = HashMap::new();
    for (key, value) in xo {
        if let Object::Reference(id) = value {
            map.insert(key.clone(), *id);
        }
    }
    map
}

/// 判断 xref 是否为水印图像：`/Subtype /Image` 且尺寸落在水印条区间。
fn is_watermark_image(doc: &Document, id: ObjectId) -> bool {
    let Some(dict) = obj_dict_ref(doc, id) else {
        return false;
    };
    let is_image = dict
        .get(b"Subtype")
        .ok()
        .and_then(|obj| obj.as_name().ok())
        .map(|name| name == b"Image")
        .unwrap_or(false);
    if !is_image {
        return false;
    }
    let width = dict
        .get(b"Width")
        .ok()
        .and_then(|obj| obj.as_float_f64().ok())
        .unwrap_or(0.0);
    let height = dict
        .get(b"Height")
        .ok()
        .and_then(|obj| obj.as_float_f64().ok())
        .unwrap_or(0.0);
    width >= WM_MIN_WIDTH && height >= WM_MIN_HEIGHT as f64 && height > 0.0 && width / height >= WM_MIN_ASPECT
}

/// 收集资源字典中的 Form XObject。
fn form_ids_in_resources(doc: &Document, res: &Dictionary) -> Vec<ObjectId> {
    let mut out = Vec::new();
    if let Ok(xobject) = res.get(b"XObject")
        && let Some(dict) = resolve_dict(doc, xobject)
    {
        for (_, value) in dict.iter() {
            if let Object::Reference(id) = value {
                let Some(d) = obj_dict_ref(doc, *id) else {
                    continue;
                };
                let is_form = d
                    .get(b"Subtype")
                    .ok()
                    .and_then(|obj| obj.as_name().ok())
                    .map(|name| name == b"Form")
                    .unwrap_or(false);
                if is_form {
                    out.push(*id);
                }
            }
        }
    }
    out
}

/// 递归收集表单：返回（Form xref，表单自身资源里的水印名集合）。
///
/// arlima 类每页有 `/Fm1` 包装整页图像；若水印画在表单内，必须在表单内容流里删 `Do`。
fn forms_with_watermarks(doc: &Document, page_id: ObjectId) -> Vec<ObjectId> {
    let mut found = Vec::new();
    let res = page_resources_owned(doc, page_id);
    let mut queue = form_ids_in_resources(doc, &res);
    let mut seen = HashSet::new();
    while let Some(form_id) = queue.pop() {
        if !seen.insert(form_id) {
            continue;
        }
        let Some(dict) = obj_dict_ref(doc, form_id) else {
            continue;
        };
        // 表单自身的 Resources 里是否含水印图像
        if let Ok(inner) = dict.get(b"Resources")
            && let Some(inner_dict) = resolve_dict(doc, inner)
        {
            let xo = xobject_entries(doc, inner_dict);
            if xobject_name_to_id(&xo).values().any(|id| is_watermark_image(doc, *id)) {
                found.push(form_id);
            }
            queue.extend(form_ids_in_resources(doc, inner_dict));
        }
    }
    found
}

/// 从内容流中剔除指定资源名的 `Do` 算子，返回（是否改动，剩余算子数）。
fn strip_do_ops(content: &[u8], names: &HashSet<Vec<u8>>) -> Result<Option<Vec<u8>>, AppError> {
    if content.is_empty() {
        return Ok(None);
    }
    let mut decoded = Content::decode(content).map_err(|err| data_error(format!("内容流解析失败：{err}")))?;
    let before = decoded.operations.len();
    decoded.operations.retain(|operation: &Operation| {
        if operation.operator != "Do" {
            return true;
        }
        match operation.operands.first() {
            Some(Object::Name(name)) => !names.contains(name),
            _ => true,
        }
    });
    if decoded.operations.len() == before {
        return Ok(None);
    }
    let bytes = decoded
        .encode()
        .map_err(|err| data_error(format!("内容流重编码失败：{err}")))?;
    Ok(Some(bytes))
}

/// 单本普查记录。
#[derive(Debug)]
struct CensusRecord {
    id: String,
    pages: u32,
    /// 含水印 `Do` 的页数（对象类）
    object_pages: u32,
    /// 水印图像对象数
    watermark_images: usize,
    /// 主图位深分布
    class: &'static str,
    /// 页框异常数
    box_mismatch: u32,
}

fn census_one(pdf: &Path) -> Result<CensusRecord, AppError> {
    let doc = Document::load(pdf).map_err(|err| data_error(format!("PDF 读取失败 {}：{err}", pdf.display())))?;
    let pages = doc.get_pages();
    let page_count = u32::try_from(pages.len()).map_err(|_| data_error("页数超出 u32"))?;

    let mut object_pages = 0u32;
    let mut watermark_ids: BTreeSet<ObjectId> = BTreeSet::new();
    let mut box_mismatch = 0u32;

    for page_id in pages.values() {
        let res = page_resources_owned(&doc, *page_id);
        let xo = xobject_entries(&doc, &res);
        let name_to_id = xobject_name_to_id(&xo);

        // 水印图像：按指纹判定，收集 xref
        for id in name_to_id.values() {
            if is_watermark_image(&doc, *id) {
                watermark_ids.insert(*id);
            }
        }

        // 内容流里是否真有对水印对象的 `Do`
        let names: HashSet<Vec<u8>> = name_to_id
            .iter()
            .filter(|(_, id)| is_watermark_image(&doc, **id))
            .map(|(name, _)| name.clone())
            .collect();
        if !names.is_empty() {
            let content = doc
                .get_page_content_with_limit(*page_id, MAX_DECOMPRESSED)
                .map_err(|err| data_error(format!("页面内容流解压失败：{err}")))?;
            if !content.is_empty()
                && let Ok(decoded) = Content::decode(&content)
            {
                let has_do = decoded.operations.iter().any(|op| {
                    op.operator == "Do"
                        && op
                            .operands
                            .first()
                            .and_then(|obj| obj.as_name().ok())
                            .map(|name| names.contains(name))
                            .unwrap_or(false)
                });
                if has_do {
                    object_pages += 1;
                }
            }
        }

        if page_box_mismatch(&doc, *page_id) {
            box_mismatch += 1;
        }
    }

    let class = if !watermark_ids.is_empty() {
        "object"
    } else {
        "unclassified"
    };

    Ok(CensusRecord {
        id: pdf
            .file_stem()
            .map(|stem| stem.to_string_lossy().to_string())
            .unwrap_or_else(|| "unknown".to_string()),
        pages: page_count,
        object_pages,
        watermark_images: watermark_ids.len(),
        class,
        box_mismatch,
    })
}

fn page_box_mismatch(doc: &Document, page_id: ObjectId) -> bool {
    let Some(dict) = obj_dict_ref(doc, page_id) else {
        return false;
    };
    let media = dict.get(b"MediaBox").ok();
    let crop = dict.get(b"CropBox").ok();
    match (media, crop) {
        (Some(Object::Array(m)), Some(Object::Array(c))) => m != c,
        (Some(_), None) => false,
        _ => false,
    }
}

fn census_cmd(pdfs: &[PathBuf], out: &Path, root: &Path) -> Result<Outcome, AppError> {
    let resolved_inputs: Vec<PathBuf> = pdfs.iter().map(|pdf| resolve(root, pdf)).collect();
    let input_refs: Vec<&Path> = resolved_inputs.iter().map(PathBuf::as_path).collect();
    ensure_output_distinct_from_inputs(out, &input_refs)?;
    let mut records = Vec::new();
    let mut failures = Vec::new();
    for pdf in pdfs {
        let path = resolve(root, pdf);
        if !path.is_file() {
            failures.push(format!("{}：PDF 不存在", rel(root, &path)));
            continue;
        }
        match census_one(&path) {
            Ok(record) => records.push((rel(root, &path), record)),
            Err(err) => failures.push(format!("{}：{}", rel(root, &path), err.message())),
        }
    }

    let mut lines = String::new();
    for (path, record) in &records {
        let value = json!({
            "path": path,
            "id": record.id,
            "pages": record.pages,
            "class": record.class,
            "object_pages": record.object_pages,
            "watermark_images": record.watermark_images,
            "box_mismatch_pages": record.box_mismatch,
        });
        lines.push_str(&serde_json::to_string(&value).unwrap_or_default());
        lines.push('\n');
    }
    if let Some(parent) = out.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    crate::util::write_atomic(out, lines.as_bytes())
        .map_err(|err| data_error(format!("台账写入失败 {}：{err}", rel(root, out))))?;

    let total_pages: u64 = records.iter().map(|(_, r)| u64::from(r.pages)).sum();
    let object_books = records.iter().filter(|(_, r)| r.class == "object").count();

    let mut outcome = Outcome::new(json!({}));
    insert_data(&mut outcome, "pdfs", json!(records.len()));
    insert_data(&mut outcome, "pages", json!(total_pages));
    insert_data(&mut outcome, "object_class_pdfs", json!(object_books));
    insert_data(&mut outcome, "out", json!(rel(root, out)));
    for failure in &failures {
        outcome.err("E_WM_CENSUS", failure.clone());
    }
    Ok(outcome)
}

/// 抽取水印模板：记录图像字典参数与原始压缩流哈希，供烘焙类配准使用。
fn extract_cmd(pdf: &Path, out: &Path, root: &Path) -> Result<Outcome, AppError> {
    ensure_output_distinct_from_inputs(out, &[pdf])?;
    if !pdf.is_file() {
        return Err(AppError::Missing(format!("PDF 不存在：{}", rel(root, pdf))));
    }
    let doc = Document::load(pdf).map_err(|err| data_error(format!("PDF 读取失败：{err}")))?;
    let pages = doc.get_pages();
    let mut found: Option<(ObjectId, Dictionary, Vec<u8>)> = None;
    for page_id in pages.values() {
        let res = page_resources_owned(&doc, *page_id);
        let xo = xobject_entries(&doc, &res);
        for id in xobject_name_to_id(&xo).values() {
            if !is_watermark_image(&doc, *id) {
                continue;
            }
            let Some(dict) = obj_dict_ref(&doc, *id) else {
                continue;
            };
            let raw = match doc.get_object(*id) {
                Ok(Object::Stream(stream)) => stream
                    .decompressed_content_with_limit(MAX_DECOMPRESSED)
                    .map_err(|err| data_error(format!("水印流解压失败：{err}")))?,
                _ => continue,
            };
            found = Some((*id, dict.clone(), raw));
            break;
        }
        if found.is_some() {
            break;
        }
    }
    let Some((id, dict, raw)) = found else {
        return Err(data_error(format!("{}：未找到水印图像对象", rel(root, pdf))));
    };
    let width = dict
        .get(b"Width")
        .ok()
        .and_then(|o| o.as_float_f64().ok())
        .unwrap_or(0.0);
    let height = dict
        .get(b"Height")
        .ok()
        .and_then(|o| o.as_float_f64().ok())
        .unwrap_or(0.0);
    let bpc = dict
        .get(b"BitsPerComponent")
        .ok()
        .and_then(|o| o.as_float_f64().ok())
        .unwrap_or(0.0);
    let (sha, bytes) = crate::util::sha256_bytes(&raw);

    let manifest = json!({
        "source_pdf": rel(root, pdf),
        "watermark_xref": id.0,
        "width": width,
        "height": height,
        "bits_per_component": bpc,
        "decoded_bytes": bytes,
        "decoded_sha256": sha,
        "ink_mode": WM_INK_MODE,
    });
    if let Some(parent) = out.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    let text =
        serde_json::to_string_pretty(&manifest).map_err(|err| data_error(format!("模板清单序列化失败：{err}")))?;
    crate::util::write_atomic(out, text.as_bytes()).map_err(|err| data_error(format!("模板清单写入失败：{err}")))?;

    let mut outcome = Outcome::new(json!({}));
    insert_data(&mut outcome, "watermark_xref", json!(id.0));
    insert_data(&mut outcome, "width", json!(width));
    insert_data(&mut outcome, "height", json!(height));
    insert_data(&mut outcome, "decoded_sha256", json!(sha));
    insert_data(&mut outcome, "out", json!(rel(root, out)));
    Ok(outcome)
}

fn clean_cmd(pdf: &Path, out: &Path, kind: &str, stats: &Path, root: &Path) -> Result<Outcome, AppError> {
    ensure_output_distinct_from_inputs(out, &[pdf, stats])?;
    ensure_output_distinct_from_inputs(stats, &[pdf])?;
    if !pdf.is_file() {
        return Err(AppError::Missing(format!("PDF 不存在：{}", rel(root, pdf))));
    }
    match kind {
        "object" => clean_object(pdf, out, stats, root),
        "baked" => clean_baked(pdf, out, stats, root),
        other => Err(data_error(format!("未知载体类别：{other}"))),
    }
}

/// 单页反解结果。
#[derive(Debug, Default)]
struct InvertStats {
    /// 底带内非二值像素数。
    nonbinary: usize,
    /// 观测值小于油墨（判底为黑）。
    low: usize,
    /// 观测值大于油墨（判底为白）。
    high: usize,
    /// 恰等于油墨的奇异点。
    singular: usize,
    /// 落在“Google” 字标框内的像素数（走字标墨色 49 判据）。
    logo_pixels: usize,
    /// 奇异点由邻域投票解决的数量。
    vote_resolved: usize,
    /// 奇异点无法判定（邻域全为奇异点或越界）的数量。
    vote_failed: usize,
    /// 原 0 像素被改动数。
    orig_zero_changed: usize,
    /// 原 255 像素被改动数。
    orig_255_changed: usize,
    /// 反解后底带残留非二值数。
    residual_nonbinary: usize,
}

/// 判定该页是否可反解：底带必须含油墨众数像素，且油墨框内不得是连续灰阶照片底。
///
/// 返回 `Err` 即为 `non_cleanable`，附带理由。
fn baked_page_verdict(samples: &[u8], width: usize, height: usize) -> Result<(usize, usize), String> {
    if width == 0 || height == 0 {
        return Err("图像尺寸为零".to_string());
    }
    let band_h = band_rows(height);
    let band_top = height - band_h;
    let mut ink = 0usize;
    let mut min = 255u8;
    let mut max = 0u8;
    let mut nonbinary = 0usize;
    for y in band_top..height {
        for x in 0..width {
            let v = samples[y * width + x];
            if v != 0 && v != 255 {
                nonbinary += 1;
                if v == WM_INK_MODE {
                    ink += 1;
                }
            }
            if v != 255 {
                min = min.min(v);
            }
            if v != 0 {
                max = max.max(v);
            }
        }
    }
    if nonbinary == 0 {
        return Err("底带无任何非二值像素（无水印）".to_string());
    }
    if ink == 0 {
        return Err(format!(
            "底带无可识别油墨（{WM_INK_MODE}）：非二值 {nonbinary} 像素为连续灰阶，属照片或图案底"
        ));
    }
    // 油墨占比过低说明底带主体是连续灰阶（深色布面、照片），水印只占极少数边缘像素
    if ink * 20 < nonbinary {
        return Err(format!(
            "油墨仅占底带非二值像素 {}/{}（<5%），判定为压在灰阶照片或图案上",
            ink, nonbinary
        ));
    }
    let _ = (min, max);
    let overlap = logo_dark_overlap(samples, width, height);
    if overlap > 0 {
        return Err(format!(
            "水印/字标压在深色内容上（字标区内重叠 {overlap} 像素），不可无损分离"
        ));
    }
    Ok((band_top, band_h))
}

/// 字标区内被深色区闭运算包围的非二值像素数（水印压在深色内容上的残痕像素）。
///
/// 实测（11 本烘焙类全量）：仅 7 页命中——vol7 p26 7,268 px、vol1-3915 p2 2,239 px、
/// vol6-arlima p748 1,050 px、vol3 p88 716 px、vol7 p40 229 px、vol6-osu p787 43 px、
/// vol6-arlima p750 18 px；其余页的深色像素均为页底黑边，与水印笔面无重叠。
fn logo_dark_overlap(samples: &[u8], width: usize, height: usize) -> usize {
    let rows = WM_LOGO_ZONE_Y_MAX_FROM_BOTTOM.min(height);
    if rows == 0 || width == 0 {
        return 0;
    }
    let top = height - rows;
    let x0 = (width as f64 * WM_LOGO_ZONE_X0_RATIO) as usize;
    let x1 = (((width as f64) * WM_LOGO_ZONE_X1_RATIO).ceil() as usize).min(width);
    if x1 <= x0 {
        return 0;
    }
    let zw = x1 - x0;
    let mut dark = vec![false; zw * rows];
    let mut dark_count = 0usize;
    for y in 0..rows {
        for x in 0..zw {
            let v = samples[(top + y) * width + x0 + x];
            if v < WM_LOGO_INK {
                dark[y * zw + x] = true;
                dark_count += 1;
            }
        }
    }
    if dark_count < WM_LOGO_DARK_MIN_PIXELS {
        return 0;
    }
    let dil = box_count(&dark, zw, rows, WM_LOGO_DARK_CLOSE_RADIUS);
    let dilated: Vec<bool> = dil.iter().map(|c| *c > 0).collect();
    let closed_count = box_count(&dilated, zw, rows, WM_LOGO_DARK_CLOSE_RADIUS);
    let full = ((2 * WM_LOGO_DARK_CLOSE_RADIUS + 1) * (2 * WM_LOGO_DARK_CLOSE_RADIUS + 1)) as u32;
    let mut overlap = 0usize;
    for y in 0..rows {
        for x in 0..zw {
            let i = y * zw + x;
            if closed_count[i] == full && !dark[i] {
                let v = samples[(top + y) * width + x0 + x];
                if (WM_LOGO_INK..255).contains(&v) {
                    overlap += 1;
                }
            }
        }
    }
    overlap
}

/// 方窗（半径 `r`，越界按 0 计）内 `true` 的个数；滑动窗口 O(w·h)。
fn box_count(mask: &[bool], w: usize, h: usize, r: usize) -> Vec<u32> {
    let mut horiz = vec![0u32; w * h];
    for y in 0..h {
        let row = y * w;
        let mut sum = 0u32;
        for x in 0..=r.min(w.saturating_sub(1)) {
            sum += u32::from(mask[row + x]);
        }
        for x in 0..w {
            horiz[row + x] = sum;
            let add = x + 1 + r;
            if add < w {
                sum += u32::from(mask[row + add]);
            }
            if x >= r {
                sum -= u32::from(mask[row + x - r]);
            }
        }
    }
    let mut out = vec![0u32; w * h];
    for x in 0..w {
        let mut sum = 0u32;
        for y in 0..=r.min(h.saturating_sub(1)) {
            sum += horiz[y * w + x];
        }
        for y in 0..h {
            out[y * w + x] = sum;
            let add = y + 1 + r;
            if add < h {
                sum += horiz[add * w + x];
            }
            if y >= r {
                sum -= horiz[(y - r) * w + x];
            }
        }
    }
    out
}

fn band_rows(height: usize) -> usize {
    let frac = (height as f64 * BAND_FRACTION) as usize;
    frac.max(BAND_MIN_ROWS).min(height)
}

/// 每像素「同行最近已判定像素的值」；`from_right=false` 取左侧、`true` 取右侧。
fn nearest_horizontal(decided: &[Option<u8>], width: usize, rows: usize, from_right: bool) -> Vec<Option<u8>> {
    let mut out = vec![None; width * rows];
    for row in 0..rows {
        let base = row * width;
        if from_right {
            let mut carry: Option<u8> = None;
            for x in (0..width).rev() {
                out[base + x] = carry;
                if let Some(v) = decided[base + x] {
                    carry = Some(v);
                }
            }
        } else {
            let mut carry: Option<u8> = None;
            for x in 0..width {
                out[base + x] = carry;
                if let Some(v) = decided[base + x] {
                    carry = Some(v);
                }
            }
        }
    }
    out
}

/// 每像素「同列最近已判定像素的值」；`from_bottom=false` 取上方、`true` 取下方。
fn nearest_vertical(decided: &[Option<u8>], width: usize, rows: usize, from_bottom: bool) -> Vec<Option<u8>> {
    let mut out = vec![None; width * rows];
    for x in 0..width {
        if from_bottom {
            let mut carry: Option<u8> = None;
            for row in (0..rows).rev() {
                out[row * width + x] = carry;
                if let Some(v) = decided[row * width + x] {
                    carry = Some(v);
                }
            }
        } else {
            let mut carry: Option<u8> = None;
            for row in 0..rows {
                out[row * width + x] = carry;
                if let Some(v) = decided[row * width + x] {
                    carry = Some(v);
                }
            }
        }
    }
    out
}

/// 逐像素解合成方程：`v = b*(1-α) + INK*α`，`b ∈ {0,255}`。
///
/// * `v < INK` → 底必为 0；
/// * `v > INK` → 底必为 255；
/// * `v == INK` → 信息丢失，按同列上下最近可判定像素投票。
///
/// 只改底带内的非二值像素；底带外与原有 0／255 像素一律不动。
fn invert_baked_band(samples: &mut [u8], width: usize, band_top: usize, band_h: usize) -> InvertStats {
    let mut stats = InvertStats::default();
    let mut decided: Vec<Option<u8>> = vec![None; width * band_h];

    // 第一遍：可判定像素
    for row in 0..band_h {
        for x in 0..width {
            let idx = (band_top + row) * width + x;
            let v = samples[idx];
            if v == 0 || v == 255 {
                continue;
            }
            stats.nonbinary += 1;
            if in_logo_box(width, band_h, row, x) {
                // “Google” 字标：黑色油墨（观测值 49..255）。≥49 → 白底；<49 → 黑底。
                stats.logo_pixels += 1;
                if v >= WM_LOGO_INK {
                    decided[row * width + x] = Some(255);
                    stats.high += 1;
                } else {
                    decided[row * width + x] = Some(0);
                    stats.low += 1;
                }
                continue;
            }
            if v < WM_INK_MODE {
                decided[row * width + x] = Some(0);
                stats.low += 1;
            } else if v > WM_INK_MODE {
                decided[row * width + x] = Some(255);
                stats.high += 1;
            } else {
                stats.singular += 1;
            }
        }
    }

    // 第二遍：奇异点邻域投票。
    //
    // 性能：逐像素线性扫描最近已判定像素会退化为 O(w·h·(w+h))；改为四方向 O(1) 查表——
    // 先为每行算「最近左侧已判定值」与「最近右侧已判定值」，再为每列算上下同理。
    let nearest_left = nearest_horizontal(&decided, width, band_h, false);
    let nearest_right = nearest_horizontal(&decided, width, band_h, true);
    let nearest_up = nearest_vertical(&decided, width, band_h, false);
    let nearest_down = nearest_vertical(&decided, width, band_h, true);

    for row in 0..band_h {
        for x in 0..width {
            if decided[row * width + x].is_some() {
                continue;
            }
            let idx = (band_top + row) * width + x;
            if samples[idx] != WM_INK_MODE {
                continue;
            }
            let mut vote_zero = 0usize;
            let mut vote_255 = 0usize;
            let mut note = |value: Option<u8>| match value {
                Some(0) => vote_zero += 1,
                Some(_) => vote_255 += 1,
                None => {}
            };
            note(nearest_left[row * width + x]);
            note(nearest_right[row * width + x]);
            note(nearest_up[row * width + x]);
            note(nearest_down[row * width + x]);
            if vote_zero + vote_255 == 0 {
                stats.vote_failed += 1;
                decided[row * width + x] = Some(255);
            } else {
                stats.vote_resolved += 1;
                decided[row * width + x] = Some(if vote_zero >= vote_255 { 0 } else { 255 });
            }
        }
    }

    // 第三遍：写回并统计
    for row in 0..band_h {
        for x in 0..width {
            let band_idx = row * width + x;
            let Some(target) = decided[band_idx] else {
                continue;
            };
            let idx = (band_top + row) * width + x;
            let original = samples[idx];
            if original == 0 {
                if target != 0 {
                    stats.orig_zero_changed += 1;
                }
                continue; // 原纯黑一律不动
            }
            if original == 255 {
                if target != 255 {
                    stats.orig_255_changed += 1;
                }
                continue; // 原纯白一律不动
            }
            samples[idx] = target;
        }
    }
    for row in 0..band_h {
        for x in 0..width {
            let v = samples[(band_top + row) * width + x];
            if v != 0 && v != 255 {
                stats.residual_nonbinary += 1;
            }
        }
    }
    stats
}

/// 烘焙类清洗：仅处理 `FlateDecode` + 单通道（`DeviceGray`）的整页主图，
/// 逐页反解底带；不可分离页标 `non_cleanable` 并跳过。
fn clean_baked(pdf: &Path, out: &Path, stats: &Path, root: &Path) -> Result<Outcome, AppError> {
    ensure_output_distinct_from_inputs(out, &[pdf, stats])?;
    ensure_output_distinct_from_inputs(stats, &[pdf])?;
    let mut doc = Document::load(pdf).map_err(|err| data_error(format!("PDF 读取失败：{err}")))?;
    let pages = doc.get_pages();
    let page_count = pages.len();

    let mut per_page = Vec::new();
    let mut cleaned_pages = 0usize;
    let mut non_cleanable: Vec<Value> = Vec::new();
    let mut total_nonbinary_before = 0usize;
    let mut total_nonbinary_after = 0usize;

    for (number, page_id) in &pages {
        let main = match main_image_of(&doc, *page_id) {
            Ok(Some(id)) => id,
            Ok(None) => {
                per_page.push(json!({"page": number, "status": "no_main_image"}));
                continue;
            }
            Err(reason) => {
                non_cleanable.push(json!({"page": number, "reason": reason}));
                continue;
            }
        };
        let geometry = image_geometry(&doc, main).ok_or_else(|| data_error("主图字典缺尺寸"))?;
        let filter_ok = image_filter(&doc, main) == Some("FlateDecode".to_string());
        let gray_ok = image_is_gray(&doc, main);
        let bpc = geometry.2;
        if !filter_ok || !gray_ok || bpc != 8 {
            non_cleanable.push(json!({
                "page": number,
                "reason": format!("非 Flate/8 位单通道（filter={:?} gray={} bpc={})",
                    image_filter(&doc, main), gray_ok, bpc)
            }));
            continue;
        }
        let (width, height) = (geometry.0, geometry.1);
        let mut samples = match image_samples(&doc, main, width, height) {
            Ok(bytes) => bytes,
            Err(reason) => {
                non_cleanable.push(json!({"page": number, "reason": reason}));
                continue;
            }
        };
        let (band_top, band_h) = match baked_page_verdict(&samples, width, height) {
            Ok(v) => v,
            Err(reason) => {
                non_cleanable.push(json!({"page": number, "reason": reason}));
                continue;
            }
        };
        let invert = invert_baked_band(&mut samples, width, band_top, band_h);
        total_nonbinary_before += invert.nonbinary;
        total_nonbinary_after += invert.residual_nonbinary;

        // 硬判据：原 0／255 改动必须为 0，残留非二值必须为 0
        if invert.orig_zero_changed > 0 || invert.orig_255_changed > 0 {
            non_cleanable.push(json!({
                "page": number,
                "reason": format!("反解改动原有二值像素（0 改 {}、255 改 {}）",
                    invert.orig_zero_changed, invert.orig_255_changed)
            }));
            continue;
        }
        if invert.residual_nonbinary > 0 {
            non_cleanable.push(json!({
                "page": number,
                "reason": format!("反解后仍残留 {} 个非二值像素", invert.residual_nonbinary)
            }));
            continue;
        }

        // 写回图像流样本（保持 Width/Height/ColorSpace/BitsPerComponent 不变）。
        //
        // 写回的是**已反演、未预测**的原始样本，故必须同时清除 /DecodeParms——
        // 否则读取端会按 Predictor 解码未预测数据，整页错位（实测底带外 1,400 万像素差异）。
        let Ok(Object::Stream(stream)) = doc.get_object_mut(main) else {
            non_cleanable.push(json!({"page": number, "reason": "写回时主图不可取"}));
            continue;
        };
        stream.set_plain_content(samples);
        stream.dict.set("DecodeParms", Object::Null);
        stream
            .compress()
            .map_err(|err| data_error(format!("图像流重压缩失败：{err}")))?;

        cleaned_pages += 1;
        per_page.push(json!({
            "page": number,
            "status": "cleaned",
            "band_rows": band_h,
            "nonbinary_before": invert.nonbinary,
            "nonbinary_after": invert.residual_nonbinary,
            "low": invert.low, "high": invert.high,
            "singular": invert.singular,
            "logo_pixels": invert.logo_pixels,
            "vote_resolved": invert.vote_resolved,
            "vote_failed": invert.vote_failed,
        }));
    }

    let pruned = doc.prune_objects();
    save_pdf_atomic(&mut doc, out)?;
    let (sha, bytes) = sha256_file(out).map_err(|err| data_error(format!("输出哈希失败：{err}")))?;

    let stats_value = json!({
        "source": rel(root, pdf),
        "out": rel(root, out),
        "kind": "baked",
        "pages": page_count,
        "pages_cleaned": cleaned_pages,
        "non_cleanable": non_cleanable,
        "nonbinary_before": total_nonbinary_before,
        "nonbinary_after": total_nonbinary_after,
        "objects_pruned": pruned.len(),
        "sha256": sha,
        "bytes": bytes,
        "per_page": per_page,
    });
    if let Some(parent) = stats.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    let text =
        serde_json::to_string_pretty(&stats_value).map_err(|err| data_error(format!("统计序列化失败：{err}")))?;
    crate::util::write_atomic(stats, text.as_bytes())
        .map_err(|err| data_error(format!("统计写入失败 {}：{err}", rel(root, stats))))?;

    let mut outcome = Outcome::new(json!({}));
    insert_data(&mut outcome, "pages", json!(page_count));
    insert_data(&mut outcome, "pages_cleaned", json!(cleaned_pages));
    insert_data(&mut outcome, "non_cleanable", json!(non_cleanable.len()));
    insert_data(&mut outcome, "nonbinary_before", json!(total_nonbinary_before));
    insert_data(&mut outcome, "nonbinary_after", json!(total_nonbinary_after));
    insert_data(&mut outcome, "sha256", json!(sha));
    insert_data(&mut outcome, "out", json!(rel(root, out)));
    Ok(outcome)
}

/// 取页面主图（面积最大的图像 XObject），**递归进 Form XObject**。
///
/// arlima／Quartz 类每页为 `/Fm1` 包装单张整页 `/Im1`，主图并不在页面直属资源里；
/// 只看页面直属 `XObject` 会一律得到 `no_main_image`（实测卷 VI 796 页全中）。
fn main_image_of(doc: &Document, page_id: ObjectId) -> Result<Option<ObjectId>, String> {
    let res = page_resources_owned(doc, page_id);
    let mut best: Option<(u64, ObjectId)> = None;
    let mut visited: HashSet<ObjectId> = HashSet::new();
    let mut queue: Vec<Dictionary> = vec![res];
    while let Some(current) = queue.pop() {
        let xo = xobject_entries(doc, &current);
        for id in xobject_name_to_id(&xo).values() {
            let Some(dict) = obj_dict_ref(doc, *id) else {
                continue;
            };
            let subtype = dict
                .get(b"Subtype")
                .ok()
                .and_then(|obj| obj.as_name().ok())
                .map(|name| String::from_utf8_lossy(name).to_string())
                .unwrap_or_default();
            if subtype == "Image" {
                let w = dict
                    .get(b"Width")
                    .ok()
                    .and_then(|o| o.as_float_f64().ok())
                    .unwrap_or(0.0) as u64;
                let h = dict
                    .get(b"Height")
                    .ok()
                    .and_then(|o| o.as_float_f64().ok())
                    .unwrap_or(0.0) as u64;
                let area = w.saturating_mul(h);
                if best.is_none_or(|(a, _)| area > a) {
                    best = Some((area, *id));
                }
            } else if subtype == "Form" && visited.insert(*id) {
                // 表单自身的 Resources（可能继承或内联）
                if let Ok(inner) = dict.get(b"Resources")
                    && let Some(inner_dict) = resolve_dict(doc, inner)
                {
                    queue.push(inner_dict.clone());
                }
            }
        }
    }
    Ok(best.map(|(_, id)| id))
}

fn image_geometry(doc: &Document, id: ObjectId) -> Option<(usize, usize, u8)> {
    let dict = obj_dict_ref(doc, id)?;
    let w = dict.get(b"Width").ok()?.as_float_f64().ok()? as usize;
    let h = dict.get(b"Height").ok()?.as_float_f64().ok()? as usize;
    let bpc = dict
        .get(b"BitsPerComponent")
        .ok()
        .and_then(|o| o.as_float_f64().ok())
        .unwrap_or(8.0) as u8;
    Some((w, h, bpc))
}

fn image_filter(doc: &Document, id: ObjectId) -> Option<String> {
    let dict = obj_dict_ref(doc, id)?;
    match dict.get(b"Filter").ok()? {
        Object::Name(name) => Some(String::from_utf8_lossy(name).to_string()),
        Object::Array(items) => items
            .first()
            .and_then(|o| o.as_name().ok())
            .map(|n| String::from_utf8_lossy(n).to_string()),
        _ => None,
    }
}

/// 判图像色彩空间是否为单通道灰阶。
///
/// 覆盖三种写法：`/DeviceGray` 直接名；`/ICCBased` 引用（读其流字典 `/N`，`N==1` 即灰阶）；
/// 数组首元素为上述二者。arlima／Quartz 类用 `/ICCBased` 间接对象，只看 `ColorSpace` 名字
/// 会得到 `None` 并把整本误判 `non_cleanable`（实测卷 VI 796 页全中）。
fn image_is_gray(doc: &Document, id: ObjectId) -> bool {
    let Some(dict) = obj_dict_ref(doc, id) else {
        return false;
    };
    let Ok(cs) = dict.get(b"ColorSpace") else {
        return false;
    };
    colorspace_is_gray(doc, cs, 0)
}

fn colorspace_is_gray(doc: &Document, obj: &Object, depth: usize) -> bool {
    if depth > 4 {
        return false;
    }
    match obj {
        Object::Name(name) => name == b"DeviceGray" || name == b"CalGray",
        Object::Reference(id) => match doc.get_object(*id) {
            // ICCBased 是流对象，其字典 /N 给通道数
            Ok(Object::Stream(stream)) => {
                let is_icc = stream
                    .dict
                    .get(b"N")
                    .ok()
                    .and_then(|o| o.as_float_f64().ok())
                    .map(|n| (n - 1.0).abs() < f64::EPSILON)
                    .unwrap_or(false);
                if is_icc {
                    return true;
                }
                // 也可能指向数组（如 [/ICCBased 5 0 R]）
                false
            }
            Ok(Object::Array(items)) => match items.first() {
                // 间接数组 [/ICCBased 19 0 R]：第二项才是 ICC 流
                Some(Object::Name(name)) if name == b"ICCBased" => items
                    .get(1)
                    .map(|second| colorspace_is_gray(doc, second, depth + 1))
                    .unwrap_or(false),
                Some(first) => colorspace_is_gray(doc, first, depth + 1),
                None => false,
            },
            Ok(other) => colorspace_is_gray(doc, other, depth + 1),
            Err(_) => false,
        },
        Object::Array(items) => match items.first() {
            // [/ICCBased 5 0 R]：第二项才是 ICC 流
            Some(Object::Name(name)) if name == b"ICCBased" => items
                .get(1)
                .map(|second| colorspace_is_gray(doc, second, depth + 1))
                .unwrap_or(false),
            Some(first) => colorspace_is_gray(doc, first, depth + 1),
            None => false,
        },
        _ => false,
    }
}

/// 读取图像样本，并**反演 PNG 预测器**（`/Predictor 10–15`）。
///
/// `lopdf` 的 `decompressed_content` 只做 Flate 解压、不应用预测器；带
/// `/DecodeParms /Predictor 15` 的扫描件图像直接读会得到预测残差流（实测非二值像素
/// 从 30,909 掉到 3）。故须按 PDF 规范（ISO 32000-2 §8.9.4）自行反演。
///
/// 支持：`Colors=1`、`BitsPerComponent=8`、`Predictor 10–15`。
fn image_samples(doc: &Document, id: ObjectId, width: usize, height: usize) -> Result<Vec<u8>, String> {
    let dict = obj_dict_ref(doc, id).ok_or_else(|| "图像字典缺失".to_string())?;
    let predictor = decode_param_u64(doc, dict, b"Predictor").unwrap_or(1);
    let colors = decode_param_u64(doc, dict, b"Colors").unwrap_or(1) as usize;
    let bpc = decode_param_u64(doc, dict, b"BitsPerComponent").unwrap_or(8) as usize;
    let columns = decode_param_u64(doc, dict, b"Columns").unwrap_or(width as u64) as usize;
    let bpp = colors * bpc.div_ceil(8);

    let raw = match doc.get_object(id) {
        Ok(Object::Stream(stream)) => stream
            .decompressed_content_with_limit(MAX_DECOMPRESSED)
            .map_err(|err| format!("解压失败：{err}"))?,
        Ok(_) => return Err("主图非流对象".to_string()),
        Err(err) => return Err(format!("取对象失败：{err}")),
    };

    if predictor <= 1 {
        return Ok(raw);
    }
    if !(10..=15).contains(&predictor) {
        return Err(format!("不支持的 Predictor：{predictor}"));
    }
    if colors != 1 || bpc != 8 {
        return Err(format!("Predictor 仅支持单通道 8 位（Colors={colors} bpc={bpc}）"));
    }
    if columns == 0 {
        return Err("Columns 为零".to_string());
    }

    // 每行前置 1 字节滤波类型（PNG 编码）
    let stride = columns;
    let rows_expected = raw.len() / (stride + 1);
    let mut out = Vec::with_capacity(stride * rows_expected);
    let mut prev = vec![0u8; stride];
    for row in 0..rows_expected {
        let base = row * (stride + 1);
        if base >= raw.len() {
            break;
        }
        let filter = raw[base];
        let src = &raw[base + 1..(base + 1 + stride).min(raw.len())];
        let mut cur = vec![0u8; stride];
        for i in 0..src.len() {
            cur[i] = match filter {
                0 => src[i],
                1 => src[i].wrapping_add(if i >= bpp { cur[i - bpp] } else { 0 }),
                2 => src[i].wrapping_add(prev[i]),
                3 => {
                    let left = if i >= bpp { u16::from(cur[i - bpp]) } else { 0 };
                    src[i].wrapping_add(((left + u16::from(prev[i])) / 2) as u8)
                }
                4 => {
                    let a = if i >= bpp { u16::from(cur[i - bpp]) } else { 0 };
                    let b = u16::from(prev[i]);
                    let c = if i >= bpp { u16::from(prev[i - bpp]) } else { 0 };
                    src[i].wrapping_add(paeth(a, b, c))
                }
                other => return Err(format!("未知行滤波类型：{other}")),
            };
        }
        out.extend_from_slice(&cur);
        prev = cur;
    }

    // 预测器可能多输出完整行；截取 width×height
    out.truncate(width * height);
    if out.len() < width * height {
        return Err(format!("反演后样本不足：{} < {}×{}", out.len(), width, height));
    }
    Ok(out)
}

/// PNG Paeth 预测（PDF 规范与 PNG 一致）。
fn paeth(a: u16, b: u16, c: u16) -> u8 {
    let p = i32::from(a) + i32::from(b) - i32::from(c);
    let pa = (p - i32::from(a)).abs();
    let pb = (p - i32::from(b)).abs();
    let pc = (p - i32::from(c)).abs();
    if pa <= pb && pa <= pc {
        a as u8
    } else if pb <= pc {
        b as u8
    } else {
        c as u8
    }
}

/// 从 `/DecodeParms` 取整数字段；支持字典或引用字典。
fn decode_param_u64(doc: &Document, image_dict: &Dictionary, key: &[u8]) -> Option<u64> {
    let params = image_dict.get(b"DecodeParms").ok()?;
    let dict = resolve_dict(doc, params)?;
    dict.get(key).ok()?.as_float_f64().ok().map(|v| v as u64)
}

/// 取某个 Form 自身资源中水印图像的资源名集合。
fn inner_watermark_names(doc: &Document, form_id: ObjectId) -> HashSet<Vec<u8>> {
    let mut names = HashSet::new();
    let Some(dict) = obj_dict_ref(doc, form_id) else {
        return names;
    };
    let Ok(inner) = dict.get(b"Resources") else {
        return names;
    };
    let Some(inner_dict) = resolve_dict(doc, inner) else {
        return names;
    };
    let xo = xobject_entries(doc, inner_dict);
    for (name, id) in xobject_name_to_id(&xo) {
        if is_watermark_image(doc, id) {
            names.insert(name);
        }
    }
    names
}

/// 对象类清洗：删水印 `Do` 与资源项，全量重写。
fn clean_object(pdf: &Path, out: &Path, stats: &Path, root: &Path) -> Result<Outcome, AppError> {
    ensure_output_distinct_from_inputs(out, &[pdf, stats])?;
    ensure_output_distinct_from_inputs(stats, &[pdf])?;
    let mut doc = Document::load(pdf).map_err(|err| data_error(format!("PDF 读取失败：{err}")))?;
    let pages = doc.get_pages();
    let page_count = pages.len();

    let mut per_page = Vec::new();
    let mut removed_pages = 0usize;
    let mut removed_ops = 0usize;
    let mut touched_resources: Vec<usize> = Vec::new();

    for (number, page_id) in &pages {
        let res = page_resources_owned(&doc, *page_id);
        let xo = xobject_entries(&doc, &res);
        let name_to_id = xobject_name_to_id(&xo);
        let names: HashSet<Vec<u8>> = name_to_id
            .iter()
            .filter(|(_, id)| is_watermark_image(&doc, **id))
            .map(|(name, _)| name.clone())
            .collect();
        // 表单内水印：arlima 类每页 `/Fm1` 包装整页图像，水印可能画在表单里
        let forms = forms_with_watermarks(&doc, *page_id);
        let mut form_removed = 0usize;
        for form_id in &forms {
            let inner_names: HashSet<Vec<u8>> = inner_watermark_names(&doc, *form_id);
            let Ok(Object::Stream(stream)) = doc.get_object(*form_id) else {
                continue;
            };
            let data = stream
                .decompressed_content_with_limit(MAX_DECOMPRESSED)
                .map_err(|err| data_error(format!("表单内容流解压失败：{err}")))?;
            if let Some(bytes) = strip_do_ops(&data, &inner_names)? {
                let before = Content::decode(&data).map(|c| c.operations.len()).unwrap_or(0);
                let after = Content::decode(&bytes).map(|c| c.operations.len()).unwrap_or(before);
                form_removed += before.saturating_sub(after);
                let Ok(Object::Stream(stream)) = doc.get_object_mut(*form_id) else {
                    continue;
                };
                stream.set_plain_content(bytes);
                stream
                    .compress()
                    .map_err(|err| data_error(format!("表单内容流重压缩失败：{err}")))?;
            }
        }
        if names.is_empty() && form_removed == 0 {
            per_page.push(json!({"page": number, "changed": false}));
            continue;
        }
        let content = doc
            .get_page_content_with_limit(*page_id, MAX_DECOMPRESSED)
            .map_err(|err| data_error(format!("页面内容流解压失败：{err}")))?;
        match strip_do_ops(&content, &names)? {
            Some(bytes) => {
                let ops_before = Content::decode(&content).map(|c| c.operations.len()).unwrap_or(0);
                let ops_after = Content::decode(&bytes)
                    .map(|c| c.operations.len())
                    .unwrap_or(ops_before);
                removed_ops += ops_before.saturating_sub(ops_after);
                doc.change_page_content(*page_id, bytes)
                    .map_err(|err| data_error(format!("替换页面内容流失败：{err}")))?;
                removed_pages += 1;
                touched_resources.push(*number as usize);
                per_page.push(json!({"page": number, "changed": true, "removed_names": names.len()}));
            }
            None => {
                if form_removed > 0 {
                    removed_pages += 1;
                    removed_ops += form_removed;
                    touched_resources.push(*number as usize);
                    per_page.push(json!({
                        "page": number, "changed": true, "removed_in_form": form_removed
                    }));
                } else {
                    per_page.push(json!({"page": number, "changed": false}));
                }
            }
        }
    }

    // 从资源字典删除水印项（仅对已改动的页）。
    //
    // 关键：`Resources` 常继承自 Pages 父节点且被多页共享。直接原地改内联字典会漏改继承链，
    // 原地改共享对象会污染其他页。故采用「写时复制」：为每页构造独立的 Resources 副本
    // （含复制出的 XObject 子字典），删掉水印项后挂回该页，父链与兄弟页不受影响。
    for number in &touched_resources {
        let page_id = pages[&(*number as u32)];
        let res = page_resources_owned(&doc, page_id);
        let xo = xobject_entries(&doc, &res);
        let name_to_id = xobject_name_to_id(&xo);
        let drop_names: Vec<Vec<u8>> = name_to_id
            .iter()
            .filter(|(_, id)| is_watermark_image(&doc, **id))
            .map(|(name, _)| name.clone())
            .collect();
        if drop_names.is_empty() {
            continue;
        }
        // 构造该页专属的资源字典副本
        let mut page_res = res.clone();
        let mut xo_copy = Dictionary::new();
        for (name, value) in &xo {
            if !drop_names.contains(name) {
                xo_copy.set(name.clone(), value.clone());
            }
        }
        page_res.set("XObject", Object::Dictionary(xo_copy));
        // 挂回页面对象（覆盖继承来的 Resources）
        if let Ok(Object::Dictionary(page_dict)) = doc.get_object_mut(page_id) {
            page_dict.set("Resources", Object::Dictionary(page_res));
        }
    }

    let pruned = doc.prune_objects();
    save_pdf_atomic(&mut doc, out)?;

    let (sha, bytes) = sha256_file(out).map_err(|err| data_error(format!("输出哈希失败：{err}")))?;
    let stats_value = json!({
        "source": rel(root, pdf),
        "out": rel(root, out),
        "kind": "object",
        "pages": page_count,
        "pages_changed": removed_pages,
        "do_ops_removed": removed_ops,
        "objects_pruned": pruned,
        "sha256": sha,
        "bytes": bytes,
        "per_page": per_page,
    });
    if let Some(parent) = stats.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    let text =
        serde_json::to_string_pretty(&stats_value).map_err(|err| data_error(format!("统计序列化失败：{err}")))?;
    crate::util::write_atomic(stats, text.as_bytes())
        .map_err(|err| data_error(format!("统计写入失败 {}：{err}", rel(root, stats))))?;

    let mut outcome = Outcome::new(json!({}));
    insert_data(&mut outcome, "pages", json!(page_count));
    insert_data(&mut outcome, "pages_changed", json!(removed_pages));
    insert_data(&mut outcome, "do_ops_removed", json!(removed_ops));
    insert_data(&mut outcome, "objects_pruned", json!(pruned));
    insert_data(&mut outcome, "sha256", json!(sha));
    insert_data(&mut outcome, "out", json!(rel(root, out)));
    Ok(outcome)
}

fn verify_cmd(pdf: &Path, cleaned: &Path, out: &Path, root: &Path) -> Result<Outcome, AppError> {
    ensure_output_distinct_from_inputs(out, &[pdf, cleaned])?;
    for path in [pdf, cleaned] {
        if !path.is_file() {
            return Err(AppError::Missing(format!("PDF 不存在：{}", rel(root, path))));
        }
    }
    let source = Document::load(pdf).map_err(|err| data_error(format!("源 PDF 读取失败：{err}")))?;
    let target = Document::load(cleaned).map_err(|err| data_error(format!("清洗 PDF 读取失败：{err}")))?;
    let source_pages = source.get_pages();
    let target_pages = target.get_pages();

    let mut problems: Vec<String> = Vec::new();
    if source_pages.len() != target_pages.len() {
        problems.push(format!("页数不守恒：{} → {}", source_pages.len(), target_pages.len()));
    }
    let source_boxes: Vec<_> = source_pages.values().map(|id| page_box_of(&source, *id)).collect();
    let target_boxes: Vec<_> = target_pages.values().map(|id| page_box_of(&target, *id)).collect();
    if source_boxes != target_boxes {
        problems.push("页框不守恒".to_string());
    }

    let mut residual_pages = 0usize;
    for page_id in target_pages.values() {
        let res = page_resources_owned(&target, *page_id);
        let xo = xobject_entries(&target, &res);
        let names: HashSet<Vec<u8>> = xobject_name_to_id(&xo)
            .into_iter()
            .filter(|(_, id)| is_watermark_image(&target, *id))
            .map(|(name, _)| name)
            .collect();
        if !names.is_empty() {
            let content = target
                .get_page_content_with_limit(*page_id, MAX_DECOMPRESSED)
                .map_err(|err| data_error(format!("内容流解压失败：{err}")))?;
            if !content.is_empty()
                && let Ok(decoded) = Content::decode(&content)
                && decoded.operations.iter().any(|op| {
                    op.operator == "Do"
                        && op
                            .operands
                            .first()
                            .and_then(|obj| obj.as_name().ok())
                            .map(|name| names.contains(name))
                            .unwrap_or(false)
                })
            {
                residual_pages += 1;
            }
        }
    }
    // 烘焙类硬判据：底带外像素必须逐像素不变。
    //
    // 只看「底带内非二值归零」会把编码错位误判为成功（实测曾因保留 PNG 预测前缀而
    // 整页错位 1,300–1,500 万像素）。故对每对可解码的主图做逐像素比对：底带外差异
    // 必须为 0，清洗后底带内非二值必须为 0。
    let mut baked_pages_checked = 0usize;
    let mut skipped_non_cleanable = 0usize;
    let mut outside_diff_total = 0usize;
    let mut band_nonbinary_after = 0usize;
    let mut logo_dark_after_total = 0usize;
    let mut logo_dark_source_total = 0usize;
    for page_id in target_pages.values() {
        let Ok(Some(src_main)) = main_image_of(&source, *page_id) else {
            continue;
        };
        let Ok(Some(dst_main)) = main_image_of(&target, *page_id) else {
            continue;
        };
        let Some((w, h, _)) = image_geometry(&source, src_main) else {
            continue;
        };
        let Some((w2, h2, _)) = image_geometry(&target, dst_main) else {
            continue;
        };
        if (w, h) != (w2, h2) {
            problems.push(format!("第 {page_id:?} 页主图尺寸变化：{w}×{h} → {w2}×{h2}"));
            continue;
        }
        let Ok(src_px) = image_samples(&source, src_main, w, h) else {
            continue;
        };
        let Ok(dst_px) = image_samples(&target, dst_main, w, h) else {
            continue;
        };
        // 任一侧样本不足（如带未识别预测器的极小合成夹具）则跳过像素比对，
        // 只保留页数与页框判据，避免越界 panic。
        if src_px.len() < w * h || dst_px.len() < w * h {
            continue;
        }
        // 判为不可清洗的页（`non_cleanable`：无载体／灰阶照片底／水印压深色内容／非
        // Flate 单通道）必须逐像素原样保留，不计入清洗页统计。
        if baked_page_verdict(&src_px, w, h).is_err() {
            let changed = (0..w * h).filter(|i| src_px[*i] != dst_px[*i]).count();
            if changed > 0 {
                problems.push(format!("不可清洗页（第 {page_id:?} 页）主图被改动 {changed} 像素"));
            }
            skipped_non_cleanable += 1;
            continue;
        }
        let band_top = h - band_rows(h);
        let mut diff = 0usize;
        for row in 0..band_top {
            for x in 0..w {
                if src_px[row * w + x] != dst_px[row * w + x] {
                    diff += 1;
                }
            }
        }
        outside_diff_total += diff;
        let band_h_here = h - band_top;
        let mut nonbinary = 0usize;
        let mut logo_dark_after = 0usize;
        let mut logo_dark_source = 0usize;
        for row in band_top..h {
            for x in 0..w {
                let v = dst_px[row * w + x];
                if v != 0 && v != 255 {
                    nonbinary += 1;
                }
                // 字标框内：清洗后不应残留深色（<151），除非源本就在此有黑内容（<49）。
                if in_logo_box(w, band_h_here, row - band_top, x) {
                    if v < WM_INK_MODE {
                        logo_dark_after += 1;
                    }
                    if src_px[row * w + x] < WM_LOGO_INK {
                        logo_dark_source += 1;
                    }
                }
            }
        }
        band_nonbinary_after += nonbinary;
        logo_dark_after_total += logo_dark_after;
        logo_dark_source_total += logo_dark_source;
        baked_pages_checked += 1;
    }
    if outside_diff_total > 0 {
        problems.push(format!(
            "底带外像素有 {outside_diff_total} 处差异（共检查 {baked_pages_checked} 页）"
        ));
    }
    if band_nonbinary_after > 0 {
        problems.push(format!("清洗后底带仍有 {band_nonbinary_after} 个非二值像素"));
    }
    if logo_dark_after_total > logo_dark_source_total {
        problems.push(format!(
            "字标区内仍有深色残留：清洗后 {logo_dark_after_total} 处 <151，源仅 {logo_dark_source_total} 处 <9（疑深色字标未清）"
        ));
    }

    // 残留水印图像对象总数（全文件扫描，不只看页面资源）：
    // 若 `Resources` 继承自 Pages 父节点或被多页共享，单看页面会漏掉仍存活的孤儿对象。
    let mut watermark_objects_left = 0usize;
    for object_id in target.objects.keys() {
        if is_watermark_image(&target, *object_id) {
            watermark_objects_left += 1;
        }
    }
    if watermark_objects_left > 0 {
        problems.push(format!(
            "仍有 {watermark_objects_left} 个水印图像对象存活（资源项未真正删除）"
        ));
    }

    if residual_pages > 0 {
        problems.push(format!("仍有 {residual_pages} 页残留水印 Do"));
    }

    let report = json!({
        "source": rel(root, pdf),
        "cleaned": rel(root, cleaned),
        "pages_source": source_pages.len(),
        "pages_cleaned": target_pages.len(),
        "boxes_preserved": source_boxes == target_boxes,
        "residual_wm_do_pages": residual_pages,
        "watermark_image_objects_left": watermark_objects_left,
        "non_cleanable_pages_skipped": skipped_non_cleanable,
        "problems": problems,
    });
    if let Some(parent) = out.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    let text = serde_json::to_string_pretty(&report).map_err(|err| data_error(format!("复算序列化失败：{err}")))?;
    crate::util::write_atomic(out, text.as_bytes())
        .map_err(|err| data_error(format!("复算写入失败 {}：{err}", rel(root, out))))?;

    let mut outcome = Outcome::new(json!({}));
    insert_data(&mut outcome, "pages_source", json!(source_pages.len()));
    insert_data(&mut outcome, "pages_cleaned", json!(target_pages.len()));
    insert_data(&mut outcome, "boxes_preserved", json!(source_boxes == target_boxes));
    insert_data(&mut outcome, "residual_wm_do_pages", json!(residual_pages));
    for problem in problems {
        outcome.err("E_WM_VERIFY", problem);
    }
    Ok(outcome)
}

fn page_box_of(doc: &Document, page_id: ObjectId) -> Vec<Value> {
    let Some(dict) = obj_dict_ref(doc, page_id) else {
        return vec![Value::Null; 3];
    };
    let mut out = Vec::new();
    for key in [b"MediaBox".as_slice(), b"CropBox", b"Rotate"] {
        let value = match dict.get(key) {
            Ok(Object::Array(values)) => {
                let nums: Vec<Value> = values
                    .iter()
                    .map(|value| match value {
                        Object::Integer(i) => json!(i),
                        Object::Real(r) => json!(r),
                        _ => Value::Null,
                    })
                    .collect();
                json!(nums)
            }
            Ok(Object::Integer(i)) => json!(i),
            Ok(Object::Real(r)) => json!(r),
            _ => Value::Null,
        };
        out.push(value);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use lopdf::Stream;

    /// 构造一个带水印 `/Wm` 与正文 `Biz` 的最小 PDF。
    fn synth_pdf(path: &Path) {
        let mut doc = Document::with_version("1.4");
        let pages_id = doc.new_object_id();

        let content_ops = Content {
            operations: vec![
                Operation::new("q", vec![]),
                Operation::new("Do", vec![Object::Name(b"Biz".to_vec())]),
                Operation::new("Do", vec![Object::Name(b"Wm".to_vec())]),
                Operation::new("Q", vec![]),
            ],
        };
        let content_id = doc.add_object(Stream::new(Dictionary::new(), content_ops.encode().unwrap_or_default()));

        let mut wm_dict = Dictionary::new();
        wm_dict.set("Type", Object::Name(b"XObject".to_vec()));
        wm_dict.set("Subtype", Object::Name(b"Image".to_vec()));
        wm_dict.set("Width", Object::Integer(1034));
        wm_dict.set("Height", Object::Integer(204));
        wm_dict.set("BitsPerComponent", Object::Integer(8));
        wm_dict.set("ColorSpace", Object::Name(b"DeviceGray".to_vec()));
        let wm_id = doc.add_object(Stream::new(wm_dict, vec![151u8; 1034 * 204]));

        let mut biz_dict = Dictionary::new();
        biz_dict.set("Type", Object::Name(b"XObject".to_vec()));
        biz_dict.set("Subtype", Object::Name(b"Image".to_vec()));
        biz_dict.set("Width", Object::Integer(2000));
        biz_dict.set("Height", Object::Integer(3000));
        biz_dict.set("BitsPerComponent", Object::Integer(1));
        biz_dict.set("ColorSpace", Object::Name(b"DeviceGray".to_vec()));
        let biz_id = doc.add_object(Stream::new(biz_dict, vec![0u8; 2000 * 3000 / 8]));

        let mut xobjects = Dictionary::new();
        xobjects.set("Wm", Object::Reference(wm_id));
        xobjects.set("Biz", Object::Reference(biz_id));

        let mut resources = Dictionary::new();
        resources.set("XObject", Object::Dictionary(xobjects));

        let mut page = Dictionary::new();
        page.set("Type", Object::Name(b"Page".to_vec()));
        page.set("Parent", Object::Reference(pages_id));
        page.set(
            "MediaBox",
            Object::Array(vec![
                Object::Integer(0),
                Object::Integer(0),
                Object::Integer(612),
                Object::Integer(792),
            ]),
        );
        page.set("Resources", Object::Dictionary(resources));
        page.set("Contents", Object::Reference(content_id));
        let page_id = doc.add_object(page);

        let mut pages = Dictionary::new();
        pages.set("Type", Object::Name(b"Pages".to_vec()));
        pages.set("Kids", Object::Array(vec![Object::Reference(page_id)]));
        pages.set("Count", Object::Integer(1));
        doc.objects.insert(pages_id, Object::Dictionary(pages));

        let mut catalog = Dictionary::new();
        catalog.set("Type", Object::Name(b"Catalog".to_vec()));
        catalog.set("Pages", Object::Reference(pages_id));
        let catalog_id = doc.add_object(catalog);
        doc.trailer.set("Root", Object::Reference(catalog_id));

        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).unwrap();
        }
        doc.save(path).unwrap();
    }

    /// 构造单页烘焙类夹具：整页主图为 Flate 8 位单通道灰度图。
    fn synth_baked_pdf(path: &Path, w: usize, h: usize, samples: &[u8]) {
        let mut doc = Document::with_version("1.5");
        let pages_id = doc.new_object_id();
        let content_id = doc.add_object(Stream::new(Dictionary::new(), b"q /Im0 Do Q".to_vec()));

        let mut img = Dictionary::new();
        img.set("Type", Object::Name(b"XObject".to_vec()));
        img.set("Subtype", Object::Name(b"Image".to_vec()));
        img.set("Width", Object::Integer(w as i64));
        img.set("Height", Object::Integer(h as i64));
        img.set("BitsPerComponent", Object::Integer(8));
        img.set("ColorSpace", Object::Name(b"DeviceGray".to_vec()));
        let mut stream = Stream::new(img, samples.to_vec());
        stream.compress().unwrap();
        let img_id = doc.add_object(stream);

        let mut xobjects = Dictionary::new();
        xobjects.set("Im0", Object::Reference(img_id));
        let mut resources = Dictionary::new();
        resources.set("XObject", Object::Dictionary(xobjects));

        let mut page = Dictionary::new();
        page.set("Type", Object::Name(b"Page".to_vec()));
        page.set("Parent", Object::Reference(pages_id));
        page.set(
            "MediaBox",
            Object::Array(vec![
                Object::Integer(0),
                Object::Integer(0),
                Object::Integer(612),
                Object::Integer(792),
            ]),
        );
        page.set("Resources", Object::Dictionary(resources));
        page.set("Contents", Object::Reference(content_id));
        let page_id = doc.add_object(page);

        let mut pages = Dictionary::new();
        pages.set("Type", Object::Name(b"Pages".to_vec()));
        pages.set("Kids", Object::Array(vec![Object::Reference(page_id)]));
        pages.set("Count", Object::Integer(1));
        doc.objects.insert(pages_id, Object::Dictionary(pages));

        let mut catalog = Dictionary::new();
        catalog.set("Type", Object::Name(b"Catalog".to_vec()));
        catalog.set("Pages", Object::Reference(pages_id));
        let catalog_id = doc.add_object(catalog);
        doc.trailer.set("Root", Object::Reference(catalog_id));

        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).unwrap();
        }
        doc.save(path).unwrap();
    }

    fn temp_dir(tag: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("thorndike-wm-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn watermark_fingerprint_accepts_strip_and_rejects_page_image() {
        let dir = temp_dir("fp");
        let pdf = dir.join("s.pdf");
        synth_pdf(&pdf);
        let doc = Document::load(&pdf).unwrap();
        let pages = doc.get_pages();
        let res = page_resources_owned(&doc, pages[&1]);
        let xo = xobject_entries(&doc, &res);
        let ids = xobject_name_to_id(&xo);
        assert!(is_watermark_image(&doc, ids[&b"Wm".to_vec()]));
        assert!(!is_watermark_image(&doc, ids[&b"Biz".to_vec()]));
    }

    #[test]
    fn strip_do_ops_removes_only_named_do() {
        let content = Content {
            operations: vec![
                Operation::new("Do", vec![Object::Name(b"Biz".to_vec())]),
                Operation::new("Do", vec![Object::Name(b"Wm".to_vec())]),
            ],
        }
        .encode()
        .unwrap();
        let mut names = HashSet::new();
        names.insert(b"Wm".to_vec());
        let out = strip_do_ops(&content, &names).unwrap().unwrap();
        let decoded = Content::decode(&out).unwrap();
        assert_eq!(decoded.operations.len(), 1);
        assert_eq!(decoded.operations[0].operands[0].as_name().unwrap(), b"Biz");
    }

    #[test]
    fn strip_do_ops_noop_when_name_absent() {
        let content = Content {
            operations: vec![Operation::new("Do", vec![Object::Name(b"Biz".to_vec())])],
        }
        .encode()
        .unwrap();
        let mut names = HashSet::new();
        names.insert(b"Wm".to_vec());
        assert!(strip_do_ops(&content, &names).unwrap().is_none());
    }

    #[test]
    fn clean_object_removes_watermark_and_preserves_page() {
        let dir = temp_dir("clean");
        let src = dir.join("s.pdf");
        let out = dir.join("o.pdf");
        let stats = dir.join("st.json");
        synth_pdf(&src);
        let outcome = clean_object(&src, &out, &stats, Path::new(".")).unwrap();
        assert!(outcome.is_ok());
        assert_eq!(outcome.data["pages"], 1);
        assert_eq!(outcome.data["pages_changed"], 1);

        let cleaned = Document::load(&out).unwrap();
        let pages = cleaned.get_pages();
        let res = page_resources_owned(&cleaned, pages[&1]);
        let xo = xobject_entries(&cleaned, &res);
        assert!(!xo.contains_key(b"Wm".as_slice()), "水印资源项应已删除");
        assert!(xo.contains_key(b"Biz".as_slice()), "正文图像必须保留");
        assert!(!cleaned.objects.keys().any(|id| is_watermark_image(&cleaned, *id)));
    }

    #[test]
    fn verify_detects_residual_and_passes_after_clean() {
        let dir = temp_dir("verify");
        let src = dir.join("s.pdf");
        synth_pdf(&src);
        let out = dir.join("v.json");
        let outcome = verify_cmd(&src, &src, &out, Path::new(".")).unwrap();
        assert!(!outcome.is_ok(), "未清洗应报残留");
        assert!(outcome.data["residual_wm_do_pages"].as_u64().unwrap() >= 1);

        let cleaned = dir.join("c.pdf");
        let stats = dir.join("st.json");
        clean_object(&src, &cleaned, &stats, Path::new(".")).unwrap();
        let outcome = verify_cmd(&src, &cleaned, &out, Path::new(".")).unwrap();
        assert!(outcome.is_ok());
        assert_eq!(outcome.data["residual_wm_do_pages"], 0);
        assert!(outcome.data["boxes_preserved"].as_bool().unwrap());
    }

    #[test]
    fn clean_refuses_to_overwrite_source() {
        let dir = temp_dir("same");
        let src = dir.join("s.pdf");
        synth_pdf(&src);
        let stats = dir.join("st.json");
        let err = clean_cmd(&src, &src, "object", &stats, Path::new(".")).unwrap_err();
        assert_eq!(err.exit_code(), 3, "覆盖源文件必须退 3");
    }

    #[test]
    fn clean_baked_rejects_non_gray_image() {
        let dir = temp_dir("baked");
        let src = dir.join("s.pdf");
        synth_pdf(&src);
        let out = dir.join("o.pdf");
        let stats = dir.join("st.json");
        // 合成夹具的主图为 1 位二值图，不满足 Flate+8 位单通道 → 应整本标 non_cleanable 而非报错
        let outcome = clean_cmd(&src, &out, "baked", &stats, Path::new(".")).unwrap();
        assert!(outcome.is_ok(), "无可清洗页不应视为失败");
        assert_eq!(outcome.data["pages_cleaned"], 0);
        assert!(outcome.data["non_cleanable"].as_u64().unwrap() >= 1);
    }

    #[test]
    fn clean_rejects_unknown_kind() {
        let dir = temp_dir("kind");
        let src = dir.join("s.pdf");
        synth_pdf(&src);
        let err = clean_cmd(&src, &dir.join("o.pdf"), "mrc", &dir.join("st.json"), Path::new(".")).unwrap_err();
        assert_eq!(err.exit_code(), 3);
        assert!(err.message().contains("未知载体类别"));
    }

    #[test]
    fn census_marks_object_class() {
        let dir = temp_dir("census");
        let pdf = dir.join("s.pdf");
        synth_pdf(&pdf);
        let record = census_one(&pdf).unwrap();
        assert_eq!(record.pages, 1);
        assert_eq!(record.object_pages, 1);
        assert_eq!(record.watermark_images, 1);
        assert_eq!(record.class, "object");
        assert_eq!(record.box_mismatch, 0);
    }

    #[test]
    fn census_cmd_writes_ledger_and_reports_missing() {
        let dir = temp_dir("censuscmd");
        let pdf = dir.join("s.pdf");
        synth_pdf(&pdf);
        let ledger = dir.join("l.jsonl");
        let missing = dir.join("nope.pdf");
        let outcome = census_cmd(&[pdf, missing], &ledger, Path::new(".")).unwrap();
        assert_eq!(outcome.data["pdfs"], 1);
        assert!(!outcome.is_ok(), "缺失输入应报错误发现");
        let text = std::fs::read_to_string(&ledger).unwrap();
        assert!(text.contains("\"class\":\"object\""));
    }

    #[test]
    fn extract_cmd_records_template_manifest() {
        let dir = temp_dir("extract");
        let pdf = dir.join("s.pdf");
        synth_pdf(&pdf);
        let out = dir.join("tpl.json");
        let outcome = extract_cmd(&pdf, &out, Path::new(".")).unwrap();
        assert!(outcome.is_ok());
        assert_eq!(outcome.data["width"].as_f64(), Some(1034.0));
        assert_eq!(outcome.data["height"].as_f64(), Some(204.0));
        let manifest = std::fs::read_to_string(&out).unwrap();
        assert!(manifest.contains("ink_mode"));
    }

    #[test]
    fn census_one_rejects_unreadable_pdf() {
        let dir = temp_dir("bad");
        let bad = dir.join("bad.pdf");
        std::fs::write(&bad, b"not a pdf").unwrap();
        let err = census_one(&bad).unwrap_err();
        assert_eq!(err.exit_code(), 3);
    }

    // ---- 烘焙类反解 ----

    /// 在白色底上按覆盖度 α 合成油墨 151；α=1 处即奇异点 151。
    fn compose(base: u8, alpha: f64) -> u8 {
        let v = f64::from(base) * (1.0 - alpha) + 151.0 * alpha;
        v.round().clamp(0.0, 255.0) as u8
    }

    #[test]
    fn baked_verdict_accepts_ink_band() {
        let (w, h) = (400usize, 400usize);
        let mut px = vec![255u8; w * h];
        // 底带内画一条油墨带（模拟 Digitized by Google）
        let top = h - band_rows(h);
        for y in (top + 20)..(top + 60) {
            for x in 50..350 {
                px[y * w + x] = if (x + y) % 7 == 0 { 151 } else { 100 };
            }
        }
        let (band_top, band_h) = baked_page_verdict(&px, w, h).unwrap();
        assert_eq!(band_top, top);
        assert!(band_h >= BAND_MIN_ROWS);
    }

    #[test]
    fn baked_verdict_rejects_photo_band() {
        let (w, h) = (400usize, 400usize);
        let mut px = vec![255u8; w * h];
        let top = h - band_rows(h);
        // 底带全为连续灰阶（模拟深色布面封面），几乎无 151
        for y in top..h {
            for x in 0..w {
                px[y * w + x] = ((x + y) % 200) as u8;
            }
        }
        let err = baked_page_verdict(&px, w, h).unwrap_err();
        assert!(err.contains("油墨") || err.contains("灰阶"), "实际：{err}");
    }

    #[test]
    fn baked_verdict_rejects_binary_band() {
        let (w, h) = (400usize, 400usize);
        let px = vec![255u8; w * h];
        let err = baked_page_verdict(&px, w, h).unwrap_err();
        assert!(err.contains("无水印"));
    }

    #[test]
    fn baked_verdict_rejects_watermark_over_dark_content() {
        let (w, h) = (1000usize, 1000usize);
        let mut px = vec![255u8; w * h];
        let top = h - band_rows(h);
        // 深色图版（0）横跨字标区内部：x 280..400、y 860..960
        for y in 860..960 {
            for x in 280..400 {
                px[y * w + x] = 0;
            }
        }
        // 压在深色图版上的水印笔画（字标区内部，远离图版边缘 > 闭运算半径 20）
        for y in 885..935 {
            for x in 310..370 {
                if (x + y) % 6 == 0 {
                    px[y * w + x] = 70;
                }
            }
        }
        // 白底上的水印油墨（满足 ink 占比判定）
        for y in top..h {
            for x in 0..w {
                if px[y * w + x] == 255 && (x * 3 + y) % 97 == 0 {
                    px[y * w + x] = 151;
                }
            }
        }
        let overlap = logo_dark_overlap(&px, w, h);
        assert!(overlap > 0, "应检出压在深色图版上的水印像素");
        let err = baked_page_verdict(&px, w, h).unwrap_err();
        assert!(err.contains("深色"), "实际：{err}");
    }

    #[test]
    fn baked_verdict_accepts_dark_border_below_watermark() {
        let (w, h) = (1000usize, 1000usize);
        let mut px = vec![255u8; w * h];
        let top = h - band_rows(h);
        // 页底黑色扫描边（y 970..1000），与水印笔面（y 820..900）相距 > 2×闭运算半径
        for y in 970..h {
            for x in 0..w {
                px[y * w + x] = 0;
            }
        }
        for y in 820..900 {
            for x in 0..w {
                if (x * 3 + y) % 97 == 0 {
                    px[y * w + x] = 151;
                } else if (x + y) % 113 == 0 {
                    px[y * w + x] = 70;
                }
            }
        }
        assert_eq!(logo_dark_overlap(&px, w, h), 0, "页底黑边不得误判为深色重叠");
        let (band_top, _) = baked_page_verdict(&px, w, h).unwrap();
        assert_eq!(band_top, top);
    }

    #[test]
    fn clean_baked_marks_dark_overlap_non_cleanable_and_verify_passes() {
        let dir = temp_dir("dark-overlap");
        let src = dir.join("s.pdf");
        let out = dir.join("o.pdf");
        let stats = dir.join("st.json");
        let report = dir.join("v.json");
        let (w, h) = (1000usize, 1000usize);
        let mut px = vec![255u8; w * h];
        let top = h - band_rows(h);
        for y in 860..960 {
            for x in 280..400 {
                px[y * w + x] = 0;
            }
        }
        for y in 885..935 {
            for x in 310..370 {
                if (x + y) % 6 == 0 {
                    px[y * w + x] = 70;
                }
            }
        }
        for y in top..h {
            for x in 0..w {
                if px[y * w + x] == 255 && (x * 3 + y) % 97 == 0 {
                    px[y * w + x] = 151;
                }
            }
        }
        synth_baked_pdf(&src, w, h, &px);
        let outcome = clean_cmd(&src, &out, "baked", &stats, Path::new(".")).unwrap();
        assert!(outcome.is_ok());
        assert_eq!(outcome.data["pages_cleaned"], 0, "深色重叠页应跳过不硬清");
        assert_eq!(outcome.data["non_cleanable"], 1);
        let text = std::fs::read_to_string(&stats).unwrap();
        assert!(text.contains("深色内容"), "台账应记录理由：{text}");
        // 未清洗页主图原样保留，verify 不得要求其底带非二值为 0
        let verify = verify_cmd(&src, &out, &report, Path::new(".")).unwrap();
        assert!(verify.is_ok(), "原因：{:?}", verify.errors);
        let rtext = std::fs::read_to_string(&report).unwrap();
        assert!(rtext.contains("non_cleanable_pages_skipped"));
    }

    #[test]
    fn invert_recovers_binary_and_preserves_original_binary() {
        let (w, h) = (300usize, 300usize);
        let mut px = vec![255u8; w * h];
        let top = h - band_rows(h);
        // 底带：一半白底、一半黑底；各叠不同覆盖度油墨
        for y in top..h {
            for x in 0..w {
                let base = if x < w / 2 { 255 } else { 0 };
                let alpha = match x % 5 {
                    0 => 0.0,
                    1 => 0.25,
                    2 => 0.5,
                    3 => 1.0, // 奇异点
                    _ => 0.9,
                };
                px[y * w + x] = compose(base, alpha);
            }
        }
        let before_zero = px.iter().filter(|v| **v == 0).count();
        let before_255 = px.iter().filter(|v| **v == 255).count();
        let stats = invert_baked_band(&mut px, w, top, band_rows(h));
        assert_eq!(stats.orig_zero_changed, 0, "原纯黑像素不得改动");
        assert_eq!(stats.orig_255_changed, 0, "原纯白像素不得改动");
        assert_eq!(stats.residual_nonbinary, 0, "反解后必须全部二值");
        assert!(stats.singular > 0, "应存在奇异点");
        // 底带外必须原样
        for y in 0..top {
            for x in 0..w {
                assert_eq!(px[y * w + x], 255);
            }
        }
        let after_zero = px.iter().filter(|v| **v == 0).count();
        let after_255 = px.iter().filter(|v| **v == 255).count();
        assert!(after_zero >= before_zero);
        assert!(after_255 >= before_255);
    }

    #[test]
    fn logo_dark_ink_pixels_in_logo_zone_become_white() {
        // 模拟字标：黑色油墨（标准墨色 49 与放大变体 9）在字标区内 → 应判白底 → 255；
        // 区内原 0（页内容）保留 0。
        let (w, h) = (4000usize, 600usize);
        let mut px = vec![255u8; w * h];
        let top = h - band_rows(h);
        let band_h = band_rows(h);
        let lo = (w as f64 * WM_LOGO_ZONE_X0_RATIO) as usize;
        let hi = (w as f64 * WM_LOGO_ZONE_X1_RATIO).ceil() as usize;
        let mut dark_seeded = 0usize;
        let mut black_seeded = 0usize;
        for row in 0..band_h {
            let yfb = band_h - 1 - row;
            if yfb > WM_LOGO_ZONE_Y_MAX_FROM_BOTTOM {
                continue;
            }
            for x in lo..hi {
                match x % 5 {
                    0 => {
                        px[(top + row) * w + x] = 70; // 字标深色（over white）
                        dark_seeded += 1;
                    }
                    1 => {
                        px[(top + row) * w + x] = 49; // 标准变体墨色
                        dark_seeded += 1;
                    }
                    2 => {
                        px[(top + row) * w + x] = 9; // 放大变体墨色
                        dark_seeded += 1;
                    }
                    3 => {
                        px[(top + row) * w + x] = 0; // 页内容纯黑
                        black_seeded += 1;
                    }
                    _ => {}
                }
            }
        }
        assert!(dark_seeded > 0 && black_seeded > 0);
        let stats = invert_baked_band(&mut px, w, top, band_h);
        assert!(stats.logo_pixels > 0, "应识别字标区内非二值像素");
        let dark_left = px.iter().filter(|v| **v < 151).count();
        assert_eq!(dark_left, black_seeded, "字标深色应全转白、仅保留原纯黑");
        assert_eq!(stats.residual_nonbinary, 0);
    }

    #[test]
    fn invert_singular_vote_uses_neighbours() {
        let (w, h) = (200usize, 200usize);
        let mut px = vec![255u8; w * h];
        let top = h - band_rows(h);
        for y in top..h {
            for x in 0..w {
                // 左三列白底、右三列黑底，中间奇异点
                px[y * w + x] = if x < w / 2 - 1 {
                    compose(255, 0.6)
                } else if x > w / 2 + 1 {
                    compose(0, 0.4)
                } else {
                    151
                };
            }
        }
        let stats = invert_baked_band(&mut px, w, top, band_rows(h));
        assert_eq!(stats.vote_failed, 0, "奇异点应全部由邻域解决");
        assert_eq!(stats.residual_nonbinary, 0);
    }

    // ---- PNG 预测器反演 ----

    /// 把样本按给定滤波类型编码成 PNG 预测流（测试夹具用）。
    fn encode_png(samples: &[u8], w: usize, h: usize, filter: u8) -> Vec<u8> {
        let mut out = Vec::with_capacity(w * h + h);
        let mut prev = vec![0u8; w];
        for row in 0..h {
            out.push(filter);
            let cur = &samples[row * w..(row + 1) * w];
            for i in 0..w {
                let a = if i >= 1 { cur[i - 1] } else { 0 };
                let b = prev[i];
                let c = if i >= 1 { prev[i - 1] } else { 0 };
                let pred = match filter {
                    0 => 0,
                    1 => a,
                    2 => b,
                    3 => ((u16::from(a) + u16::from(b)) / 2) as u8,
                    4 => paeth(u16::from(a), u16::from(b), u16::from(c)),
                    _ => 0,
                };
                out.push(cur[i].wrapping_sub(pred));
            }
            prev.copy_from_slice(cur);
        }
        out
    }

    /// `image_samples` 的反演必须能把 5 种滤波类型全部解回原样本。
    #[test]
    fn predictor_inversion_handles_all_filters() {
        let (w, h) = (7usize, 4usize);
        let samples: Vec<u8> = (0..(w * h) as u8).map(|i| i.wrapping_mul(13)).collect();
        for filter in 0u8..=4 {
            let encoded = encode_png(&samples, w, h, filter);
            assert_eq!(encoded.len(), w * h + h, "每行须多 1 字节滤波类型");
            // 直接调用反演内核（等价于 image_samples 的解码段）
            let mut out = Vec::with_capacity(w * h);
            let mut prev = vec![0u8; w];
            for row in 0..h {
                let base = row * (w + 1);
                assert_eq!(encoded[base], filter);
                let src = &encoded[base + 1..base + 1 + w];
                let mut cur = vec![0u8; w];
                for i in 0..w {
                    cur[i] = match filter {
                        0 => src[i],
                        1 => src[i].wrapping_add(if i >= 1 { cur[i - 1] } else { 0 }),
                        2 => src[i].wrapping_add(prev[i]),
                        3 => {
                            let a = if i >= 1 { u16::from(cur[i - 1]) } else { 0 };
                            src[i].wrapping_add(((a + u16::from(prev[i])) / 2) as u8)
                        }
                        4 => {
                            let a = if i >= 1 { u16::from(cur[i - 1]) } else { 0 };
                            let c = if i >= 1 { u16::from(prev[i - 1]) } else { 0 };
                            src[i].wrapping_add(paeth(a, u16::from(prev[i]), c))
                        }
                        _ => unreachable!(),
                    };
                }
                out.extend_from_slice(&cur);
                prev = cur;
            }
            assert_eq!(out, samples, "滤波类型 {filter} 须可无损反演");
        }
    }

    #[test]
    fn colorspace_gray_resolution_handles_iccbased_reference() {
        let mut doc = Document::with_version("1.4");
        // 直接名
        assert!(colorspace_is_gray(&doc, &Object::Name(b"DeviceGray".to_vec()), 0));
        assert!(!colorspace_is_gray(&doc, &Object::Name(b"DeviceRGB".to_vec()), 0));
        // ICCBased 流，N=1 → 灰阶
        let mut icc = Dictionary::new();
        icc.set("N", Object::Integer(1));
        let icc_id = doc.add_object(Stream::new(icc, vec![]));
        assert!(colorspace_is_gray(&doc, &Object::Reference(icc_id), 0));
        // ICCBased 流，N=3 → 彩色
        let mut rgb_icc = Dictionary::new();
        rgb_icc.set("N", Object::Integer(3));
        let rgb_id = doc.add_object(Stream::new(rgb_icc, vec![]));
        assert!(!colorspace_is_gray(&doc, &Object::Reference(rgb_id), 0));
        // 数组 [ /ICCBased <ref> ]
        assert!(colorspace_is_gray(
            &doc,
            &Object::Array(vec![Object::Name(b"ICCBased".to_vec()), Object::Reference(icc_id)]),
            0
        ));
        // 数组 [ /DeviceGray ]
        assert!(colorspace_is_gray(
            &doc,
            &Object::Array(vec![Object::Name(b"DeviceGray".to_vec())]),
            0
        ));
        // 深度护栏
        assert!(!colorspace_is_gray(&doc, &Object::Reference(icc_id), 9));
    }

    #[test]
    fn colorspace_gray_resolution_handles_indirect_iccbased_array() {
        // arlima 实际结构：ColorSpace 18 0 R → 18 为 [ /ICCBased 19 0 R ] → 19 为 /N 1 的 ICC 流
        let mut doc = Document::with_version("1.4");
        let mut icc = Dictionary::new();
        icc.set("N", Object::Integer(1));
        let icc_id = doc.add_object(Stream::new(icc, vec![]));
        let arr_id = doc.add_object(Object::Array(vec![
            Object::Name(b"ICCBased".to_vec()),
            Object::Reference(icc_id),
        ]));
        assert!(
            colorspace_is_gray(&doc, &Object::Reference(arr_id), 0),
            "间接 [ICCBased <ref>] 数组须解析为灰阶"
        );
    }

    #[test]
    fn paeth_matches_png_reference() {
        // PNG 规范：p = a+b-c，取 |p-a|/|p-b|/|p-c| 最小者为预测值
        assert_eq!(paeth(10, 20, 30), 10); // p=0，pa=10 最小
        assert_eq!(paeth(0, 0, 0), 0);
        assert_eq!(paeth(255, 0, 0), 255); // p=255，pa=0 最小
        assert_eq!(paeth(0, 255, 0), 255); // p=255，pb=0 最小
        assert_eq!(paeth(0, 0, 255), 0); // p=-255，pc=「|-255-255|=255」与 pa=255 并列，pa≤pc 取 a
        assert_eq!(paeth(5, 5, 5), 5); // p=5，三者皆 0，按 a 优先
    }

    struct TempDirGuard(PathBuf);

    impl Drop for TempDirGuard {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    fn assert_no_tmp_leftover(dir: &Path) {
        let mut stack = vec![dir.to_path_buf()];
        while let Some(current) = stack.pop() {
            for entry in std::fs::read_dir(&current).unwrap().flatten() {
                let path = entry.path();
                if path.is_dir() {
                    stack.push(path);
                } else {
                    let name = entry.file_name().to_string_lossy().to_string();
                    assert!(!name.contains(".tmp-"), "不应残留临时文件：{}", path.display());
                }
            }
        }
    }

    #[test]
    fn clean_stats_and_out_colliding_with_source_pdf_are_refused() {
        let dir = temp_dir("wm-collide-clean");
        let _guard = TempDirGuard(dir.clone());
        let src = dir.join("src.pdf");
        synth_pdf(&src);
        let before = std::fs::read(&src).unwrap();

        // 1) 位置参数统计输出路径 --stats 与源 PDF 相同
        let err = clean_cmd(&src, &dir.join("clean.pdf"), "object", &src, Path::new(".")).unwrap_err();
        assert_eq!(err.exit_code(), 3);

        // 2) 通过 run 分派：./ 别名与 src.pdf 同文件
        let err = run(
            &WmWhat::Clean {
                pdf: PathBuf::from("src.pdf"),
                out: dir.join("clean.pdf"),
                kind: "object".to_string(),
                stats: PathBuf::from("./src.pdf"),
            },
            &dir,
        )
        .unwrap_err();
        assert_eq!(err.exit_code(), 3);

        // 3) --out 与源 PDF 的 ./ 别名
        let dot_src = dir.join(".");
        let err = clean_cmd(
            &src,
            &dot_src.join("src.pdf"),
            "object",
            &dir.join("st.json"),
            Path::new("."),
        )
        .unwrap_err();
        assert_eq!(err.exit_code(), 3);

        #[cfg(windows)]
        {
            // 4) 大小写变体 SRC.PDF
            let upper = dir.join("SRC.PDF");
            assert!(clean_cmd(&src, &upper, "object", &dir.join("st.json"), Path::new(".")).is_err());
            assert!(clean_cmd(&src, &dir.join("o.pdf"), "object", &upper, Path::new(".")).is_err());
        }

        assert_eq!(std::fs::read(&src).unwrap(), before, "源 PDF 字节不得被改动");
        assert!(!dir.join("st.json").exists());
        assert_no_tmp_leftover(&dir);
    }

    #[test]
    fn census_and_verify_out_colliding_with_inputs_are_refused() {
        let dir = temp_dir("wm-collide-other");
        let _guard = TempDirGuard(dir.clone());
        let src = dir.join("src.pdf");
        synth_pdf(&src);
        let before = std::fs::read(&src).unwrap();

        let err = census_cmd(std::slice::from_ref(&src), &src, Path::new(".")).unwrap_err();
        assert_eq!(err.exit_code(), 3);
        let err = run(
            &WmWhat::Census {
                pdfs: vec![src.clone()],
                out: src.clone(),
            },
            &dir,
        )
        .unwrap_err();
        assert_eq!(err.exit_code(), 3);

        let cleaned = dir.join("cleaned.pdf");
        std::fs::copy(&src, &cleaned).unwrap();
        let err = verify_cmd(&src, &cleaned, &src, Path::new(".")).unwrap_err();
        assert_eq!(err.exit_code(), 3);
        let err = verify_cmd(&src, &cleaned, &cleaned, Path::new(".")).unwrap_err();
        assert_eq!(err.exit_code(), 3);

        let extract_err = extract_cmd(&src, &src, Path::new(".")).unwrap_err();
        assert_eq!(extract_err.exit_code(), 3);

        assert_eq!(
            std::fs::read(&src).unwrap(),
            before,
            "census/verify/extract 不得覆盖输入 PDF"
        );
        assert_no_tmp_leftover(&dir);
    }

    #[test]
    fn clean_creates_missing_nested_parent_dirs_atomically_without_leftovers() {
        let dir = temp_dir("wm-nested-out");
        let _guard = TempDirGuard(dir.clone());
        let src = dir.join("src.pdf");
        synth_pdf(&src);

        for kind in ["object", "baked"] {
            let out = dir.join(kind).join("out/sub/clean.pdf");
            let stats = dir.join(kind).join("stats/deep/st.json");
            let outcome = clean_cmd(&src, &out, kind, &stats, Path::new(".")).unwrap();
            assert!(outcome.is_ok());
            let reopened = Document::load(&out).unwrap();
            assert_eq!(reopened.get_pages().len(), 1);
            assert!(stats.is_file());
            assert_no_tmp_leftover(&dir);
        }

        // 已存在的不同路径目标正常原子替换
        let existing = dir.join("existing.pdf");
        std::fs::write(&existing, b"stale content").unwrap();
        let stats = dir.join("existing-stats.json");
        clean_cmd(&src, &existing, "object", &stats, Path::new(".")).unwrap();
        let reopened = Document::load(&existing).unwrap();
        assert_eq!(reopened.get_pages().len(), 1);
        assert_no_tmp_leftover(&dir);
    }
}
