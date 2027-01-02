//! `rounds`：逐页多轮独立直读记录的校验、比较、Markdown 草稿导出与 ALTO 4.4 结构导出（001-B0）。
//!
//! 约定见 `specs/001-critical-en-base-text/contracts/rounds-jsonl.md` 与任务书 R-16–R-19：
//! * 每轮一个 JSON（UTF-8），字段含卷次、副本、扫描页、印刷页、轮次、状态、语言／文字标签、
//!   版式结构、blocks 与整页文本；
//! * 每页至少 3 个独立 `ok` 轮次；任两轮差异、`[unclear]`／`[?]`、结构不一致、语言／文字歧义时
//!   须追加轮次；`rounds compare` 生成确定性 `rounds-compare.jsonl`；
//! * `rounds alto` 由单轮结构记录生成 ALTO XML 4.4（`ns-v4`）；`rounds markdown` 由单轮记录
//!   机械投影 Md 草稿（ADR-0153／ADR-0189，替代已隔离的 `md_rounds.py`）。
//!
//! 工具只读记录、只做机械校验、比较与格式导出，不承担辨字（001 R-02／R-03）。

use std::collections::{BTreeMap, BTreeSet, HashSet};
use std::fs;
use std::path::{Path, PathBuf};

use clap::Subcommand;
use serde_json::{Map, Value, json};
use unicode_normalization::UnicodeNormalization;

use crate::outcome::{AppError, Outcome};
use crate::util::{read_text, rel};

/// 目录递归深度上限（防符号链接环或超深目录栈溢出）。
const MAX_DIR_DEPTH: usize = 64;

/// 每页至少独立 `ok` 轮次数。
pub const MIN_ROUNDS: usize = 3;
/// 轮次状态合法值。
pub const STATUSES: &[&str] = &["ok", "unclear", "missing", "blank", "unreadable"];
/// block 类型合法值。
pub const KINDS: &[&str] = &[
    "heading", "body", "quote", "list", "footnote", "margin", "table", "caption",
];
/// 差异分类合法值。
pub const DIFF_KINDS: &[&str] = &[
    "layout",
    "wording",
    "punctuation",
    "numeral",
    "name",
    "footnote",
    "table",
    "structure",
    "script",
    "language",
    "transliteration",
    "scan_artifact",
];

/// `thorndike rounds` 子命令。
#[derive(Debug, Clone, PartialEq, Eq, Subcommand)]
pub enum RoundsWhat {
    /// 校验一轮或多轮记录（字段、标签、block／text、R-17 元数据与跨页结构）
    Check {
        /// 轮次 JSON 文件或目录（目录递归收集 `*.json`）
        #[arg(required = true)]
        paths: Vec<PathBuf>,
        /// 强制每份记录具备完整 R-17 元数据（088 门 2；缺省对含部分元数据的批次强校验）
        #[arg(long)]
        require_r17: bool,
        /// 历史批次验收记录（ADR-0192）：仅将清单内文件、按 SHA-256 绑定、逐码降级为告警
        #[arg(long)]
        acceptance: Option<PathBuf>,
    },
    /// 经 lane-scope 与 R-17 元数据强制写入一轮记录（088 门 1／2）
    Write {
        /// lane 标识（ADR-0147 平衡八路，如 V1.1／V1.2／V3+4）
        #[arg(long)]
        lane: String,
        /// 副本标识（须在 58 本登记内且属该 lane 卷域）
        #[arg(long)]
        copy: String,
        /// 输入轮次 JSON 文件（只读）
        #[arg(long)]
        in_file: PathBuf,
        /// 渲染页图 PNG 路径（image_sha256 由此计算，不接受输入或外部传入）
        #[arg(long)]
        image: PathBuf,
        /// 会话标识
        #[arg(long)]
        session_id: String,
        /// 产出模型标识
        #[arg(long)]
        model: String,
        /// ISO 8601 时间戳
        #[arg(long)]
        created_at: String,
    },
    /// 按页比较各轮记录并输出确定性 JSONL
    Compare {
        /// 轮次 JSON 文件或目录（目录递归收集 `*.json`）
        #[arg(required = true)]
        paths: Vec<PathBuf>,
        /// 输出 JSONL 路径（相对 `--root` 或绝对路径）
        #[arg(long)]
        out: PathBuf,
    },
    /// 由逐轮记录导出 Markdown 草稿（ADR-0153／ADR-0189）
    Markdown {
        /// 轮次 JSON 文件或目录（目录递归收集 `*.json`）
        #[arg(required = true)]
        paths: Vec<PathBuf>,
        /// 输出根目录（相对 `--root` 或绝对路径）；落点 `<out>/<copy_id>/r<RR>/<scan:%04d>.md`
        #[arg(long)]
        out: PathBuf,
        /// 批次标签（写入 HTML 注释）；缺省取记录 `batch` 字段，均无则省略该段
        #[arg(long)]
        batch: Option<String>,
        /// 只读核对：不写盘，逐文件比对已有草稿，漂移报 `E_ROUNDS_MD_DRIFT`
        #[arg(long)]
        check: bool,
    },
    /// 由单轮记录导出 ALTO XML 4.4
    Alto {
        /// 轮次 JSON 文件
        file: PathBuf,
        /// 输出 ALTO XML 路径
        #[arg(long)]
        out: PathBuf,
        /// 导出后用内置官方 ALTO 4.4 XSD 派生校验（088 门 3）
        #[arg(long)]
        validate: bool,
        /// 外部 ALTO 4.4 XSD 路径（缺省用内置 `thorndike-core/data/alto-4-4.xsd`）
        #[arg(long)]
        xsd: Option<PathBuf>,
    },
}

/// 一条轮次记录（解析后的最小字段集）。
#[derive(Debug, Clone)]
struct Round {
    path: String,
    volume: u64,
    copy_id: String,
    scan_page: u64,
    printed_page: String,
    round: u64,
    status: String,
    languages: Vec<String>,
    scripts: Vec<String>,
    layout: Value,
    blocks: Vec<Value>,
    text: String,
    #[allow(dead_code)]
    image_sha256: String,
}

impl Round {
    fn key(&self) -> (String, u64) {
        (self.copy_id.clone(), self.scan_page)
    }
}

/// 按子命令分派。
pub fn run(what: &RoundsWhat, root: &Path) -> Result<Outcome, AppError> {
    match what {
        RoundsWhat::Check {
            paths,
            require_r17,
            acceptance,
        } => check_cmd(
            paths,
            *require_r17,
            acceptance.as_deref().map(|p| resolve(root, p)),
            root,
        ),
        RoundsWhat::Write {
            lane,
            copy,
            in_file,
            image,
            session_id,
            model,
            created_at,
        } => write_cmd(
            lane,
            copy,
            &resolve(root, in_file),
            &resolve(root, image),
            session_id,
            model,
            created_at,
            root,
        ),
        RoundsWhat::Compare { paths, out } => compare_cmd(paths, &resolve(root, out), root),
        RoundsWhat::Markdown {
            paths,
            out,
            batch,
            check,
        } => markdown_cmd(paths, &resolve(root, out), batch.as_deref(), *check, root),
        RoundsWhat::Alto {
            file,
            out,
            validate,
            xsd,
        } => alto_cmd(
            &resolve(root, file),
            &resolve(root, out),
            *validate,
            xsd.as_deref().map(|p| resolve(root, p)),
            root,
        ),
    }
}

fn resolve(root: &Path, path: &Path) -> PathBuf {
    if path.is_absolute() {
        path.to_path_buf()
    } else {
        root.join(path)
    }
}

fn collect_json(paths: &[PathBuf], root: &Path) -> Result<Vec<PathBuf>, AppError> {
    let mut out = Vec::new();
    for raw in paths {
        let path = resolve(root, raw);
        let meta =
            fs::metadata(&path).map_err(|_| AppError::Missing(format!("轮次路径不存在: {}", rel(root, &path))))?;
        if meta.is_dir() {
            collect_dir(&path, &mut out)?;
        } else {
            out.push(path);
        }
    }
    out.sort();
    out.dedup();
    Ok(out)
}

fn collect_dir(dir: &Path, out: &mut Vec<PathBuf>) -> Result<(), AppError> {
    collect_dir_at(dir, out, 0)
}

fn collect_dir_at(dir: &Path, out: &mut Vec<PathBuf>, depth: usize) -> Result<(), AppError> {
    if depth > MAX_DIR_DEPTH {
        return Err(AppError::Data(format!(
            "目录递归超过 {MAX_DIR_DEPTH} 层：{}",
            dir.display()
        )));
    }
    let mut entries: Vec<PathBuf> = Vec::new();
    for entry in fs::read_dir(dir).map_err(|err| AppError::Data(format!("读取目录失败 {}: {err}", dir.display())))?
    {
        let entry = entry.map_err(|err| AppError::Data(format!("读取目录项失败 {}: {err}", dir.display())))?;
        entries.push(entry.path());
    }
    entries.sort();
    for path in entries {
        let meta = fs::symlink_metadata(&path)
            .map_err(|err| AppError::Data(format!("读取文件属性失败 {}: {err}", path.display())))?;
        if meta.file_type().is_symlink() {
            continue;
        }
        if meta.is_dir() {
            collect_dir_at(&path, out, depth + 1)?;
        } else if matches!(
            path.extension().and_then(|ext| ext.to_str()),
            Some("json") | Some("jsonl")
        ) {
            out.push(path);
        }
    }
    Ok(())
}

fn parse_round(path: &Path, root: &Path, outcome: &mut Outcome) -> Option<Round> {
    let text = match read_text(path, &rel(root, path)) {
        Ok(text) => text,
        Err(err) => {
            outcome.err("E_ROUNDS_READ", format!("{}: {err}", rel(root, path)));
            return None;
        }
    };
    let json_text: &str = if path.extension().and_then(|ext| ext.to_str()) == Some("jsonl") {
        let mut lines = text.lines().filter(|line| !line.trim().is_empty());
        let Some(line) = lines.next() else {
            outcome.err("E_ROUNDS_JSON", format!("{}: JSONL 为空", rel(root, path)));
            return None;
        };
        if lines.next().is_some() {
            outcome.err(
                "E_ROUNDS_JSON",
                format!("{}: 每轮 JSONL 只允许一条记录", rel(root, path)),
            );
            return None;
        }
        line
    } else {
        &text
    };
    let value: Value = match serde_json::from_str(json_text) {
        Ok(value) => value,
        Err(err) => {
            outcome.err("E_ROUNDS_JSON", format!("{}: 非法 JSON: {err}", rel(root, path)));
            return None;
        }
    };
    let relpath = rel(root, path);
    let mut round = validate_round(&value, &relpath, outcome)?;
    round.path = relpath;
    Some(round)
}

fn validate_round(value: &Value, relpath: &str, outcome: &mut Outcome) -> Option<Round> {
    let before = outcome.errors.len();
    let obj = match value.as_object() {
        Some(obj) => obj,
        None => {
            outcome.err("E_ROUNDS_OBJECT", format!("{relpath}: 顶层应为 JSON 对象"));
            return None;
        }
    };
    let volume = req_u64(obj, "volume", relpath, outcome);
    let scan_page = req_u64(obj, "scan_page", relpath, outcome);
    let round = req_u64(obj, "round", relpath, outcome);
    let copy_id = req_str(obj, "copy_id", relpath, outcome);
    let printed_page = req_str(obj, "printed_page", relpath, outcome);
    let status = req_str(obj, "status", relpath, outcome);
    let text = if status == "ok" {
        req_str(obj, "text", relpath, outcome)
    } else {
        obj.get("text").and_then(Value::as_str).unwrap_or("").trim().to_string()
    };
    if let Some(volume) = volume
        && !(1..=8).contains(&volume)
    {
        outcome.err("E_ROUNDS_VOLUME", format!("{relpath}: volume 应在 1–8，实际 {volume}"));
    }
    if volume == Some(0) || scan_page == Some(0) || round == Some(0) {
        outcome.err(
            "E_ROUNDS_RANGE",
            format!("{relpath}: volume／scan_page／round 须为正整数"),
        );
    }
    if !status.is_empty() && !STATUSES.contains(&status.as_str()) {
        outcome.err(
            "E_ROUNDS_STATUS",
            format!("{relpath}: 未知 status {status}（允许 {}）", STATUSES.join("／")),
        );
    }
    let languages = str_array(obj, "languages", relpath, outcome);
    let scripts = str_array(obj, "scripts", relpath, outcome);
    for lang in &languages {
        if !is_language_tag(lang) {
            outcome.err("E_ROUNDS_LANG", format!("{relpath}: 非法 BCP 47 语言标签 {lang}"));
        }
    }
    for script in &scripts {
        if !is_script_code(script) {
            outcome.err(
                "E_ROUNDS_SCRIPT",
                format!("{relpath}: 非法 ISO 15924 文字代码 {script}"),
            );
        }
    }
    let layout = obj.get("layout").cloned().unwrap_or(Value::Null);
    if !layout.is_object() {
        outcome.err("E_ROUNDS_LAYOUT", format!("{relpath}: 缺 layout 对象"));
    }
    let blocks = obj.get("blocks").and_then(Value::as_array).cloned().unwrap_or_default();
    if !obj.get("blocks").is_some_and(Value::is_array) {
        outcome.err("E_ROUNDS_BLOCKS", format!("{relpath}: 缺 blocks 数组"));
    }
    if status.as_str() == "ok" {
        validate_ok_content(&blocks, &text, &layout, relpath, outcome);
    }
    if outcome.errors.len() > before {
        return None;
    }
    Some(Round {
        path: relpath.to_string(),
        volume: volume.unwrap_or(0),
        copy_id,
        scan_page: scan_page.unwrap_or(0),
        printed_page,
        round: round.unwrap_or(0),
        status,
        languages,
        scripts,
        layout,
        blocks,
        text,
        image_sha256: obj
            .get("image_sha256")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_string(),
    })
}

fn validate_ok_content(blocks: &[Value], text: &str, layout: &Value, relpath: &str, outcome: &mut Outcome) {
    if blocks.is_empty() {
        outcome.err("E_ROUNDS_EMPTY", format!("{relpath}: status=ok 但 blocks 为空"));
        return;
    }
    let layout_obj = layout.as_object();
    if let Some(obj) = layout_obj {
        let head = obj.get("running_head");
        let valid_head = head.is_none_or(|h| {
            h.as_object().is_some_and(|o| {
                ["left", "center", "right"]
                    .iter()
                    .all(|k| o.get(*k).is_some_and(Value::is_string))
            })
        });
        if !valid_head {
            outcome.err(
                "E_ROUNDS_HEAD",
                format!("{relpath}: layout.running_head 须为 left/center/right 字符串对象"),
            );
        }
        if !obj
            .get("columns")
            .is_some_and(|c| c.as_u64().is_some_and(|n| (1..=2).contains(&n)))
        {
            outcome.err("E_ROUNDS_COLUMNS", format!("{relpath}: layout.columns 应为 1 或 2"));
        }
        if !obj
            .get("footnote_columns")
            .is_some_and(|c| c.as_u64().is_some_and(|n| n <= 2))
        {
            outcome.err("E_ROUNDS_FNCOL", format!("{relpath}: layout.footnote_columns 应为 0–2"));
        }
        // ALTO 4.4 的 `Page@WIDTH/HEIGHT` 在 XSD 中为 optional，但 NDNP OCR Profile v1.20
        // 要求必填。本仓库按配置档从严，但分两级：已登记 `layout.page_size` 而形状非法 → 报错；
        // 整页未登记 → 报警告（存量记录均未登记，若一律报错会使全部既有轮次无法校验）。
        let size = layout.get("page_size");
        let (width, height) = page_size(layout);
        if size.is_some() && (width.is_none() || height.is_none()) {
            outcome.err(
                "E_ROUNDS_PAGE_SIZE",
                format!("{relpath}: layout.page_size 须为 {{width, height}} 两个正数"),
            );
        } else if size.is_none() {
            outcome.warn(
                "W_ROUNDS_PAGE_SIZE",
                format!("{relpath}: 未登记 layout.page_size，导出的 ALTO 将缺 NDNP 配置档要求的 Page@WIDTH/HEIGHT"),
            );
        }
    }
    let mut parts: Vec<String> = Vec::new();
    let mut last_order = 0u64;
    let mut seen_block_ids: BTreeSet<String> = BTreeSet::new();
    for (idx, block) in blocks.iter().enumerate() {
        let Some(block_obj) = block.as_object() else {
            outcome.err("E_ROUNDS_BLOCK", format!("{relpath}: blocks[{idx}] 应为对象"));
            continue;
        };
        // B0 既有轮次记录不含可选 `id`；仅当存在时校验非空唯一，避免作废真实台账。
        let block_id = block_obj.get("id").and_then(Value::as_str).unwrap_or("").trim();
        if !block_id.is_empty() && !seen_block_ids.insert(block_id.to_string()) {
            outcome.err(
                "E_ROUNDS_BLOCK",
                format!("{relpath}: blocks[{idx}] id 重复：{block_id}"),
            );
        }
        let order = block_obj.get("order").and_then(Value::as_u64).unwrap_or(0);
        if order == 0 || (last_order != 0 && order <= last_order) {
            outcome.err(
                "E_ROUNDS_ORDER",
                format!("{relpath}: blocks[{idx}] order 须为正且严格递增（上一为 {last_order}，当前 {order}）"),
            );
        }
        last_order = order;
        let kind = block_obj.get("kind").and_then(Value::as_str).unwrap_or("");
        if !KINDS.contains(&kind) {
            outcome.err("E_ROUNDS_KIND", format!("{relpath}: blocks[{idx}] 未知 kind {kind:?}"));
        }
        let block_lang = block_obj
            .get("lang")
            .and_then(Value::as_str)
            .map(str::trim)
            .filter(|s| !s.is_empty());
        if block_lang.is_none() || !is_language_tag(block_lang.unwrap_or("")) {
            outcome.err(
                "E_ROUNDS_LANG",
                format!("{relpath}: blocks[{idx}] 缺合法 lang（BCP 47）"),
            );
        }
        let lines: Vec<String> = match block_obj.get("lines").and_then(Value::as_array) {
            Some(arr) => {
                let mut out = Vec::with_capacity(arr.len());
                for (line_idx, line) in arr.iter().enumerate() {
                    match line.as_str() {
                        Some(text) => out.push(text.to_string()),
                        None => outcome.err(
                            "E_ROUNDS_LINES",
                            format!("{relpath}: blocks[{idx}] lines[{line_idx}] 须为字符串"),
                        ),
                    }
                }
                out
            }
            None => Vec::new(),
        };
        if lines.is_empty() {
            outcome.err("E_ROUNDS_LINES", format!("{relpath}: blocks[{idx}] lines 为空"));
        }
        let joined = lines.join("\n");
        let btext = block_obj.get("text").and_then(Value::as_str).unwrap_or("");
        if joined != btext {
            outcome.err(
                "E_ROUNDS_BLOCK_TEXT",
                format!("{relpath}: blocks[{idx}] text 与 lines 拼接不一致"),
            );
        }
        parts.push(btext.to_string());
    }
    let expected = parts.join("\n\n");
    if expected != text {
        outcome.err(
            "E_ROUNDS_PAGE_TEXT",
            format!("{relpath}: 整页 text 与 blocks 拼接不一致"),
        );
    }
}

fn req_u64(obj: &Map<String, Value>, key: &str, relpath: &str, outcome: &mut Outcome) -> Option<u64> {
    match obj.get(key).and_then(Value::as_u64) {
        Some(value) => Some(value),
        None => {
            outcome.err("E_ROUNDS_FIELD", format!("{relpath}: 缺非负整数字段 {key}"));
            None
        }
    }
}

fn req_str(obj: &Map<String, Value>, key: &str, relpath: &str, outcome: &mut Outcome) -> String {
    match obj.get(key).and_then(Value::as_str) {
        Some(value) if !value.trim().is_empty() => value.trim().to_string(),
        _ => {
            outcome.err("E_ROUNDS_FIELD", format!("{relpath}: 缺非空字符串字段 {key}"));
            String::new()
        }
    }
}

fn str_array(obj: &Map<String, Value>, key: &str, relpath: &str, outcome: &mut Outcome) -> Vec<String> {
    match obj.get(key).and_then(Value::as_array) {
        Some(arr) => arr.iter().map(|item| item.as_str().unwrap_or("").to_string()).collect(),
        None => {
            outcome.err("E_ROUNDS_FIELD", format!("{relpath}: 缺字符串数组字段 {key}"));
            Vec::new()
        }
    }
}

/// 校验 BCP 47 语言标签的简化形状：主语言子标签 2–3 小写字母，可选 4 字母文字子标签。
pub fn is_language_tag(tag: &str) -> bool {
    let mut parts = tag.split('-');
    let Some(primary) = parts.next() else {
        return false;
    };
    if !(2..=3).contains(&primary.len()) || !primary.chars().all(|c| c.is_ascii_lowercase()) {
        return false;
    }
    let mut rest: Vec<&str> = parts.collect();
    if rest.is_empty() {
        return true;
    }
    if let Some(script) = rest.first()
        && is_script_code(script)
    {
        rest.remove(0);
    }
    rest.iter()
        .all(|sub| !sub.is_empty() && sub.len() <= 8 && sub.chars().all(|c| c.is_ascii_alphanumeric()))
}

/// 校验 ISO 15924 文字代码形状：四位字母，首字母大写、余下小写。
pub fn is_script_code(code: &str) -> bool {
    let bytes = code.as_bytes();
    bytes.len() == 4 && bytes[0].is_ascii_uppercase() && bytes[1..].iter().all(u8::is_ascii_lowercase)
}

fn check_cmd(
    paths: &[PathBuf],
    require_r17: bool,
    acceptance: Option<PathBuf>,
    root: &Path,
) -> Result<Outcome, AppError> {
    let files = collect_json(paths, root)?;
    if files.is_empty() {
        return Err(AppError::Missing("未找到轮次 JSON 文件".to_string()));
    }
    let mut outcome = Outcome::new(json!({}));
    let mut rounds = Vec::new();
    let mut raw_records: Vec<(String, Value)> = Vec::new();
    for file in &files {
        let relpath = rel(root, file);
        let text = match read_text(file, &relpath) {
            Ok(t) => t,
            Err(err) => {
                outcome.err("E_ROUNDS_READ", format!("{relpath}: {err}"));
                continue;
            }
        };
        let value: Value = match serde_json::from_str(&text) {
            Ok(v) => v,
            Err(err) => {
                outcome.err("E_ROUNDS_JSON", format!("{relpath}: 非法 JSON: {err}"));
                continue;
            }
        };
        crate::lane_guard::validate_r17(&value, &relpath, &mut outcome, require_r17);
        raw_records.push((relpath.clone(), value));
        if let Some(round) = parse_round(file, root, &mut outcome) {
            rounds.push(round);
        }
    }
    let mut seen = HashSet::new();
    let mut statuses: BTreeMap<String, usize> = BTreeMap::new();
    for round in &rounds {
        let key = (round.copy_id.clone(), round.scan_page, round.round);
        if !seen.insert(key.clone()) {
            outcome.err(
                "E_ROUNDS_DUP",
                format!("{}: 重复轮次 {} 扫描页 {} r{}", round.path, key.0, key.1, key.2),
            );
        }
        *statuses.entry(round.status.clone()).or_default() += 1;
    }
    // 088 附加谓词：跨页续注一致性与脚注切分口径。
    crate::lane_guard::validate_continuation(&raw_records, &mut outcome);
    crate::lane_guard::validate_footnote_split(&raw_records, &mut outcome);
    // ADR-0192：历史批次验收记录（显式、按文件 SHA-256 与错误码绑定；默认不启用）。
    let mut acceptance_info = Value::Null;
    if let Some(path) = &acceptance {
        let record = load_acceptance(path, root)?;
        let downgraded = apply_acceptance(&mut outcome, &record, root)?;
        acceptance_info = json!({
            "path": record.path,
            "files": record.files.len(),
            "downgraded": downgraded,
        });
    }
    outcome.data = json!({
        "files": files.len(),
        "valid": rounds.len(),
        "statuses": statuses,
        "require_r17": require_r17,
        "acceptance": acceptance_info,
    });
    Ok(outcome)
}

/// 验收记录可降级的错误码（ADR-0192；其余码不得借验收放行）。
const ACCEPTABLE_CODES: &[&str] = &["E_ROUNDS_META", "E_ROUNDS_FN_SPLIT", "E_ROUNDS_CONTINUATION"];

struct AcceptedFile {
    sha256: String,
    findings: BTreeMap<String, String>,
}

struct Acceptance {
    path: String,
    files: BTreeMap<String, AcceptedFile>,
}

/// 读取历史批次验收 JSON（schema、路径、SHA-256 与错误码白名单均严格校验）。
fn load_acceptance(path: &Path, root: &Path) -> Result<Acceptance, AppError> {
    let relpath = rel(root, path);
    let text = read_text(path, &relpath)?;
    let value: Value = serde_json::from_str(&text).map_err(|e| AppError::Data(format!("{relpath} 非法 JSON: {e}")))?;
    if value.get("schema").and_then(Value::as_str) != Some("thorndike-rounds-acceptance/v1") {
        return Err(AppError::Data(format!(
            "E_ROUNDS_ACCEPTANCE: {relpath} schema 须为 thorndike-rounds-acceptance/v1"
        )));
    }
    let items = value
        .get("files")
        .and_then(Value::as_array)
        .ok_or_else(|| AppError::Data(format!("E_ROUNDS_ACCEPTANCE: {relpath} 缺 files 数组")))?;
    let mut files = BTreeMap::new();
    for item in items {
        let p = item.get("path").and_then(Value::as_str).unwrap_or("");
        let sha = item.get("sha256").and_then(Value::as_str).unwrap_or("");
        let path_ok = !p.is_empty()
            && !Path::new(p).is_absolute()
            && !Path::new(p)
                .components()
                .any(|c| matches!(c, std::path::Component::ParentDir));
        let sha_ok = sha.len() == 64 && sha.chars().all(|c| c.is_ascii_hexdigit());
        if !path_ok || !sha_ok {
            return Err(AppError::Data(format!(
                "E_ROUNDS_ACCEPTANCE: {relpath} 条目 path／sha256 非法（{p}）"
            )));
        }
        let mut findings = BTreeMap::new();
        let list = item
            .get("accepted_findings")
            .and_then(Value::as_array)
            .ok_or_else(|| AppError::Data(format!("E_ROUNDS_ACCEPTANCE: {relpath} {p} 缺 accepted_findings")))?;
        for finding in list {
            let code = finding.get("code").and_then(Value::as_str).unwrap_or("");
            let reason = finding.get("reason").and_then(Value::as_str).unwrap_or("");
            if !ACCEPTABLE_CODES.contains(&code) {
                return Err(AppError::Data(format!(
                    "E_ROUNDS_ACCEPTANCE: {relpath} {p} 的 {code} 不在可降级名单"
                )));
            }
            if reason.trim().is_empty() {
                return Err(AppError::Data(format!(
                    "E_ROUNDS_ACCEPTANCE: {relpath} {p} 的 {code} 缺 reason"
                )));
            }
            findings.insert(code.to_string(), reason.to_string());
        }
        if findings.is_empty() {
            return Err(AppError::Data(format!(
                "E_ROUNDS_ACCEPTANCE: {relpath} {p} 至少须一条 accepted_findings"
            )));
        }
        files.insert(
            p.to_string(),
            AcceptedFile {
                sha256: sha.to_string(),
                findings,
            },
        );
    }
    Ok(Acceptance { path: relpath, files })
}

/// 核验验收清单的 SHA-256 并将命中「文件＋错误码」的错误降级为 `W_<CODE>_ACCEPTED` 告警。
fn apply_acceptance(outcome: &mut Outcome, acceptance: &Acceptance, root: &Path) -> Result<usize, AppError> {
    for (p, entry) in &acceptance.files {
        let bytes =
            fs::read(root.join(p)).map_err(|_| AppError::Data(format!("E_ROUNDS_ACCEPTANCE: 验收文件不存在：{p}")))?;
        let actual = crate::lane_guard::sha256_bytes(&bytes);
        if actual != entry.sha256 {
            return Err(AppError::Data(format!(
                "E_ROUNDS_ACCEPTANCE_HASH: {p} 实测 {actual} ≠ 验收 {}",
                entry.sha256
            )));
        }
    }
    let mut downgraded = 0usize;
    let mut kept: Vec<crate::outcome::Finding> = Vec::new();
    let mut downgraded_warnings: Vec<crate::outcome::Finding> = Vec::new();
    for finding in outcome.errors.drain(..) {
        let file = finding.message.split_once(": ").map(|(f, _)| f).unwrap_or("");
        if let Some(entry) = acceptance.files.get(file)
            && let Some(reason) = entry.findings.get(&finding.code)
        {
            let code = format!("W_{}_ACCEPTED", finding.code.trim_start_matches("E_"));
            downgraded_warnings.push(crate::outcome::Finding::warn(
                &code,
                format!("{}（历史批次验收放行：{}）", finding.message, reason),
            ));
            downgraded += 1;
            continue;
        }
        kept.push(finding);
    }
    outcome.errors = kept;
    outcome.warnings.extend(downgraded_warnings);
    Ok(downgraded)
}

/// 088 门 1／2：`rounds write` 落点由 lane＋copy 登记推导，不接受任意 `--out`；
/// 强制 R-17 五字段并由 PNG 实测与规范化哈希自算 image_sha256／output_sha256。
/// ADR-0186：轮次槽位写一次——同字节重放幂等返回 `unchanged: true` 不重写；异字节拒绝覆盖（`E_ROUNDS_OVERWRITE`）。
#[allow(clippy::too_many_arguments)]
fn write_cmd(
    lane: &str,
    copy: &str,
    in_file: &Path,
    image: &Path,
    session_id: &str,
    model: &str,
    created_at: &str,
    root: &Path,
) -> Result<Outcome, AppError> {
    let copies = crate::lane_guard::registered_copies(root)?;
    if let Some(err) = crate::lane_guard::lane_scope_error(lane, copy, &copies) {
        return Err(AppError::Data(err));
    }
    if !crate::lane_guard::is_iso8601(created_at) {
        return Err(AppError::Data("E_ROUNDS_META: created_at 非 ISO 8601".to_string()));
    }
    if session_id.trim().is_empty() || model.trim().is_empty() {
        return Err(AppError::Data("E_ROUNDS_META: session_id／model 不得为空".to_string()));
    }
    let png = fs::read(image).map_err(|e| AppError::Missing(format!("无法读取渲染页图 {}: {e}", rel(root, image))))?;
    if png.len() < 8 || &png[..8] != b"\x89PNG\r\n\x1a\n" {
        return Err(AppError::Data(format!(
            "E_ROUNDS_META: {} 非 PNG 页图",
            rel(root, image)
        )));
    }
    let image_sha256 = crate::lane_guard::sha256_bytes(&png);
    let text = read_text(in_file, &rel(root, in_file))?;
    let input: Value =
        serde_json::from_str(&text).map_err(|e| AppError::Data(format!("{} 非法 JSON: {e}", rel(root, in_file))))?;
    let obj = input
        .as_object()
        .ok_or_else(|| AppError::Data("E_ROUNDS_OBJECT: 输入轮次顶层须为 JSON 对象".to_string()))?;
    let volume = obj.get("volume").and_then(Value::as_u64).unwrap_or(0);
    let scan_page = obj.get("scan_page").and_then(Value::as_u64).unwrap_or(0);
    let round = obj.get("round").and_then(Value::as_u64).unwrap_or(0);
    if volume == 0 || scan_page == 0 || round == 0 {
        return Err(AppError::Data(
            "E_ROUNDS_FIELD: volume／scan_page／round 须为正整数".to_string(),
        ));
    }
    if copies.get(copy) != Some(&volume) {
        return Err(AppError::Data(format!(
            "E_LANE_SCOPE: copy {copy} 登记卷 {} ≠ 记录卷 {volume}",
            copies.get(copy).copied().unwrap_or(0)
        )));
    }
    let record = crate::lane_guard::build_r17_object(&input, session_id, model, created_at, &image_sha256);
    let mut outcome = Outcome::new(json!({}));
    crate::lane_guard::validate_r17(&record, &rel(root, in_file), &mut outcome, true);
    if !outcome.is_ok() {
        return Ok(outcome);
    }
    // 先做结构校验，再写盘；拒绝把坏记录写入 lane 目录。
    let dir = root.join("_sources/ocr").join(copy).join("rounds");
    let filename = format!("r{round:02}_scan_{scan_page:04}.json");
    let out = dir.join(&filename);
    let canon = crate::lane_guard::canonical_json(&record);
    let rendered = format!("{canon}\n");
    // ADR-0186：轮次槽位写一次。同字节重放幂等不写；不同内容拒绝覆盖并重算哈希。
    if out.exists() {
        let existing =
            fs::read(&out).map_err(|e| AppError::Data(format!("读取已存在轮次 {} 失败: {e}", rel(root, &out))))?;
        if existing == rendered.as_bytes() {
            let mut unchanged = Outcome::new(json!({
                "lane": lane,
                "copy": copy,
                "path": rel(root, &out),
                "image_sha256": image_sha256,
                "output_sha256": record["output_sha256"],
                "written": false,
                "unchanged": true,
            }));
            unchanged.merge(outcome);
            return Ok(unchanged);
        }
        outcome.err(
            "E_ROUNDS_OVERWRITE",
            format!(
                "{}: 轮次槽位已存在且内容不同，拒绝覆盖（须递增 round 号另写；原始轮次不可变）",
                rel(root, &out)
            ),
        );
        insert_data(&mut outcome, "written", json!(false));
        return Ok(outcome);
    }
    fs::create_dir_all(&dir).map_err(|e| AppError::Data(format!("创建 lane 目录失败: {e}")))?;
    crate::util::write_atomic(&out, rendered.as_bytes())
        .map_err(|e| AppError::Data(format!("写 {} 失败: {e}", rel(root, &out))))?;
    let mut result = Outcome::new(json!({
        "lane": lane,
        "copy": copy,
        "path": rel(root, &out),
        "image_sha256": image_sha256,
        "output_sha256": record["output_sha256"],
        "written": true,
    }));
    result.merge(outcome);
    Ok(result)
}

/// 读取字符串字段（缺失或非字符串按空串）。
fn md_str<'a>(value: &'a Value, key: &str) -> &'a str {
    value.get(key).and_then(Value::as_str).unwrap_or("")
}

/// 读取块的行数组（非字符串元素忽略）。
fn md_lines(block: &Value) -> Vec<String> {
    block
        .get("lines")
        .and_then(Value::as_array)
        .map(|arr| arr.iter().filter_map(|v| v.as_str().map(str::to_string)).collect())
        .unwrap_or_default()
}

/// 读取块的整段文本（缺 `text` 时回退 `lines` 拼接）。
fn md_text(block: &Value) -> String {
    match block.get("text").and_then(Value::as_str) {
        Some(s) => s.to_string(),
        None => md_lines(block).join("\n"),
    }
}

/// 单轮记录渲染为 Markdown（ADR-0153 投影；与 V1.1 既有 33 份 `md-draft` 同格式）。
///
/// 仅机械投影：`heading`→`## `、`body`→原文、`quote`→`> `、`margin`→`**…**`、`list`→`* `、
/// `footnote`→`[^key]: `（`key` 取 `layout.footnotes[i].key`，耗尽时回退 `fn<printed>-x<n>`），
/// 其余 kind（`table`／`caption` 等）按块 `text` 兜底；块间空行、文末单换行。
fn render_round_markdown(rec: &Value, batch_override: Option<&str>, src: &str) -> Result<String, AppError> {
    let scan_page = rec
        .get("scan_page")
        .and_then(Value::as_u64)
        .ok_or_else(|| AppError::Data(format!("E_ROUNDS_MD_FIELD: {src} 缺 scan_page")))?;
    let round = rec
        .get("round")
        .and_then(Value::as_u64)
        .ok_or_else(|| AppError::Data(format!("E_ROUNDS_MD_FIELD: {src} 缺 round")))?;
    let printed = match rec.get("printed_page") {
        Some(Value::String(s)) => s.clone(),
        Some(Value::Number(n)) => n.to_string(),
        _ => String::new(),
    };
    let copy = md_str(rec, "copy_id");
    let status = md_str(rec, "status");
    let model = md_str(rec, "model");
    let batch = batch_override
        .filter(|b| !b.is_empty())
        .or_else(|| rec.get("batch").and_then(Value::as_str).filter(|b| !b.is_empty()));
    let mut out: Vec<String> = Vec::new();
    out.push(format!("# Scan {scan_page} · printed {printed} · round {round:02}"));
    out.push(String::new());
    let mut meta = format!("copy {copy}");
    if let Some(b) = batch {
        meta.push_str(&format!(" | batch {b}"));
    }
    meta.push_str(&format!(" | status {status} | model {model}"));
    out.push(format!("<!-- {meta} -->"));
    out.push(String::new());
    let blocks = rec
        .get("blocks")
        .and_then(Value::as_array)
        .ok_or_else(|| AppError::Data(format!("E_ROUNDS_MD_FIELD: {src} 缺 blocks 数组")))?;
    let fn_keys: Vec<String> = rec
        .get("layout")
        .and_then(|l| l.get("footnotes"))
        .and_then(Value::as_array)
        .map(|arr| {
            arr.iter()
                .filter_map(|f| f.get("key").and_then(Value::as_str).map(str::to_string))
                .collect()
        })
        .unwrap_or_default();
    let mut fn_idx = 0usize;
    for block in blocks {
        match block.get("kind").and_then(Value::as_str).unwrap_or("") {
            "heading" => {
                out.push(format!("## {}", md_lines(block).join(" ").trim()));
                out.push(String::new());
            }
            "quote" => {
                for ln in md_lines(block) {
                    out.push(format!("> {ln}"));
                }
                out.push(String::new());
            }
            "margin" => {
                out.push(format!("**{}**", md_lines(block).join(" ").trim()));
                out.push(String::new());
            }
            "list" => {
                for ln in md_lines(block) {
                    out.push(format!("* {}", ln.trim()));
                }
                out.push(String::new());
            }
            "footnote" => {
                let key = fn_keys
                    .get(fn_idx)
                    .cloned()
                    .unwrap_or_else(|| format!("fn{printed}-x{}", fn_idx + 1));
                fn_idx += 1;
                out.push(format!("[^{key}]: {}", md_lines(block).join(" ").trim()));
                out.push(String::new());
            }
            _ => {
                out.push(md_text(block));
                out.push(String::new());
            }
        }
    }
    while out.last().is_some_and(|s| s.is_empty()) {
        out.pop();
    }
    Ok(format!("{}\n", out.join("\n")))
}

/// `rounds markdown`：逐轮记录导出 Markdown 草稿（ADR-0153／ADR-0189）。
///
/// 落点 `<out>/<copy_id>/r<RR>/<scan:%04d>.md`；同内容不重写（幂等）；`--check` 只读比对，
/// 缺失或内容不同报 `E_ROUNDS_MD_DRIFT` 且不写盘。工具只做机械投影、不改记录、不辨字。
fn markdown_cmd(
    paths: &[PathBuf],
    out_dir: &Path,
    batch: Option<&str>,
    check: bool,
    root: &Path,
) -> Result<Outcome, AppError> {
    let files = collect_json(paths, root)?;
    if files.is_empty() {
        return Err(AppError::Missing("rounds markdown: 未找到轮次 JSON".to_string()));
    }
    let mut written = 0usize;
    let mut unchanged = 0usize;
    let mut drift: Vec<String> = Vec::new();
    let mut outputs: Vec<String> = Vec::new();
    for path in &files {
        let src = rel(root, path);
        let text = read_text(path, &src)?;
        let value: Value = serde_json::from_str(&text).map_err(|e| AppError::Data(format!("{src} 非法 JSON: {e}")))?;
        let rendered = render_round_markdown(&value, batch, &src)?;
        let copy = md_str(&value, "copy_id");
        let scan = value.get("scan_page").and_then(Value::as_u64).unwrap_or(0);
        let round = value.get("round").and_then(Value::as_u64).unwrap_or(0);
        if copy.is_empty() || scan == 0 || round == 0 {
            return Err(AppError::Data(format!(
                "E_ROUNDS_MD_FIELD: {src} 缺 copy_id／scan_page／round"
            )));
        }
        let dest = out_dir
            .join(copy)
            .join(format!("r{round:02}"))
            .join(format!("{scan:04}.md"));
        let dest_rel = rel(root, &dest);
        let same = fs::read(&dest).map(|b| b == rendered.as_bytes()).unwrap_or(false);
        if check {
            if same {
                unchanged += 1;
            } else {
                drift.push(dest_rel.clone());
            }
        } else if same {
            unchanged += 1;
        } else {
            if let Some(parent) = dest.parent() {
                fs::create_dir_all(parent)
                    .map_err(|e| AppError::Data(format!("创建 {} 失败: {e}", rel(root, parent))))?;
            }
            crate::util::write_atomic(&dest, rendered.as_bytes())
                .map_err(|e| AppError::Data(format!("写 {dest_rel} 失败: {e}")))?;
            written += 1;
        }
        outputs.push(dest_rel);
    }
    let mut outcome = Outcome::new(json!({
        "files": files.len(),
        "written": written,
        "unchanged": unchanged,
        "check": check,
        "drift": drift.clone(),
        "outputs": outputs,
    }));
    for d in &drift {
        outcome.err(
            "E_ROUNDS_MD_DRIFT",
            format!("{d}: 现有 Markdown 草稿缺失或与逐轮记录投影不一致"),
        );
    }
    Ok(outcome)
}

/// 从草稿 HTML 注释提取 `batch` 标签（`<!-- copy X | batch Y | status … -->`）。
///
/// 仅用于 `check md-draft`：现行 V1.2 记录无 `batch` 字段，草稿的批次标签由生成时命令行给出；
/// 核对时以既有草稿标签回填，避免「记录无 batch → 草稿无 batch」的误判。记录自带 `batch` 时
/// 一律以记录为准，不读草稿。
fn md_batch_from_comment(text: &[u8]) -> Option<String> {
    let s = std::str::from_utf8(text).ok()?;
    let line = s.lines().find(|l| l.starts_with("<!-- copy "))?;
    let body = line.strip_prefix("<!-- ")?.strip_suffix(" -->")?;
    for part in body.split(" | ") {
        if let Some(rest) = part.strip_prefix("batch ") {
            let batch = rest.trim();
            if !batch.is_empty() {
                return Some(batch.to_string());
            }
        }
    }
    None
}

/// `check md-draft`：核对已建逐轮 Markdown 投影与轮次记录一致（ADR-0191）。
///
/// 仅对存在 `baseline/transcription/vol<N>/md-draft/en/_rounds/<copy>/` 的副本做严格核对：
/// 每个轮次记录须有对应草稿，且草稿与记录投影逐字节一致（记录自带 `batch` 时以记录为准；
/// 无 `batch` 时取既有草稿注释中的标签回填）。有轮次但未建投影目录的副本记
/// `W_MD_DRAFT_ABSENT`（不阻断，覆盖试验性副本）；`_sources/` 缺失（干净克隆／CI）时记
/// `W_MD_DRAFT_NO_SOURCES` 并以 0 文件通过。
pub fn check_md_draft(root: &Path) -> Result<Outcome, AppError> {
    let copies = crate::lane_guard::registered_copies(root)?;
    let ocr_root = root.join("_sources/ocr");
    let mut copy_dirs: Vec<PathBuf> = Vec::new();
    if let Ok(entries) = fs::read_dir(&ocr_root) {
        for entry in entries.flatten() {
            let dir = entry.path();
            if dir.is_dir() && dir.join("rounds").is_dir() {
                copy_dirs.push(dir);
            }
        }
    }
    copy_dirs.sort();
    let mut outcome = Outcome::new(json!({}));
    if copy_dirs.is_empty() {
        outcome.warn(
            "W_MD_DRAFT_NO_SOURCES",
            format!(
                "{} 无轮次目录（干净克隆或未拉取底本），跳过投影核对",
                rel(root, &ocr_root)
            ),
        );
        outcome.data = json!({
            "copies_checked": 0,
            "copies_skipped": 0,
            "records": 0,
            "matched": 0,
            "missing": 0,
            "drift": 0,
        });
        return Ok(outcome);
    }
    let mut copies_checked = 0usize;
    let mut copies_skipped = 0usize;
    let mut records = 0usize;
    let mut matched = 0usize;
    let mut missing = 0usize;
    let mut drift = 0usize;
    for copy_dir in &copy_dirs {
        let copy = copy_dir.file_name().and_then(|s| s.to_str()).unwrap_or("");
        let Some(&volume) = copies.get(copy) else {
            copies_skipped += 1;
            outcome.warn(
                "W_MD_DRAFT_UNREGISTERED",
                format!("{copy}: 不在 58 本登记内，跳过投影核对"),
            );
            continue;
        };
        let draft_root = root
            .join(format!("baseline/transcription/vol{volume}/md-draft/en/_rounds"))
            .join(copy);
        if !draft_root.is_dir() {
            copies_skipped += 1;
            outcome.warn(
                "W_MD_DRAFT_ABSENT",
                format!("{copy}: 有轮次但未建投影目录（{}），跳过", rel(root, &draft_root)),
            );
            continue;
        }
        copies_checked += 1;
        let rounds_dir = copy_dir.join("rounds");
        let files = collect_json(std::slice::from_ref(&rounds_dir), root)?;
        for path in &files {
            records += 1;
            let src = rel(root, path);
            let text = read_text(path, &src)?;
            let value: Value =
                serde_json::from_str(&text).map_err(|e| AppError::Data(format!("{src} 非法 JSON: {e}")))?;
            let round = value.get("round").and_then(Value::as_u64).unwrap_or(0);
            let scan = value.get("scan_page").and_then(Value::as_u64).unwrap_or(0);
            if round == 0 || scan == 0 {
                return Err(AppError::Data(format!("E_MD_DRAFT_FIELD: {src} 缺 round／scan_page")));
            }
            let dest = draft_root.join(format!("r{round:02}")).join(format!("{scan:04}.md"));
            let dest_rel = rel(root, &dest);
            let existing = fs::read(&dest).ok();
            let inferred = existing.as_deref().and_then(md_batch_from_comment);
            let has_batch = value
                .get("batch")
                .and_then(Value::as_str)
                .is_some_and(|b| !b.is_empty());
            let batch = if has_batch { None } else { inferred.as_deref() };
            let expected = render_round_markdown(&value, batch, &src)?;
            match existing {
                None => {
                    missing += 1;
                    outcome.err("E_MD_DRAFT_MISSING", format!("{dest_rel}: 缺对应 Markdown 草稿"));
                }
                Some(bytes) if bytes != expected.as_bytes() => {
                    drift += 1;
                    outcome.err("E_MD_DRAFT_DRIFT", format!("{dest_rel}: 与逐轮记录投影不一致"));
                }
                Some(_) => matched += 1,
            }
        }
    }
    outcome.data = json!({
        "copies_checked": copies_checked,
        "copies_skipped": copies_skipped,
        "records": records,
        "matched": matched,
        "missing": missing,
        "drift": drift,
    });
    Ok(outcome)
}

/// 分隔符级差异（字素与空白不敏感以外的原始字符比较）。
#[derive(Debug, Default, PartialEq, Eq)]
struct TextDiff {
    wording: usize,
    punctuation: usize,
    whitespace: usize,
    total: usize,
}

/// 比较前的归一（ADR-0169）：NFC ＋ **跨行断词**归并。
///
/// 跨行断词的形态是「连字符 + 空白（含换行）」，如 `astro-\nlogical`、`de- stroyed.`。
/// 归并做法是吃掉连字符后的空白，使两侧相邻（连字符保留，故与「无断词拼写」仍不等）。
///
/// **合并行断词**（`astro-logical`，连字符紧接字母）**不**归并：实测该批出现 67 个
/// 「连字符紧接字母」词，其中 `Tigris-Euphrates`（真复合河名）、`Pseudo-Callis`
/// （实为 `Pseudo-Callisthenes` 的断词）二者无法用字符串规则区分——
/// 前者处理错了会拆掉真实专名，后者不处理则保留断词残迹。判定需回原书行，
/// 故统一交由裁定，比较器不承担。
fn normalize_compare(text: &str) -> String {
    let nfc: String = text.nfc().collect();
    let mut out = String::with_capacity(nfc.len());
    let mut chars = nfc.chars().peekable();
    while let Some(ch) = chars.next() {
        out.push(ch);
        // 连字符后跟空白（含换行）→ 跨行断词：吃掉空白，令两侧相邻。
        if ch == '-' && chars.peek().is_some_and(|c| c.is_whitespace()) {
            while chars.peek().is_some_and(|c| c.is_whitespace()) {
                chars.next();
            }
        }
    }
    fold_space_before_superscript(&fold_apostrophes(&out))
}

/// 归一单引号／撇号字形（ADR-0169 追加，2026-12-30）。
///
/// 印本用直撇（`Ti'i`、`man's`），各轮时而录作弯撇（`Ti’i`、`man’s`）。直／弯属字形
/// 观测差，不改变词形与检索结果（Unicode 等价折叠即按此处理），故比较层统一折为直撇
/// U+0027；原始记录仍逐页照录（不改数据）。
///
/// **不**折叠成对的中文引号（`“”‘’` 作为引号出现时），只折叠作为撇号出现的 U+2019
/// ——判定依据：U+2019 前后均为字母或位于字母与字母之间（`Ti’i`／`man’s`／`students’`）。
fn fold_apostrophes(text: &str) -> String {
    let chars: Vec<char> = text.chars().collect();
    let mut out = String::with_capacity(text.len());
    for (i, &ch) in chars.iter().enumerate() {
        if ch == '\u{2019}' {
            let prev_alpha = i > 0 && chars[i - 1].is_alphanumeric();
            let next_alpha = i + 1 < chars.len() && chars[i + 1].is_alphanumeric();
            if prev_alpha && next_alpha {
                out.push('\'');
                continue;
            }
        }
        out.push(ch);
    }
    out
}

/// 去掉**上标数字前**的空白（ADR-0169 追加，2026-12-30）。
///
/// 印本自身形态不一致：p.14 正文作 `magic.¹`（紧接），p.15 正文作 `zation ¹`（一空格），
/// 脚注区印本作 `¹Budge`／`²Lippmann`（紧接）。三者差别只在**上标与其宿主词之间**，
/// 属排版观测差而非文字异读。故比较层只折叠「宿主 + 空格 + 上标」这一处，
/// **不动上标之后的空白**（`¹ Budge` 里 `Budge` 是新词，空格须保留）。
/// 原始记录仍逐页照录，不改数据。
fn fold_space_before_superscript(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut pending_space = false;
    for ch in text.chars() {
        if ch == ' ' {
            pending_space = true;
            continue;
        }
        if is_superscript_digit(ch) {
            pending_space = false; // 上标前的空白丢弃
        } else {
            if pending_space {
                out.push(' ');
            }
            pending_space = false;
        }
        out.push(ch);
    }
    if pending_space {
        out.push(' ');
    }
    out
}

/// Unicode 上标数字：U+2070–U+2079，另加 Latin-1 的 `²`(U+00B2)、`³`(U+00B3)、`¹`(U+00B9)。
///
/// 印本与各轮实际混用两套码位：`¹²³` 常作 U+00B9／00B2／00B3，其后缀 `⁴…⁹` 作 U+2074…；
/// 判上标只按字形，不按码位分区。
fn is_superscript_digit(ch: char) -> bool {
    ('\u{2070}'..='\u{2079}').contains(&ch) || matches!(ch, '\u{00B9}' | '\u{00B2}' | '\u{00B3}')
}

fn is_punct(c: char) -> bool {
    c.is_ascii_punctuation() || "“”‘’—–…·".contains(c)
}

/// 词级差异比较（ADR-0169 修订 `text_diff`）。
///
/// 原实现按**行下标**逐行配对，而各轮独立直读对「何处折行」本无共识：
/// 行数／行宽一旦不同，后续所有行整体错位，`wording` 会数出几十处伪差异
/// （实测 scan 64 三轮仅 2 处真实拼写差，原算法报 48）。
///
/// 现算法：先按已批口径归一（NFC＋断词空白），再**按词切分**做最长公共子序列，
/// 对每个差异段按字符判定其性质——纯空白计 `whitespace`、纯标点计 `punctuation`、
/// 其余计 `wording`。折行位置因此完全不参与比较，只比较文字本身。
fn text_diff(left: &str, right: &str) -> TextDiff {
    let a = normalize_compare(left);
    let b = normalize_compare(right);
    let mut diff = TextDiff::default();
    if a == b {
        return diff;
    }
    let wa: Vec<&str> = a.split_whitespace().collect();
    let wb: Vec<&str> = b.split_whitespace().collect();
    if wa == wb {
        // 词序列完全相同，差异只在空白形态。
        diff.whitespace = 1;
        diff.total = 1;
        return diff;
    }
    let ops = similar_ops(&wa, &wb);
    for (kind, a_range, b_range) in ops {
        if kind == OpKind::Equal {
            continue;
        }
        let seg_a: Vec<char> = wa[a_range.clone()].join(" ").chars().collect();
        let seg_b: Vec<char> = wb[b_range.clone()].join(" ").chars().collect();
        classify_segment(&seg_a, &seg_b, &mut diff);
    }
    diff.total = diff.wording + diff.punctuation + diff.whitespace;
    diff
}

/// 归一后的词序列差异段类别。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum OpKind {
    /// 两侧相同。
    Equal,
    /// 两侧不同（替换／删除／插入）。
    Change,
}

/// 计算两词序列的差异段（`(类别, a 区间, b 区间)`）。
///
/// 标准 LCS 回溯；页级词数 ~400，O(n·m) 完全可接受，且结果确定。
fn similar_ops(a: &[&str], b: &[&str]) -> Vec<(OpKind, std::ops::Range<usize>, std::ops::Range<usize>)> {
    let n = a.len();
    let m = b.len();
    // dp[i][j] = a[i..] 与 b[j..] 的最长公共子序列长度
    let mut dp = vec![vec![0u32; m + 1]; n + 1];
    for i in (0..n).rev() {
        for j in (0..m).rev() {
            dp[i][j] = if a[i] == b[j] {
                dp[i + 1][j + 1] + 1
            } else {
                dp[i + 1][j].max(dp[i][j + 1])
            };
        }
    }
    let mut ops = Vec::new();
    let (mut i, mut j) = (0usize, 0usize);
    while i < n || j < m {
        if i < n && j < m && a[i] == b[j] {
            let (si, sj) = (i, j);
            while i < n && j < m && a[i] == b[j] {
                i += 1;
                j += 1;
            }
            ops.push((OpKind::Equal, si..i, sj..j));
            continue;
        }
        // 不等：取一个 Change 段，直到回到 LCS 主干
        let (si, sj) = (i, j);
        while i < n || j < m {
            if i < n && j < m && a[i] == b[j] {
                break;
            }
            if j == m || (i < n && dp[i + 1][j] >= dp[i][j + 1]) {
                i += 1;
            } else {
                j += 1;
            }
            if i == n && j == m {
                break;
            }
        }
        ops.push((OpKind::Change, si..i, sj..j));
    }
    ops
}

/// 给一对差异段定性：只差空白 → `whitespace`；只差标点 → `punctuation`；其余 → `wording`。
///
/// 「只差标点」含两情形：两侧本身都是纯标点；或去掉标点后文字完全相同（如 `magic` ↔ `magic,`）。
fn classify_segment(seg_a: &[char], seg_b: &[char], diff: &mut TextDiff) {
    let only_space = |chars: &[char]| chars.iter().all(|c| c.is_whitespace());
    let only_punct = |chars: &[char]| chars.iter().all(|c| is_punct(*c));
    if only_space(seg_a) && only_space(seg_b) {
        diff.whitespace += 1;
    } else if (only_punct(seg_a) && only_punct(seg_b)) || punct_only_change(seg_a, seg_b) {
        diff.punctuation += 1;
    } else {
        diff.wording += 1;
    }
}

/// 两段文字是否**只**在标点上不同（去掉标点后完全相同）。
fn punct_only_change(a: &[char], b: &[char]) -> bool {
    let strip = |chars: &[char]| -> String {
        chars
            .iter()
            .copied()
            .filter(|c| !is_punct(*c) && !c.is_whitespace())
            .collect()
    };
    strip(a) == strip(b)
}

/// 一轮记录按块类别分桶后的比较素材（ADR-0169）。
struct Buckets {
    /// 正文／标题／引文／等按出现顺序拼接的流（块序有意义）。
    flow: String,
    /// 页边小标题（无序**多重集**，保留重复条数）。
    margins: BTreeMap<String, usize>,
    /// 脚注（无序**多重集**，保留重复条数）。
    footnotes: BTreeMap<String, usize>,
}

/// 多重集增删：零计数即移除，避免留下 `count: 0` 的空条目。
fn bump(map: &mut BTreeMap<String, usize>, key: &str, delta: isize) {
    let next = map.get(key).copied().unwrap_or(0).saturating_add_signed(delta);
    if next == 0 {
        map.remove(key);
    } else {
        map.insert(key.to_string(), next);
    }
}

/// 多重集**双向**差：返回（只在前者出现的内容及条数，只在后者出现的内容及条数）。
///
/// ADR-0169 事故根因即此处：原实现只做 `other.difference(&base)` **单向**差集，
/// 并把 `BTreeSet` 当集合用（同类块重复条数被去重吞掉），于是「基准轮有、其余轮都漏掉」
/// 的页边提要／脚注／重复脚注三条路径全部漏报，`consensus` 判真。
/// 现改为按条计数的对称差：两侧各自缺失都必须报出，重复条数不等也必须报出。
fn multiset_sym_diff(a: &BTreeMap<String, usize>, b: &BTreeMap<String, usize>) -> (usize, usize) {
    let mut only_a = 0usize;
    let mut only_b = 0usize;
    for (key, count_a) in a {
        let count_b = b.get(key).copied().unwrap_or(0);
        if count_a > &count_b {
            only_a += count_a - count_b;
        }
    }
    for (key, count_b) in b {
        let count_a = a.get(key).copied().unwrap_or(0);
        if count_b > &count_a {
            only_b += count_b - count_a;
        }
    }
    (only_a, only_b)
}

/// 把一轮记录分桶，供 `compare_page` 分别比较。
///
/// 页边小标题与脚注在页内的**位置**属版式观测差（各轮常放在段前／段后不同处），
/// 故按集合比较；正文类按顺序比较。入桶前统一过 [`normalize_compare`]（NFC＋跨行断词归并），
/// 并对**页边／脚注**额外折叠内部空白（ADR-0169 追加）：
/// 这两类块在页内的折行位置同样是观测差（实测 scan 63 脚注 ³ 在不同轮次分别写作
/// `pp. 301-2.  On liver…`（单行双空格）与 `pp. 301-2. On liver…`（换行）），
/// 若只归一断词而留换行，集合比较仍判不等。正文流保留换行（供分词，不影响词级比较）。
fn bucket_text(round: &Round) -> Buckets {
    let mut flow = String::new();
    let mut margins = BTreeMap::new();
    let mut footnotes = BTreeMap::new();
    for block in &round.blocks {
        let text = block.get("text").and_then(Value::as_str).unwrap_or("");
        let norm = collapse_ws(&normalize_compare(text));
        match block.get("kind").and_then(Value::as_str).unwrap_or("body") {
            "margin" => bump(&mut margins, &norm, 1),
            "footnote" => bump(&mut footnotes, &norm, 1),
            _ => {
                if !flow.is_empty() {
                    flow.push('\n');
                }
                flow.push_str(text);
            }
        }
    }
    Buckets {
        flow,
        margins,
        footnotes,
    }
}

/// 把连续空白（含换行）折叠为单个空格，并去掉首尾空白。
fn collapse_ws(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// 版式签名（ADR-0169 修订）：只取**必然应有共识**的三个结构量。
///
/// 原实现把 `blocks` 的 kind 序列也拼进签名，导致各轮块切分／顺序不同就判 `layout` 差异——
/// 而块切分粒度（同一段是否被拆成两块、页边块放段前还是段后）属版式观测差，
/// 不是版式事实的异读。块内容已由 [`bucket_text`] 分桶比较（正文按序、页边与脚注按集合），
/// 故此处不再重复计 kinds。
fn layout_signature(round: &Round) -> String {
    let obj = round.layout.as_object();
    let head = obj
        .and_then(|o| o.get("running_head"))
        .and_then(Value::as_object)
        .map(|o| {
            ["left", "center", "right"]
                .iter()
                .map(|k| o.get(*k).and_then(Value::as_str).unwrap_or(""))
                .collect::<Vec<_>>()
                .join("|")
        })
        .unwrap_or_default();
    let columns = obj.and_then(|o| o.get("columns")).and_then(Value::as_u64).unwrap_or(0);
    let fncols = obj
        .and_then(|o| o.get("footnote_columns"))
        .and_then(Value::as_u64)
        .unwrap_or(0);
    let page_no = obj
        .and_then(|o| o.get("page_number"))
        .and_then(Value::as_str)
        .unwrap_or("");
    format!("{head}#{columns}#{fncols}#{page_no}")
}

fn round_has_uncertainty(round: &Round) -> bool {
    round.text.contains("[unclear]") || round.text.contains("[?]")
}

fn compare_page(rounds: &[Round]) -> Value {
    let mut sorted: Vec<&Round> = rounds.iter().collect();
    sorted.sort_by_key(|r| r.round);
    let ok: Vec<&Round> = sorted.iter().copied().filter(|r| r.status == "ok").collect();
    let unreadable = sorted.iter().filter(|r| r.status == "unreadable").count();
    let first = sorted.first();
    let (volume, copy_id, scan_page, printed_page) = first.map_or((0, String::new(), 0, String::new()), |r| {
        (r.volume, r.copy_id.clone(), r.scan_page, r.printed_page.clone())
    });

    let mut differences: Vec<Value> = Vec::new();
    let mut diff_counts: BTreeMap<&'static str, usize> = BTreeMap::new();
    let mut has_structure_diff = false;
    let mut has_language_diff = false;
    let has_uncertain = ok.iter().any(|r| round_has_uncertainty(r));
    if let Some(base) = ok.first() {
        let base_layout = layout_signature(base);
        let base_langs: BTreeSet<String> = base.languages.iter().cloned().collect();
        let base_scripts: BTreeSet<String> = base.scripts.iter().cloned().collect();
        for other in ok.iter().skip(1) {
            let layout_diff = layout_signature(other) != base_layout;
            if layout_diff {
                has_structure_diff = true;
                diff_counts.insert("layout", diff_counts.get("layout").copied().unwrap_or(0) + 1);
            }
            let langs: BTreeSet<String> = other.languages.iter().cloned().collect();
            let scripts: BTreeSet<String> = other.scripts.iter().cloned().collect();
            if langs != base_langs || scripts != base_scripts {
                has_language_diff = true;
                diff_counts.insert("language", diff_counts.get("language").copied().unwrap_or(0) + 1);
            }
            // 正文按流水比较；页边小标题与脚注按**多重集**比较（ADR-0169）：
            // 各轮对这些块在页内的先后位置本无共识（`margin` 常被放到段前／段后），
            // 位置差属版式观测差，不是文字异读；其文字有无缺失或重复条数不等必须被抓到。
            let base_b = bucket_text(base);
            let other_b = bucket_text(other);
            let td = text_diff(&base_b.flow, &other_b.flow);
            // 页边与脚注：**双向**对称差，两侧各自缺失的条目都按条计（ADR-0169 事故修复）。
            let (margin_only_base, margin_only_other) = multiset_sym_diff(&base_b.margins, &other_b.margins);
            let (footnote_only_base, footnote_only_other) = multiset_sym_diff(&base_b.footnotes, &other_b.footnotes);
            let margin_missing = margin_only_base + margin_only_other;
            let footnote_missing = footnote_only_base + footnote_only_other;
            let total_wording = td.wording + margin_missing + footnote_missing;
            // ADR-0169 决策 4：`whitespace`（含断词归并后仍存的空白差）不计为实质差异，
            // 只统计进 `diff_counts` 供人工查看，不产生 `differences`、不阻断共识。
            let substantive = total_wording + td.punctuation;
            if td.whitespace > 0 {
                diff_counts.insert(
                    "layout",
                    diff_counts.get("layout").copied().unwrap_or(0) + td.whitespace,
                );
            }
            // 原始层计数：不论是否进入 `differences`，各类按条数累加，供人工与审计复算。
            for (key, value) in [
                ("wording", td.wording),
                ("punctuation", td.punctuation),
                ("margin", margin_missing),
                ("footnote", footnote_missing),
            ] {
                if value > 0 {
                    diff_counts.insert(key, diff_counts.get(key).copied().unwrap_or(0) + value);
                }
            }
            if substantive > 0 {
                differences.push(json!({
                    "a": base.round,
                    "b": other.round,
                    "wording": total_wording,
                    "punctuation": td.punctuation,
                    "whitespace": td.whitespace,
                    "layout": layout_diff,
                    "languages": langs != base_langs || scripts != base_scripts,
                    "margin": margin_missing,
                    "footnote": footnote_missing,
                }));
            } else if layout_diff || langs != base_langs || scripts != base_scripts {
                differences.push(json!({
                    "a": base.round,
                    "b": other.round,
                    "wording": 0,
                    "punctuation": 0,
                    "whitespace": td.whitespace,
                    "layout": layout_diff,
                    "languages": langs != base_langs || scripts != base_scripts,
                    "margin": 0,
                    "footnote": 0,
                }));
            }
        }
    }
    let consensus = ok.len() >= MIN_ROUNDS && differences.is_empty() && !has_uncertain;
    let needs_extra =
        ok.len() < MIN_ROUNDS || !differences.is_empty() || has_uncertain || has_structure_diff || has_language_diff;
    let status = if consensus {
        "consensus"
    } else if ok.len() < MIN_ROUNDS {
        "insufficient_rounds"
    } else {
        "needs_extra_round"
    };
    let rounds_meta: Vec<Value> = sorted
        .iter()
        .map(|r| {
            json!({
                "round": r.round,
                "status": r.status,
                "path": r.path,
                "languages": r.languages,
                "scripts": r.scripts,
                "layout": layout_signature(r),
                "text_nfc_sha256": sha256_hex(&normalize_compare(&r.text)),
            })
        })
        .collect();
    let mut counts = Map::new();
    for (k, v) in &diff_counts {
        counts.insert((*k).to_string(), json!(v));
    }
    json!({
        "copy_id": copy_id,
        "volume": volume,
        "scan_page": scan_page,
        "printed_page": printed_page,
        "rounds_total": sorted.len(),
        "rounds_ok": ok.len(),
        "rounds_unreadable": unreadable,
        "min_rounds": MIN_ROUNDS,
        "consensus": consensus,
        "needs_extra_round": needs_extra,
        "status": status,
        "uncertain_markers": has_uncertain,
        "structure_diff": has_structure_diff,
        "language_diff": has_language_diff,
        "differences": differences,
        "diff_counts": Value::Object(counts),
        "rounds": rounds_meta,
    })
}

fn sha256_hex(text: &str) -> String {
    use sha2::{Digest, Sha256};
    let mut hasher = Sha256::new();
    hasher.update(text.as_bytes());
    let digest = hasher.finalize();
    digest.iter().map(|byte| format!("{byte:02x}")).collect()
}

fn compare_cmd(paths: &[PathBuf], out: &Path, root: &Path) -> Result<Outcome, AppError> {
    let files = collect_json(paths, root)?;
    if files.is_empty() {
        return Err(AppError::Missing("未找到轮次 JSON 文件".to_string()));
    }
    let mut outcome = Outcome::new(json!({}));
    let mut groups: BTreeMap<(String, u64), Vec<Round>> = BTreeMap::new();
    for file in &files {
        if let Some(round) = parse_round(file, root, &mut outcome) {
            groups.entry(round.key()).or_default().push(round);
        }
    }
    for rounds in groups.values_mut() {
        let mut deduped = Vec::new();
        let mut seen_round_numbers = BTreeSet::new();
        for round in std::mem::take(rounds) {
            if seen_round_numbers.insert(round.round) {
                deduped.push(round);
            } else {
                outcome.err(
                    "E_ROUNDS_DUP",
                    format!(
                        "同一 copy_id={} scan_page={} 下 round={} 重复（独立轮次须不同轮号）",
                        round.copy_id, round.scan_page, round.round
                    ),
                );
            }
        }
        *rounds = deduped;
    }
    let mut lines: Vec<String> = Vec::new();
    let mut pages = 0usize;
    let mut consensus_pages = 0usize;
    for ((_, _), rounds) in &groups {
        let value = compare_page(rounds);
        if value["consensus"].as_bool().unwrap_or(false) {
            consensus_pages += 1;
        }
        pages += 1;
        lines.push(serde_json::to_string(&value).unwrap_or_else(|_| "{}".to_string()));
    }
    insert_data(&mut outcome, "out", json!(rel(root, out)));
    insert_data(&mut outcome, "pages", json!(pages));
    insert_data(&mut outcome, "consensus_pages", json!(consensus_pages));
    insert_data(&mut outcome, "records", json!(lines.len()));
    if !outcome.is_ok() {
        insert_data(&mut outcome, "written", json!(false));
        return Ok(outcome);
    }
    let mut content = lines.join("\n");
    if !content.is_empty() {
        content.push('\n');
    }
    if let Some(parent) = out.parent()
        && !parent.as_os_str().is_empty()
    {
        fs::create_dir_all(parent).map_err(|err| AppError::Data(format!("创建输出目录失败: {err}")))?;
    }
    crate::util::write_atomic(out, content.as_bytes())
        .map_err(|err| AppError::Data(format!("写 {} 失败: {err}", rel(root, out))))?;
    insert_data(&mut outcome, "written", json!(true));
    insert_data(&mut outcome, "bytes", json!(content.len()));
    Ok(outcome)
}

fn insert_data(outcome: &mut Outcome, key: &str, value: Value) {
    if let Some(map) = outcome.data.as_object_mut() {
        map.insert(key.to_string(), value);
    }
}

fn xml_escape(text: &str) -> String {
    let sanitized: String = text
        .chars()
        .filter(|ch| {
            let value = *ch as u32;
            matches!(ch, '\t' | '\n' | '\r') || value >= 0x20
        })
        .collect();
    sanitized
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&apos;")
}

fn base_direction(lang: &str) -> &'static str {
    let primary = lang.split('-').next().unwrap_or("");
    if matches!(
        primary,
        "ar" | "he" | "fa" | "ur" | "syc" | "arc" | "dv" | "yi" | "ps" | "sd" | "ug" | "ckb" | "ku"
    ) {
        "rtl"
    } else {
        "ltr"
    }
}

/// 生成 ALTO XML 4.4 文本（单页）。
fn alto_xml(round: &Round) -> String {
    let first_lang = round.languages.first().cloned().unwrap_or_else(|| "en".to_string());
    let other: Vec<String> = round.languages.iter().skip(1).cloned().collect();
    let mut kinds_used: BTreeSet<String> = BTreeSet::new();
    for block in &round.blocks {
        if let Some(kind) = block.get("kind").and_then(Value::as_str) {
            kinds_used.insert(kind.to_string());
        }
    }
    // NDNP OCR Profile v1.20 要求 `Page` 必带 `HEIGHT`／`WIDTH`（读取 `layout.page_size`，
    // `{width, height}`，单位为 `MeasurementUnit` 所述像素）；缺此可选字段时不臆造尺寸，
    // 由 `rounds check` 的 `E_ROUNDS_PAGE_SIZE` 报缺，导出只输出已确知的值。
    let (page_width, page_height) = page_size(&round.layout);
    let mut full = String::new();
    full.push_str("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n");
    full.push_str("<alto xmlns=\"http://www.loc.gov/standards/alto/ns-v4#\" SCHEMAVERSION=\"4.4\">\n");
    full.push_str(
        "  <Description>\n    <MeasurementUnit>pixel</MeasurementUnit>\n    <sourceImageInformation>\n      <fileName>",
    );
    full.push_str(&xml_escape(&round.path));
    full.push_str("</fileName>\n    </sourceImageInformation>\n  </Description>\n");
    if !kinds_used.is_empty() {
        full.push_str("  <Tags>\n");
        for kind in &kinds_used {
            full.push_str(&format!(
                "    <OtherTag ID=\"kind_{}\" LABEL=\"{}\"/>\n",
                xml_escape(kind),
                xml_escape(kind)
            ));
        }
        full.push_str("  </Tags>\n");
    }
    full.push_str("  <Layout>\n");
    full.push_str(&format!(
        "    <Page ID=\"page_1\" PHYSICAL_IMG_NR=\"{}\" PRINTED_IMG_NR=\"{}\" LANG=\"{}\"",
        round.scan_page,
        xml_escape(&round.printed_page),
        xml_escape(&first_lang)
    ));
    if let Some(width) = page_width {
        full.push_str(&format!(" WIDTH=\"{width}\""));
    }
    if let Some(height) = page_height {
        full.push_str(&format!(" HEIGHT=\"{height}\""));
    }
    if !other.is_empty() {
        full.push_str(&format!(" OTHERLANGS=\"{}\"", xml_escape(&other.join(" "))));
    }
    full.push_str(">\n      <PrintSpace>\n");
    for (idx, block) in round.blocks.iter().enumerate() {
        let order = block.get("order").and_then(Value::as_u64).unwrap_or((idx + 1) as u64);
        let kind = block.get("kind").and_then(Value::as_str).unwrap_or("body");
        let lang = block.get("lang").and_then(Value::as_str).unwrap_or(&first_lang);
        let lines = block
            .get("lines")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();
        // 块与行的几何属性（HPOS／VPOS／WIDTH／HEIGHT）在 ALTO 4.4 均为 optional；
        // 记录里带 `bbox: [x, y, w, h]` 时按 HPOS/VPOS/WIDTH/HEIGHT 输出，无则省略不臆造。
        let block_bbox = block
            .get("bbox")
            .and_then(Value::as_array)
            .and_then(|values| bbox_of(values));
        full.push_str(&format!(
            "        <TextBlock ID=\"block_{order}\" LANG=\"{}\" BASEDIRECTION=\"{}\" TAGREFS=\"kind_{}\"",
            xml_escape(lang),
            base_direction(lang),
            xml_escape(kind)
        ));
        push_bbox(&mut full, block_bbox);
        full.push_str(">\n");
        for (line_idx, line) in lines.iter().enumerate() {
            let content = line.as_str().unwrap_or("");
            let line_bbox = block
                .get("line_bbox")
                .and_then(Value::as_array)
                .and_then(|arr| arr.get(line_idx))
                .and_then(Value::as_array)
                .and_then(|values| bbox_of(values));
            full.push_str(&format!(
                "          <TextLine ID=\"block_{order}_line_{}\" LANG=\"{}\" BASEDIRECTION=\"{}\"",
                line_idx + 1,
                xml_escape(lang),
                base_direction(lang)
            ));
            push_bbox(&mut full, line_bbox);
            full.push_str(">\n");
            full.push_str(&format!(
                "            <String ID=\"block_{order}_line_{}_str_1\" CONTENT=\"{}\" LANG=\"{}\"/>\n",
                line_idx + 1,
                xml_escape(content),
                xml_escape(lang)
            ));
            full.push_str("          </TextLine>\n");
        }
        full.push_str("        </TextBlock>\n");
    }
    full.push_str("      </PrintSpace>\n    </Page>\n  </Layout>\n</alto>\n");
    full
}

/// 从 `layout.page_size` 取 `(width, height)`；非正数或缺字段视作未登记。
fn page_size(layout: &Value) -> (Option<f64>, Option<f64>) {
    let Some(size) = layout.get("page_size").and_then(Value::as_object) else {
        return (None, None);
    };
    let pick = |key: &str| {
        size.get(key)
            .and_then(Value::as_f64)
            .filter(|value| value.is_finite() && *value > 0.0)
    };
    (pick("width"), pick("height"))
}

/// `[x, y, w, h]` → `(hpos, vpos, width, height)`；长度或数值非法则视为未登记。
fn bbox_of(values: &[Value]) -> Option<(f64, f64, f64, f64)> {
    if values.len() != 4 {
        return None;
    }
    let parsed: Vec<f64> = values.iter().filter_map(Value::as_f64).collect();
    if parsed.len() != 4 || parsed.iter().any(|value| !value.is_finite() || *value < 0.0) {
        return None;
    }
    let (width, height) = (parsed[2], parsed[3]);
    if width <= 0.0 || height <= 0.0 {
        return None;
    }
    Some((parsed[0], parsed[1], width, height))
}

/// 把 `(hpos, vpos, width, height)` 写成 ALTO 几何属性片段（含前导空格）。
fn push_bbox(out: &mut String, bbox: Option<(f64, f64, f64, f64)>) {
    if let Some((hpos, vpos, width, height)) = bbox {
        out.push_str(&format!(
            " HPOS=\"{hpos}\" VPOS=\"{vpos}\" WIDTH=\"{width}\" HEIGHT=\"{height}\""
        ));
    }
}

fn alto_cmd(file: &Path, out: &Path, validate: bool, xsd: Option<PathBuf>, root: &Path) -> Result<Outcome, AppError> {
    let mut outcome = Outcome::new(json!({}));
    let Some(round) = parse_round(file, root, &mut outcome) else {
        insert_data(&mut outcome, "written", json!(false));
        return Ok(outcome);
    };
    insert_data(&mut outcome, "file", json!(rel(root, file)));
    insert_data(&mut outcome, "out", json!(rel(root, out)));
    let xml = alto_xml(&round);
    let xsd_text = match xsd {
        Some(path) => read_text(&path, &rel(root, &path))?,
        None => crate::lane_guard::ALTO_XSD.to_string(),
    };
    if validate {
        if let Err(err) = crate::lane_guard::validate_alto_44(&xml, &xsd_text) {
            outcome.err("E_ROUNDS_ALTO_INVALID", err);
            insert_data(&mut outcome, "written", json!(false));
            return Ok(outcome);
        }
        insert_data(&mut outcome, "xsd_valid", json!(true));
    }
    if let Some(parent) = out.parent()
        && !parent.as_os_str().is_empty()
    {
        fs::create_dir_all(parent).map_err(|err| AppError::Data(format!("创建输出目录失败: {err}")))?;
    }
    crate::util::write_atomic(out, xml.as_bytes())
        .map_err(|err| AppError::Data(format!("写 {} 失败: {err}", rel(root, out))))?;
    insert_data(&mut outcome, "written", json!(true));
    insert_data(&mut outcome, "bytes", json!(xml.len()));
    insert_data(&mut outcome, "blocks", json!(round.blocks.len()));
    Ok(outcome)
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = r#"{
      "volume": 6,
      "copy_id": "vol6_arlima",
      "scan_page": 27,
      "printed_page": "3",
      "round": 1,
      "status": "ok",
      "languages": ["en", "la"],
      "scripts": ["Latn"],
      "layout": {
        "running_head": {"left": "", "center": "", "right": ""},
        "page_number": "",
        "page_number_position": "",
        "columns": 1,
        "margin_headings": [],
        "footnote_columns": 2,
        "notes": ""
      },
      "blocks": [
        {"order": 1, "kind": "heading", "lang": "en", "lines": ["CHAPTER XXXI"], "text": "CHAPTER XXXI"},
        {"order": 2, "kind": "body", "lang": "en", "lines": ["magic"], "text": "magic"}
      ],
      "text": "CHAPTER XXXI\n\nmagic"
    }"#;

    fn sample_round() -> Round {
        let mut outcome = Outcome::new(json!({}));
        let value: Value = serde_json::from_str(SAMPLE).unwrap();
        validate_round(&value, "sample.json", &mut outcome).unwrap()
    }

    #[test]
    fn validates_good_sample_and_rejects_bad_text() {
        let round = sample_round();
        assert_eq!(round.copy_id, "vol6_arlima");
        assert_eq!(round.blocks.len(), 2);
        let mut outcome = Outcome::new(json!({}));
        let mut bad: Value = serde_json::from_str(SAMPLE).unwrap();
        bad["blocks"][0]["text"] = json!("WRONG");
        assert!(validate_round(&bad, "bad.json", &mut outcome).is_none());
        assert!(outcome.errors.iter().any(|e| e.code == "E_ROUNDS_BLOCK_TEXT"));
    }

    #[test]
    fn validates_language_and_script_shapes() {
        assert!(is_language_tag("en"));
        assert!(is_language_tag("la"));
        assert!(is_language_tag("grc-Grek"));
        assert!(!is_language_tag("english"));
        assert!(!is_language_tag("EN"));
        assert!(is_script_code("Latn"));
        assert!(is_script_code("Grek"));
        assert!(!is_script_code("latn"));
        assert!(!is_script_code("Lat"));
    }

    #[test]
    fn text_diff_classifies_punctuation_and_wording() {
        let td = text_diff("magic", "magic,");
        assert_eq!(td.punctuation, 1);
        assert_eq!(td.wording, 0);
        let td = text_diff("magic", "magicke");
        assert_eq!(td.wording, 1);
        let td = text_diff("line one\nline two", "line one  line two");
        assert_eq!(td.whitespace, 1);
    }

    /// ADR-0169 追加：撇号直／弯属字形观测差，比较层归一（不改原始记录）。
    #[test]
    fn normalize_compare_folds_apostrophes() {
        assert_eq!(
            normalize_compare("Ti’i or headaches"),
            normalize_compare("Ti'i or headaches")
        );
        assert_eq!(normalize_compare("a man’s fate"), normalize_compare("a man's fate"));
        assert_eq!(normalize_compare("Ti’i"), "Ti'i");
        // 成对引号中的右单引号前不是字母（作为收引号）时不折叠。
        assert_eq!(normalize_compare("he said ‘quoted’ text"), "he said ‘quoted’ text");
        // 中文右双引号不在折叠范围。
        assert_eq!(normalize_compare("称“魔法”"), "称“魔法”");
    }

    /// ADR-0169 追加：上标前的空白属排版观测差，比较层归一（不改原始记录）。
    #[test]
    fn normalize_compare_folds_space_before_superscript() {
        // 宿主词与上标之间的空白折叠：`magic. ¹` 与 `magic.¹` 等价。
        assert_eq!(
            normalize_compare("magic.¹ Belief"),
            normalize_compare("magic. ¹ Belief")
        );
        assert_eq!(normalize_compare("zation ¹ the"), normalize_compare("zation¹ the"));
        assert_eq!(normalize_compare("magic.¹ Belief"), "magic.¹ Belief");
        // 上标在行首时其后接的是新词，空格必须保留（`¹ Budge` ≠ `¹Budge`）。
        assert_eq!(normalize_compare("¹ Budge, pp. 214-5."), "¹ Budge, pp. 214-5.");
        assert_ne!(normalize_compare("¹ Budge"), normalize_compare("¹Budge"));
        // 非上标处的空格必须保留（否则会把两个词粘成一个）。
        assert_eq!(normalize_compare("magic and"), "magic and");
        assert_ne!(normalize_compare("magic and"), normalize_compare("magicand"));
    }

    #[test]
    fn normalize_compare_merges_hyphenated_line_breaks() {
        // ADR-0169：行末断词只吃空白、保留连字符，跨行与同行两种形态归一。
        assert_eq!(
            normalize_compare("an astro-\nlogical sign"),
            normalize_compare("an astro- logical sign")
        );
        assert_eq!(normalize_compare("de- stroyed."), normalize_compare("de-stroyed."));
        // 保留连字符意味着「有断词」与「无断词」仍不等——这属真实记录形态差，由裁定统一。
        assert_ne!(
            normalize_compare("intro-\nduced"),
            normalize_compare("introduced"),
            "断词残迹不等同于无断词拼写，须由裁定处理"
        );
        // 词内真连字符（后无空白）不受影响。
        assert_eq!(normalize_compare("self-evident"), "self-evident");
        // 不得吞掉断词以外的空白：普通换行保留。
        assert_eq!(normalize_compare("a\nb"), "a\nb");
    }

    #[test]
    fn text_diff_ignores_hyphen_break_position_but_keeps_spelling() {
        // 断词位不同不应计入 wording（ADR-0169）。
        let td = text_diff("an astro-\nlogical sign", "an astro-logical sign");
        assert_eq!(td.wording, 0, "断词位差异不得计为用词差异");
        // 真实拼写差异仍必须被抓到。
        let td = text_diff("marsuti", "marsûti");
        assert_eq!(td.wording, 1, "变音符差异属真实异读，须计入 wording");
        let td = text_diff("sumably", "surnably");
        assert_eq!(td.wording, 1);
    }

    #[test]
    fn collapse_ws_folds_inner_whitespace() {
        // ADR-0169 追加：页边／脚注块在页内的折行位置属观测差，集合比较前折叠空白。
        assert_eq!(collapse_ws("pp. 301-2.  On liver"), "pp. 301-2. On liver");
        assert_eq!(collapse_ws("pp. 301-2.\nOn liver"), "pp. 301-2. On liver");
        assert_eq!(collapse_ws("  a \n\t b  "), "a b");
    }

    /// 造一个「正文 magic + 指定页边／脚注块」的轮次，供假共识回归测试。
    fn round_with_buckets(round: u64, margins: &[&str], footnotes: &[&str]) -> Round {
        let mut base = sample_round();
        base.round = round;
        let mut blocks = vec![
            json!({"order": 1, "kind": "heading", "lang": "en", "lines": ["CHAPTER XXXI"], "text": "CHAPTER XXXI"}),
            json!({"order": 2, "kind": "body", "lang": "en", "lines": ["magic"], "text": "magic"}),
        ];
        let mut text = String::from("CHAPTER XXXI\n\nmagic");
        for (i, m) in margins.iter().enumerate() {
            blocks.push(json!({"order": 3 + i, "kind": "margin", "lang": "en", "lines": [m], "text": m}));
            text.push_str("\n\n");
            text.push_str(m);
        }
        for (i, f) in footnotes.iter().enumerate() {
            blocks.push(json!({
                "order": 3 + margins.len() + i, "kind": "footnote", "lang": "en", "lines": [f], "text": f
            }));
            text.push_str("\n\n");
            text.push_str(f);
        }
        base.blocks = blocks;
        base.text = text;
        base
    }

    /// ADR-0169 事故回归 1：基准轮独有脚注、其余轮省略时，**不得**判共识。
    ///
    /// 原实现用 `other.difference(&base)` 单向差集，基准轮多出的条目永不报出，
    /// 三份最小夹具全部返回 `consensus: true`、`differences: []`。
    #[test]
    fn compare_page_detects_footnote_only_in_base_round() {
        let r1 = round_with_buckets(1, &[], &["1 Ibid."]);
        let r2 = round_with_buckets(2, &[], &[]);
        let r3 = round_with_buckets(3, &[], &[]);
        let value = compare_page(&[r1, r2, r3]);
        assert_eq!(value["consensus"], false, "基准轮独有脚注必须判非共识：{value}");
        assert_eq!(value["status"], "needs_extra_round");
        assert!(value["diff_counts"]["footnote"].as_u64().unwrap_or(0) >= 1);
    }

    /// ADR-0169 事故回归 2：基准轮独有页边小标题时，**不得**判共识。
    #[test]
    fn compare_page_detects_margin_only_in_base_round() {
        let r1 = round_with_buckets(1, &["MARGINAL NOTE"], &[]);
        let r2 = round_with_buckets(2, &[], &[]);
        let r3 = round_with_buckets(3, &[], &[]);
        let value = compare_page(&[r1, r2, r3]);
        assert_eq!(value["consensus"], false, "基准轮独有页边提要必须判非共识：{value}");
        assert!(value["diff_counts"]["margin"].as_u64().unwrap_or(0) >= 1);
    }

    /// ADR-0169 事故回归 3：同为重复脚注，条数不等（两条 vs 一条）时，**不得**判共识。
    ///
    /// 原实现把 `BTreeSet` 当集合用，`2 Idem.` 被去重吞掉，重复条数差漏报。
    #[test]
    fn compare_page_detects_duplicate_footnote_count_mismatch() {
        let r1 = round_with_buckets(1, &[], &["1 Ibid.", "2 Idem."]);
        let r2 = round_with_buckets(2, &[], &["1 Ibid."]);
        let r3 = round_with_buckets(3, &[], &["1 Ibid."]);
        let value = compare_page(&[r1, r2, r3]);
        assert_eq!(value["consensus"], false, "重复脚注条数不等必须判非共识：{value}");
        assert!(value["diff_counts"]["footnote"].as_u64().unwrap_or(0) >= 1);
    }

    /// 多重集对称差：两侧各自缺失都要计数，且按条数而非去重后条目数。
    #[test]
    fn multiset_sym_diff_counts_both_directions_and_duplicates() {
        let mut a = BTreeMap::new();
        bump(&mut a, "x", 2);
        bump(&mut a, "y", 1);
        let mut b = BTreeMap::new();
        bump(&mut b, "x", 1);
        bump(&mut b, "z", 3);
        let (only_a, only_b) = multiset_sym_diff(&a, &b);
        assert_eq!(only_a, 2, "y 一条 + x 多出的一条");
        assert_eq!(only_b, 3, "z 三条");
        // 增删至零即移除，不留 count:0 条目
        bump(&mut a, "y", -1);
        assert!(!a.contains_key("y"));
        assert_eq!(a.len(), 1);
    }

    /// 原始层计数必须保留：`wording` 之外的 `margin`／`footnote` 单独成键。
    #[test]
    fn diff_counts_keep_original_layer_counts() {
        let r1 = round_with_buckets(1, &["Note A"], &["1 Ibid."]);
        let r2 = round_with_buckets(2, &[], &[]);
        let r3 = round_with_buckets(3, &[], &[]);
        let value = compare_page(&[r1, r2, r3]);
        let counts = &value["diff_counts"];
        assert_eq!(counts["margin"], 2, "两条其它轮均缺页边提要（各配一轮）：{counts}");
        assert_eq!(counts["footnote"], 2, "两条其它轮均缺脚注：{counts}");
    }

    #[test]
    fn compare_page_consensus_and_disagreement() {
        let base = sample_round();
        let mut second = base.clone();
        second.round = 2;
        let mut third = base.clone();
        third.round = 3;
        let value = compare_page(&[base.clone(), second, third]);
        assert_eq!(value["consensus"], true);
        assert_eq!(value["status"], "consensus");

        let mut conflict = base.clone();
        conflict.round = 4;
        conflict.text = "CHAPTER XXXI\n\nmagicke".to_string();
        conflict.blocks[1]["text"] = json!("magicke");
        conflict.blocks[1]["lines"] = json!(["magicke"]);
        let value = compare_page(&[base, conflict]);
        assert_eq!(value["consensus"], false);
        assert_eq!(value["status"], "insufficient_rounds");
    }

    #[test]
    fn alto_contains_required_elements() {
        let xml = alto_xml(&sample_round());
        assert!(xml.contains("xmlns=\"http://www.loc.gov/standards/alto/ns-v4#\""));
        assert!(xml.contains("SCHEMAVERSION=\"4.4\""));
        assert!(xml.contains("PHYSICAL_IMG_NR=\"27\""));
        assert!(xml.contains("PRINTED_IMG_NR=\"3\""));
        assert!(xml.contains("LANG=\"en\""));
        assert!(xml.contains("<TextBlock ID=\"block_1\""));
        assert!(xml.contains("<TextLine ID=\"block_1_line_1\""));
        assert!(xml.contains("<String ID=\"block_1_line_1_str_1\" CONTENT=\"CHAPTER XXXI\""));
        assert!(xml.contains("OTHERLANGS=\"la\""));
    }

    /// NDNP 配置档要求 `Page@WIDTH/HEIGHT`：登记了 `layout.page_size` 时必须输出。
    #[test]
    fn alto_emits_page_size_and_block_geometry_when_registered() {
        let mut round = sample_round();
        round.layout["page_size"] = json!({"width": 1700.0, "height": 2500.0});
        round.blocks[1]["bbox"] = json!([100.0, 200.0, 800.0, 400.0]);
        round.blocks[1]["line_bbox"] = json!([[110.0, 210.0, 300.0, 40.0]]);
        let xml = alto_xml(&round);
        assert!(xml.contains(" WIDTH=\"1700\""), "缺 Page@WIDTH：{xml}");
        assert!(xml.contains(" HEIGHT=\"2500\""), "缺 Page@HEIGHT：{xml}");
        assert!(
            xml.contains("HPOS=\"100\" VPOS=\"200\" WIDTH=\"800\" HEIGHT=\"400\""),
            "缺 TextBlock 几何：{xml}"
        );
        assert!(
            xml.contains("HPOS=\"110\" VPOS=\"210\" WIDTH=\"300\" HEIGHT=\"40\""),
            "缺 TextLine 几何：{xml}"
        );
    }

    /// 未登记尺寸时**不得臆造**（省略属性），避免导出伪几何。
    #[test]
    fn alto_omits_geometry_when_not_registered() {
        let xml = alto_xml(&sample_round());
        assert!(!xml.contains(" WIDTH=\""), "未登记尺寸却输出了宽度：{xml}");
        assert!(!xml.contains(" HEIGHT=\""), "未登记尺寸却输出了高度：{xml}");
        assert!(!xml.contains("HPOS="), "未登记 bbox 却输出了 HPOS：{xml}");
    }

    /// 几何字段形状非法时视为未登记，不产出半截属性。
    #[test]
    fn bbox_of_rejects_malformed_values() {
        assert_eq!(
            bbox_of(&[json!(1.0), json!(2.0), json!(3.0), json!(4.0)]),
            Some((1.0, 2.0, 3.0, 4.0))
        );
        assert_eq!(bbox_of(&[json!(1.0), json!(2.0), json!(3.0)]), None, "长度不足");
        assert_eq!(
            bbox_of(&[json!(1.0), json!(2.0), json!(0.0), json!(4.0)]),
            None,
            "宽度非正"
        );
        assert_eq!(
            bbox_of(&[json!(-1.0), json!(2.0), json!(3.0), json!(4.0)]),
            None,
            "负坐标"
        );
        assert_eq!(
            bbox_of(&[json!("a"), json!(2.0), json!(3.0), json!(4.0)]),
            None,
            "非数值"
        );
    }

    #[test]
    fn page_size_requires_positive_finite_numbers() {
        let layout = json!({"page_size": {"width": 1700.0, "height": 2500.0}});
        assert_eq!(page_size(&layout), (Some(1700.0), Some(2500.0)));
        let layout = json!({"page_size": {"width": 0.0, "height": 2500.0}});
        assert_eq!(page_size(&layout), (None, Some(2500.0)));
        let layout = json!({"page_size": {"height": 2500.0}});
        assert_eq!(page_size(&layout), (None, Some(2500.0)));
        assert_eq!(page_size(&json!({})), (None, None));
    }

    #[test]
    fn base_direction_handles_rtl_languages() {
        assert_eq!(base_direction("ar"), "rtl");
        assert_eq!(base_direction("he-Hebr"), "rtl");
        assert_eq!(base_direction("en"), "ltr");
        assert_eq!(base_direction("grc-Grek"), "ltr");
    }

    fn write_round(root: &Path, name: &str, status: &str, body: &str, round: u64) -> PathBuf {
        let mut value: Value = serde_json::from_str(SAMPLE).unwrap();
        value["status"] = json!(status);
        value["round"] = json!(round);
        if body.is_empty() {
            value["text"] = json!("");
            value["blocks"] = json!([]);
        } else {
            value["text"] = json!(format!("CHAPTER XXXI\n\n{body}"));
            value["blocks"][1]["text"] = json!(body);
            value["blocks"][1]["lines"] = json!([body]);
        }
        let path = root.join(name);
        fs::write(&path, value.to_string()).unwrap();
        path
    }

    #[test]
    fn check_and_compare_commands_end_to_end() {
        let root = std::env::temp_dir().join(format!("thorndike-rounds-cmd-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(root.join("rounds")).unwrap();
        fs::create_dir_all(root.join("out")).unwrap();
        write_round(&root, "rounds/a1.json", "ok", "magic", 1);
        write_round(&root, "rounds/a2.json", "ok", "magic", 2);
        write_round(&root, "rounds/a3.json", "ok", "magic", 3);
        write_round(&root, "rounds/a4.json", "unreadable", "", 4);

        let checked = run(
            &RoundsWhat::Check {
                paths: vec![PathBuf::from("rounds")],
                require_r17: false,
                acceptance: None,
            },
            &root,
        )
        .unwrap();
        assert!(checked.is_ok(), "{:?}", checked.errors);
        assert_eq!(checked.data["files"], 4);
        assert_eq!(checked.data["valid"], 4);
        assert_eq!(checked.data["statuses"]["ok"], 3);
        assert_eq!(checked.data["statuses"]["unreadable"], 1);

        let compared = run(
            &RoundsWhat::Compare {
                paths: vec![PathBuf::from("rounds")],
                out: PathBuf::from("out/compare.jsonl"),
            },
            &root,
        )
        .unwrap();
        assert!(compared.is_ok(), "{:?}", compared.errors);
        assert_eq!(compared.data["pages"], 1);
        assert_eq!(compared.data["consensus_pages"], 1);
        assert_eq!(compared.data["written"], true);
        let first = fs::read_to_string(root.join("out/compare.jsonl")).unwrap();
        let compared2 = run(
            &RoundsWhat::Compare {
                paths: vec![PathBuf::from("rounds")],
                out: PathBuf::from("out/compare2.jsonl"),
            },
            &root,
        )
        .unwrap();
        assert!(compared2.is_ok());
        let second = fs::read_to_string(root.join("out/compare2.jsonl")).unwrap();
        assert_eq!(first, second, "比较输出须确定性");

        let alto = run(
            &RoundsWhat::Alto {
                file: PathBuf::from("rounds/a1.json"),
                out: PathBuf::from("out/a1.xml"),
                validate: false,
                xsd: None,
            },
            &root,
        )
        .unwrap();
        assert!(alto.is_ok(), "{:?}", alto.errors);
        let xml = fs::read_to_string(root.join("out/a1.xml")).unwrap();
        assert!(xml.contains("<alto"));
        assert!(xml.contains("PHYSICAL_IMG_NR"));
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn missing_rounds_inputs_fail_closed() {
        let root = std::env::temp_dir().join(format!("thorndike-rounds-missing-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(&root).unwrap();
        let err = run(
            &RoundsWhat::Check {
                paths: vec![PathBuf::from("nope")],
                require_r17: false,
                acceptance: None,
            },
            &root,
        )
        .unwrap_err();
        assert_eq!(err.exit_code(), 2);
        let empty = run(
            &RoundsWhat::Check {
                paths: vec![],
                require_r17: false,
                acceptance: None,
            },
            &root,
        )
        .unwrap_err();
        assert_eq!(empty.exit_code(), 2, "空路径须 fail-closed");
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn duplicate_rounds_are_reported() {
        let root = std::env::temp_dir().join(format!("thorndike-rounds-dup-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(root.join("rounds")).unwrap();
        fs::create_dir_all(root.join("out")).unwrap();
        write_round(&root, "rounds/a1.json", "ok", "magic", 1);
        write_round(&root, "rounds/a1b.json", "ok", "magic", 1);
        let checked = run(
            &RoundsWhat::Check {
                paths: vec![PathBuf::from("rounds")],
                require_r17: false,
                acceptance: None,
            },
            &root,
        )
        .unwrap();
        assert!(
            checked.errors.iter().any(|e| e.code == "E_ROUNDS_DUP"),
            "{:?}",
            checked.errors
        );
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn xml_escape_removes_illegal_control_chars_and_escapes_quotes() {
        let escaped = xml_escape("a\u{0001}b\"c&d<e>");
        assert!(!escaped.contains('\u{1}'), "{escaped}");
        assert!(escaped.contains("&quot;"), "{escaped}");
        assert!(escaped.contains("&amp;"), "{escaped}");
        assert!(escaped.contains("&lt;"), "{escaped}");
    }

    #[test]
    fn repeated_round_numbers_cannot_forge_consensus() {
        let root = std::env::temp_dir().join(format!("thorndike-rounds-forge-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(root.join("rounds")).unwrap();
        fs::create_dir_all(root.join("out")).unwrap();
        write_round(&root, "rounds/a1.json", "ok", "magic", 1);
        write_round(&root, "rounds/a2.json", "ok", "magic", 1);
        write_round(&root, "rounds/a3.json", "ok", "magic", 1);
        let compared = run(
            &RoundsWhat::Compare {
                paths: vec![PathBuf::from("rounds")],
                out: PathBuf::from("out/compare.jsonl"),
            },
            &root,
        )
        .unwrap();
        assert!(
            compared.errors.iter().any(|e| e.code == "E_ROUNDS_DUP"),
            "{:?}",
            compared.errors
        );
        assert_eq!(compared.data["written"], false);
        assert!(!root.join("out/compare.jsonl").exists());
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn jsonl_round_files_accept_single_record_and_reject_multiple() {
        let root = std::env::temp_dir().join(format!("thorndike-rounds-jsonl-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(root.join("rounds")).unwrap();
        let compact = serde_json::from_str::<Value>(SAMPLE).unwrap().to_string();
        fs::write(root.join("rounds/r1.jsonl"), format!("{compact}\n")).unwrap();
        let checked = run(
            &RoundsWhat::Check {
                paths: vec![PathBuf::from("rounds")],
                require_r17: false,
                acceptance: None,
            },
            &root,
        )
        .unwrap();
        assert_eq!(checked.data["valid"], 1, "{:?}", checked.errors);

        let two_lines = format!("{compact}\n{compact}\n");
        fs::write(root.join("rounds/bad.jsonl"), two_lines).unwrap();
        fs::remove_file(root.join("rounds/r1.jsonl")).unwrap();
        let bad = run(
            &RoundsWhat::Check {
                paths: vec![PathBuf::from("rounds")],
                require_r17: false,
                acceptance: None,
            },
            &root,
        )
        .unwrap();
        assert!(bad.errors.iter().any(|e| e.code == "E_ROUNDS_JSON"), "{:?}", bad.errors);
        let _ = fs::remove_dir_all(&root);
    }

    fn write_gate_root() -> PathBuf {
        write_gate_root_tagged("gate")
    }

    fn write_gate_root_tagged(tag: &str) -> PathBuf {
        let root = std::env::temp_dir().join(format!("thorndike-rounds-write-{tag}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(root.join("baseline")).unwrap();
        fs::create_dir_all(root.join("_sources/ocr/vol6_arlima")).unwrap();
        fs::write(
            root.join("baseline/sources.json"),
            r#"{"volumes":[{"volume":6,"witness":{"file":"_sources/vol6_arlima.pdf"}}]}"#,
        )
        .unwrap();
        fs::write(root.join("baseline/alt-sources.json"), r#"{"copies":[]}"#).unwrap();
        fs::write(root.join("in.json"), SAMPLE).unwrap();
        // 最小合法 PNG 头即可通过格式判定
        fs::write(root.join("page.png"), b"\x89PNG\r\n\x1a\npayload").unwrap();
        root
    }

    #[test]
    fn write_gate_enforces_lane_scope_and_r17_metadata() {
        let root = write_gate_root();
        let ok = run(
            &RoundsWhat::Write {
                lane: "V6".into(),
                copy: "vol6_arlima".into(),
                in_file: PathBuf::from("in.json"),
                image: PathBuf::from("page.png"),
                session_id: "s1".into(),
                model: "m1".into(),
                created_at: "2026-12-31T04:00:00Z".into(),
            },
            &root,
        )
        .unwrap();
        assert!(ok.is_ok(), "{:?}", ok.errors);
        let written = root.join("_sources/ocr/vol6_arlima/rounds/r01_scan_0027.json");
        let text = fs::read_to_string(&written).unwrap();
        let value: Value = serde_json::from_str(&text).unwrap();
        assert_eq!(value["session_id"], "s1");
        assert_eq!(value["model"], "m1");
        assert_eq!(value["image_sha256"].as_str().unwrap().len(), 64);
        assert_eq!(value["output_sha256"].as_str().unwrap().len(), 64);
        // 写入产物须通过 check --require-r17
        let checked = run(
            &RoundsWhat::Check {
                paths: vec![PathBuf::from("_sources/ocr/vol6_arlima/rounds")],
                require_r17: true,
                acceptance: None,
            },
            &root,
        )
        .unwrap();
        assert!(checked.is_ok(), "{:?}", checked.errors);

        // 跨 lane：卷 VI copy 写入 V1.1 → E_LANE_SCOPE
        let cross = run(
            &RoundsWhat::Write {
                lane: "V1.1".into(),
                copy: "vol6_arlima".into(),
                in_file: PathBuf::from("in.json"),
                image: PathBuf::from("page.png"),
                session_id: "s1".into(),
                model: "m1".into(),
                created_at: "2026-12-31T04:00:00Z".into(),
            },
            &root,
        );
        assert!(cross.is_err());
        // 非 ISO 时间戳拒绝
        let bad_time = run(
            &RoundsWhat::Write {
                lane: "V6".into(),
                copy: "vol6_arlima".into(),
                in_file: PathBuf::from("in.json"),
                image: PathBuf::from("page.png"),
                session_id: "s1".into(),
                model: "m1".into(),
                created_at: "2026-12-31 04:00:00".into(),
            },
            &root,
        );
        assert!(bad_time.is_err());
        // 非 PNG 页图拒绝
        fs::write(root.join("not.png"), b"not a png").unwrap();
        let bad_png = run(
            &RoundsWhat::Write {
                lane: "V6".into(),
                copy: "vol6_arlima".into(),
                in_file: PathBuf::from("in.json"),
                image: PathBuf::from("not.png"),
                session_id: "s1".into(),
                model: "m1".into(),
                created_at: "2026-12-31T04:00:00Z".into(),
            },
            &root,
        );
        assert!(bad_png.is_err());
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn write_gate_refuses_overwrite_and_keeps_idempotent_replay() {
        let root = write_gate_root_tagged("once");
        let write_in = |in_name: &str, session: &str| {
            run(
                &RoundsWhat::Write {
                    lane: "V6".into(),
                    copy: "vol6_arlima".into(),
                    in_file: PathBuf::from(in_name),
                    image: PathBuf::from("page.png"),
                    session_id: session.into(),
                    model: "m1".into(),
                    created_at: "2026-12-31T04:00:00Z".into(),
                },
                &root,
            )
            .unwrap()
        };

        // 首次写入成功
        let first = write_in("in.json", "s1");
        assert!(first.is_ok(), "{:?}", first.errors);
        assert_eq!(first.data["written"], true);
        let written_path = root.join("_sources/ocr/vol6_arlima/rounds/r01_scan_0027.json");
        let bytes1 = fs::read(&written_path).unwrap();

        // 同字节重放：幂等不写，unchanged=true
        let replay = write_in("in.json", "s1");
        assert!(replay.is_ok(), "{:?}", replay.errors);
        assert_eq!(replay.data["written"], false);
        assert_eq!(replay.data["unchanged"], true);
        assert_eq!(fs::read(&written_path).unwrap(), bytes1);

        // 异字节（同槽位但文字被改）→ E_ROUNDS_OVERWRITE，原文件字节不变
        let mut altered: Value = serde_json::from_str(SAMPLE).unwrap();
        altered["layout"]["notes"] = Value::String("post-hoc rewrite attempt".to_string());
        fs::write(root.join("in_altered.json"), altered.to_string()).unwrap();
        let refused = write_in("in_altered.json", "s1");
        assert!(!refused.is_ok(), "{:?}", refused.errors);
        assert_eq!(refused.data["written"], false);
        assert!(
            refused.errors.iter().any(|e| e.code == "E_ROUNDS_OVERWRITE"),
            "{:?}",
            refused.errors
        );
        assert_eq!(fs::read(&written_path).unwrap(), bytes1);

        // 仅改 session_id（内容未改但元数据不同）同样拒绝覆盖
        let session_change = write_in("in.json", "s2-other");
        assert!(!session_change.is_ok());
        assert!(session_change.errors.iter().any(|e| e.code == "E_ROUNDS_OVERWRITE"));
        assert_eq!(fs::read(&written_path).unwrap(), bytes1);

        // 递增 round 号写新槽位仍正常放行
        let mut r2: Value = serde_json::from_str(SAMPLE).unwrap();
        r2["round"] = json!(2);
        fs::write(root.join("in_r2.json"), r2.to_string()).unwrap();
        let second_round = write_in("in_r2.json", "s2-other");
        assert!(second_round.is_ok(), "{:?}", second_round.errors);
        assert!(root.join("_sources/ocr/vol6_arlima/rounds/r02_scan_0027.json").exists());

        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn check_require_r17_flags_legacy_and_alto_validate_passes() {
        let root = std::env::temp_dir().join(format!("thorndike-rounds-r17-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(root.join("rounds")).unwrap();
        fs::write(root.join("rounds/r1.json"), SAMPLE).unwrap();
        let legacy = run(
            &RoundsWhat::Check {
                paths: vec![PathBuf::from("rounds")],
                require_r17: true,
                acceptance: None,
            },
            &root,
        )
        .unwrap();
        assert!(
            legacy.errors.iter().any(|e| e.code == "E_ROUNDS_META"),
            "{:?}",
            legacy.errors
        );
        let auto = run(
            &RoundsWhat::Check {
                paths: vec![PathBuf::from("rounds")],
                require_r17: false,
                acceptance: None,
            },
            &root,
        )
        .unwrap();
        assert!(auto.is_ok(), "{:?}", auto.errors);
        assert!(auto.warnings.iter().any(|w| w.code == "W_ROUNDS_META_ABSENT"));

        let alto = run(
            &RoundsWhat::Alto {
                file: PathBuf::from("rounds/r1.json"),
                out: PathBuf::from("out/r1.xml"),
                validate: true,
                xsd: None,
            },
            &root,
        )
        .unwrap();
        assert!(alto.is_ok(), "{:?}", alto.errors);
        assert_eq!(alto.data["xsd_valid"], true);
        let _ = fs::remove_dir_all(&root);
    }

    fn md_test_root(tag: &str) -> PathBuf {
        let root = std::env::temp_dir().join(format!("thorndike-rounds-md-{tag}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(&root).unwrap();
        root
    }

    #[test]
    fn markdown_projects_all_block_kinds_and_is_idempotent() {
        let root = md_test_root("render");
        let record = json!({
            "volume": 1,
            "copy_id": "vol1_1929_dli",
            "scan_page": 60,
            "printed_page": "14",
            "round": 1,
            "status": "ok",
            "model": "m1",
            "layout": {"footnotes": [{"key": "fn14-1"}, {"key": "fn14-2"}]},
            "blocks": [
                {"kind": "heading", "lines": ["CHAPTER I"], "text": "CHAPTER I"},
                {"kind": "body", "lines": ["line one", "line two"], "text": "line one\nline two"},
                {"kind": "quote", "lines": ["quoted", "lines"], "text": "quoted\nlines"},
                {"kind": "margin", "lines": ["side", "note"], "text": "side\nnote"},
                {"kind": "list", "lines": ["  first", "second  "], "text": "first\nsecond"},
                {"kind": "footnote", "lines": ["¹first note"], "text": "¹first note"},
                {"kind": "footnote", "lines": ["²second", "note"], "text": "²second\nnote"},
                {"kind": "table", "lines": ["x"], "text": "| a | b |"}
            ],
            "text": ""
        });
        fs::write(root.join("r1.json"), record.to_string()).unwrap();

        let out = run(
            &RoundsWhat::Markdown {
                paths: vec![PathBuf::from("r1.json")],
                out: PathBuf::from("md"),
                batch: Some("V1.2-A".to_string()),
                check: false,
            },
            &root,
        )
        .unwrap();
        assert!(out.is_ok(), "{:?}", out.errors);
        assert_eq!(out.data["written"], 1);
        let dest = root.join("md/vol1_1929_dli/r01/0060.md");
        let expected = "# Scan 60 · printed 14 · round 01\n\n<!-- copy vol1_1929_dli | batch V1.2-A | status ok | model m1 -->\n\n## CHAPTER I\n\nline one\nline two\n\n> quoted\n> lines\n\n**side note**\n\n* first\n* second\n\n[^fn14-1]: ¹first note\n\n[^fn14-2]: ²second note\n\n| a | b |\n";
        assert_eq!(fs::read_to_string(&dest).unwrap(), expected);

        // 同内容重放：不重写（幂等），报 unchanged
        let again = run(
            &RoundsWhat::Markdown {
                paths: vec![PathBuf::from("r1.json")],
                out: PathBuf::from("md"),
                batch: Some("V1.2-A".to_string()),
                check: false,
            },
            &root,
        )
        .unwrap();
        assert!(again.is_ok(), "{:?}", again.errors);
        assert_eq!(again.data["written"], 0);
        assert_eq!(again.data["unchanged"], 1);
        assert_eq!(fs::read_to_string(&dest).unwrap(), expected);

        let checked = run(
            &RoundsWhat::Markdown {
                paths: vec![PathBuf::from("r1.json")],
                out: PathBuf::from("md"),
                batch: Some("V1.2-A".to_string()),
                check: true,
            },
            &root,
        )
        .unwrap();
        assert!(checked.is_ok(), "{:?}", checked.errors);
        assert_eq!(checked.data["drift"].as_array().map(|a| a.len()), Some(0));
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn markdown_uses_record_batch_and_check_detects_drift() {
        let root = md_test_root("drift");
        let mut value: Value = serde_json::from_str(SAMPLE).unwrap();
        value["batch"] = json!("V6-B1");
        value["model"] = json!("m1");
        fs::write(root.join("r1.json"), value.to_string()).unwrap();
        let args = |check: bool| RoundsWhat::Markdown {
            paths: vec![PathBuf::from("r1.json")],
            out: PathBuf::from("md"),
            batch: None,
            check,
        };
        let first = run(&args(false), &root).unwrap();
        assert!(first.is_ok(), "{:?}", first.errors);
        let dest = root.join("md/vol6_arlima/r01/0027.md");
        let text = fs::read_to_string(&dest).unwrap();
        assert!(
            text.contains("<!-- copy vol6_arlima | batch V6-B1 | status ok | model m1 -->"),
            "{text}"
        );

        // 篡改草稿 → --check 报漂移且不写盘
        fs::write(&dest, "tampered\n").unwrap();
        let drift = run(&args(true), &root).unwrap();
        assert!(!drift.is_ok());
        assert!(
            drift.errors.iter().any(|e| e.code == "E_ROUNDS_MD_DRIFT"),
            "{:?}",
            drift.errors
        );
        assert_eq!(fs::read_to_string(&dest).unwrap(), "tampered\n");
        let _ = fs::remove_dir_all(&root);
    }

    fn md_check_root(tag: &str) -> PathBuf {
        let root = std::env::temp_dir().join(format!("thorndike-rounds-mdcheck-{tag}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(root.join("baseline")).unwrap();
        fs::write(
            root.join("baseline/sources.json"),
            r#"{"volumes":[{"volume":6,"witness":{"file":"_sources/vol6_arlima.pdf"}}]}"#,
        )
        .unwrap();
        fs::write(root.join("baseline/alt-sources.json"), r#"{"copies":[]}"#).unwrap();
        root
    }

    #[test]
    fn check_md_draft_requires_matching_projection_and_reports_drift() {
        let root = md_check_root("ok");
        fs::create_dir_all(root.join("_sources/ocr/vol6_arlima/rounds/r01")).unwrap();
        let mut value: Value = serde_json::from_str(SAMPLE).unwrap();
        value["model"] = json!("m1");
        fs::write(
            root.join("_sources/ocr/vol6_arlima/rounds/r01/scan_0027.json"),
            value.to_string(),
        )
        .unwrap();

        let write = run(
            &RoundsWhat::Markdown {
                paths: vec![PathBuf::from("_sources/ocr/vol6_arlima/rounds")],
                out: PathBuf::from("baseline/transcription/vol6/md-draft/en/_rounds"),
                batch: Some("V6-T".to_string()),
                check: false,
            },
            &root,
        )
        .unwrap();
        assert!(write.is_ok(), "{:?}", write.errors);
        let dest = root.join("baseline/transcription/vol6/md-draft/en/_rounds/vol6_arlima/r01/0027.md");
        assert!(dest.exists());

        let ok = check_md_draft(&root).unwrap();
        assert!(ok.is_ok(), "{:?}", ok.errors);
        assert_eq!(ok.data["copies_checked"], 1);
        assert_eq!(ok.data["records"], 1);
        assert_eq!(ok.data["matched"], 1);

        fs::write(&dest, "tampered\n").unwrap();
        let drift = check_md_draft(&root).unwrap();
        assert!(!drift.is_ok());
        assert!(
            drift.errors.iter().any(|e| e.code == "E_MD_DRAFT_DRIFT"),
            "{:?}",
            drift.errors
        );

        fs::remove_file(&dest).unwrap();
        let missing = check_md_draft(&root).unwrap();
        assert!(
            missing.errors.iter().any(|e| e.code == "E_MD_DRAFT_MISSING"),
            "{:?}",
            missing.errors
        );

        // 整目录缺失 → 警告跳过，不阻断
        let _ = fs::remove_dir_all(root.join("baseline/transcription/vol6/md-draft"));
        let absent = check_md_draft(&root).unwrap();
        assert!(absent.is_ok());
        assert!(
            absent.warnings.iter().any(|w| w.code == "W_MD_DRAFT_ABSENT"),
            "{:?}",
            absent.warnings
        );
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn check_md_draft_without_sources_passes_with_warning() {
        let root = md_check_root("empty");
        let out = check_md_draft(&root).unwrap();
        assert!(out.is_ok());
        assert_eq!(out.data["records"], 0);
        assert!(
            out.warnings.iter().any(|w| w.code == "W_MD_DRAFT_NO_SOURCES"),
            "{:?}",
            out.warnings
        );
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn acceptance_downgrades_only_listed_findings_with_hash_binding() {
        let root = md_check_root("accept");
        fs::create_dir_all(root.join("rounds")).unwrap();
        let value: Value = serde_json::from_str(SAMPLE).unwrap();
        fs::write(root.join("rounds/a.json"), value.to_string()).unwrap();
        let bytes = fs::read(root.join("rounds/a.json")).unwrap();
        let sha = crate::lane_guard::sha256_bytes(&bytes);
        let acc = json!({
            "schema": "thorndike-rounds-acceptance/v1",
            "files": [{
                "path": "rounds/a.json",
                "sha256": sha,
                "accepted_findings": [{"code": "E_ROUNDS_META", "reason": "test"}]
            }]
        });
        fs::write(root.join("accept.json"), acc.to_string()).unwrap();
        let args = |acceptance: Option<PathBuf>| RoundsWhat::Check {
            paths: vec![PathBuf::from("rounds")],
            require_r17: true,
            acceptance,
        };

        let plain = run(&args(None), &root).unwrap();
        assert!(plain.errors.iter().any(|e| e.code == "E_ROUNDS_META"));

        let accepted = run(&args(Some(PathBuf::from("accept.json"))), &root).unwrap();
        assert!(accepted.is_ok(), "{:?}", accepted.errors);
        assert!(
            accepted.warnings.iter().any(|w| w.code == "W_ROUNDS_META_ACCEPTED"),
            "{:?}",
            accepted.warnings
        );
        assert_eq!(accepted.data["acceptance"]["downgraded"], 1);

        // 篡改文件 → SHA-256 不符，拒绝放行
        let mut changed: Value = serde_json::from_str(SAMPLE).unwrap();
        changed["status"] = json!("unclear");
        fs::write(root.join("rounds/a.json"), changed.to_string()).unwrap();
        let tampered = run(&args(Some(PathBuf::from("accept.json"))), &root);
        assert!(tampered.is_err());
        let err = tampered.err().unwrap();
        assert!(err.message().contains("E_ROUNDS_ACCEPTANCE_HASH"), "{}", err.message());

        // 不可降级码拒绝
        let bad = json!({
            "schema": "thorndike-rounds-acceptance/v1",
            "files": [{"path": "rounds/a.json", "sha256": crate::lane_guard::sha256_bytes(b"x"),
                "accepted_findings": [{"code": "E_ROUNDS_JSON", "reason": "nope"}]}]
        });
        fs::write(root.join("bad.json"), bad.to_string()).unwrap();
        let rejected = run(&args(Some(PathBuf::from("bad.json"))), &root);
        assert!(rejected.is_err());
        let _ = fs::remove_dir_all(&root);
    }
}
