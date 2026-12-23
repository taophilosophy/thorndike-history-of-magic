//! `errata`：全局勘误表的校验与人读渲染（001-I1）。
//!
//! 机器事实源 `baseline/errata/errata.jsonl`（JSONL，ISO/IEC 21778:2017）；
//! 记录契约 `baseline/errata/errata.schema.json` 与
//! `specs/001-critical-en-base-text/contracts/errata-jsonl.md`；人读表
//! `baseline/errata/errata.md` 由本模块确定性渲染（禁手改）。
//!
//! 内部原则（D-16，2026-12-22）：以重印或再版的为默认正确文本，通常不必专门加注；
//! 明显的语法疏忽、重复、漏字等“手滑”性质的错误在译文中直接改正，通常不出注；
//! 仅对影响学术理解的实质性差异或残留错误出注。所有差异均登记于本表。

use std::collections::BTreeSet;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};

use clap::Subcommand;
use serde_json::{Map, Value, json};

use crate::outcome::{AppError, Outcome};
use crate::util::{page_label_kind, rel};

/// 默认机器事实源路径（相对 `--root`）。
pub const DEFAULT_INPUT: &str = "baseline/errata/errata.jsonl";
/// 默认人读渲染产物路径（相对 `--root`）。
pub const DEFAULT_OUTPUT: &str = "baseline/errata/errata.md";

const CLASSIFICATIONS: &[&str] = &[
    "slip_grammar",
    "slip_duplication",
    "slip_omission",
    "slip_typo",
    "substantive",
    "residual_error",
    "typesetting_only",
    "other",
];
const DISPOSITIONS: &[&str] = &["direct_correct", "note", "record_only", "unresolved"];
const STATUSES: &[&str] = &["recorded", "verified", "unresolved"];
const DEFAULT_SOURCES: &[&str] = &["reprint", "first_printing"];
/// 差异来源类别：两印真实异文 vs `en/` 转写偏离两印共同读法。
const COMPARISON_TYPES: &[&str] = &["printing_variant", "transcription_error"];
const RECORD_KEYS: &[&str] = &[
    "id",
    "volume",
    "chapter",
    "printed_page",
    "locator",
    "first_printing",
    "reprint",
    "default_text",
    "default_source",
    "classification",
    "annotation_required",
    "disposition",
    "status",
    "comparison_type",
    "evidence",
    "recorded_at",
    "notes",
];
const READING_KEYS: &[&str] = &["edition", "witness", "text"];

/// `thorndike errata` 子命令。
#[derive(Debug, Clone, PartialEq, Eq, Subcommand)]
pub enum ErrataWhat {
    /// 校验 JSONL 勘误表（字段、枚举、原则一致性、编号唯一）
    Check {
        /// JSONL 勘误表（相对 `--root` 或绝对路径；缺省 `baseline/errata/errata.jsonl`）
        #[arg(long)]
        file: Option<PathBuf>,
    },
    /// 由 JSONL 渲染人读 Markdown（确定性输出；`--check` 只校验不写盘）
    Render {
        /// JSONL 勘误表（相对 `--root` 或绝对路径；缺省 `baseline/errata/errata.jsonl`）
        #[arg(long)]
        file: Option<PathBuf>,
        /// 输出 Markdown（相对 `--root` 或绝对路径；缺省 `baseline/errata/errata.md`）
        #[arg(long)]
        out: Option<PathBuf>,
        /// 仅校验既有输出与渲染结果一致，不写盘
        #[arg(long)]
        check: bool,
    },
}

/// 一种印次的读法。
#[derive(Debug, Clone)]
struct Reading {
    edition: String,
    witness: String,
    text: String,
}

/// 一条已校验的勘误记录。
#[derive(Debug, Clone)]
struct Record {
    id: String,
    volume: u8,
    chapter: String,
    printed_page: String,
    locator: String,
    first: Reading,
    reprint: Reading,
    default_text: String,
    default_source: String,
    classification: String,
    annotation_required: bool,
    disposition: String,
    status: String,
    comparison_type: String,
    evidence: Vec<String>,
    recorded_at: String,
    notes: String,
}

type Problems = Vec<(String, String)>;

fn push(errors: &mut Problems, code: &str, message: impl Into<String>) {
    errors.push((code.to_string(), message.into()));
}

fn unknown_keys(obj: &Map<String, Value>, allowed: &[&str], label: &str, errors: &mut Problems) -> bool {
    let mut ok = true;
    for key in obj.keys() {
        if !allowed.contains(&key.as_str()) {
            push(errors, "E_ERRATA_FIELD", format!("{label} 含未知字段 {key}"));
            ok = false;
        }
    }
    ok
}

fn text_field(obj: &Map<String, Value>, key: &str, label: &str, allow_empty: bool, errors: &mut Problems) -> String {
    match obj.get(key) {
        Some(Value::String(s)) if allow_empty || !s.is_empty() => s.clone(),
        Some(Value::String(_)) => {
            push(errors, "E_ERRATA_FIELD", format!("{label}.{key} 不得为空"));
            String::new()
        }
        _ => {
            push(errors, "E_ERRATA_FIELD", format!("{label}.{key} 缺失或非字符串"));
            String::new()
        }
    }
}

fn bool_field(obj: &Map<String, Value>, key: &str, errors: &mut Problems) -> bool {
    match obj.get(key) {
        Some(Value::Bool(b)) => *b,
        _ => {
            push(errors, "E_ERRATA_FIELD", format!("字段 {key} 缺失或非布尔值"));
            false
        }
    }
}

fn parse_reading(value: &Value, label: &str, errors: &mut Problems) -> Reading {
    let Some(obj) = value.as_object() else {
        push(errors, "E_ERRATA_FIELD", format!("{label} 须为对象"));
        return Reading {
            edition: String::new(),
            witness: String::new(),
            text: String::new(),
        };
    };
    unknown_keys(obj, READING_KEYS, label, errors);
    Reading {
        edition: text_field(obj, "edition", label, false, errors),
        witness: text_field(obj, "witness", label, false, errors),
        text: text_field(obj, "text", label, true, errors),
    }
}

fn valid_date(value: &str) -> bool {
    let bytes = value.as_bytes();
    if bytes.len() != 10 || bytes[4] != b'-' || bytes[7] != b'-' {
        return false;
    }
    if !bytes
        .iter()
        .enumerate()
        .all(|(i, b)| i == 4 || i == 7 || b.is_ascii_digit())
    {
        return false;
    }
    let year: u32 = value[0..4].parse().unwrap_or(0);
    let month: u32 = value[5..7].parse().unwrap_or(0);
    let day: u32 = value[8..10].parse().unwrap_or(0);
    (1900..=9999).contains(&year) && (1..=12).contains(&month) && (1..=31).contains(&day)
}

fn valid_id(id: &str) -> bool {
    let Some(rest) = id.strip_prefix("E-") else {
        return false;
    };
    rest.len() >= 4 && rest.bytes().all(|b| b.is_ascii_digit())
}

/// 解析并校验单条记录；返回全部问题（空则合法）。
fn parse_record(value: &Value) -> Result<Record, Problems> {
    let mut errors: Problems = Vec::new();
    let Some(obj) = value.as_object() else {
        push(&mut errors, "E_ERRATA_FIELD", "每行须为 JSON 对象");
        return Err(errors);
    };
    unknown_keys(obj, RECORD_KEYS, "记录", &mut errors);

    let id = text_field(obj, "id", "记录", false, &mut errors);
    if !id.is_empty() && !valid_id(&id) {
        push(
            &mut errors,
            "E_ERRATA_ID",
            format!("id 格式应为 E-<4 位以上数字>：{id}"),
        );
    }
    let volume = match obj.get("volume").and_then(Value::as_u64) {
        Some(v) if (1..=8).contains(&v) => v as u8,
        _ => {
            push(&mut errors, "E_ERRATA_FIELD", "volume 须为 1..=8 的整数");
            0
        }
    };
    let chapter = text_field(obj, "chapter", "记录", false, &mut errors);
    let printed_page = text_field(obj, "printed_page", "记录", false, &mut errors);
    let locator = text_field(obj, "locator", "记录", false, &mut errors);
    let first = match obj.get("first_printing") {
        Some(v) => parse_reading(v, "first_printing", &mut errors),
        None => {
            push(&mut errors, "E_ERRATA_FIELD", "缺少 first_printing 对象");
            Reading {
                edition: String::new(),
                witness: String::new(),
                text: String::new(),
            }
        }
    };
    let reprint = match obj.get("reprint") {
        Some(v) => parse_reading(v, "reprint", &mut errors),
        None => {
            push(&mut errors, "E_ERRATA_FIELD", "缺少 reprint 对象");
            Reading {
                edition: String::new(),
                witness: String::new(),
                text: String::new(),
            }
        }
    };
    let default_text = text_field(obj, "default_text", "记录", true, &mut errors);
    let default_source = text_field(obj, "default_source", "记录", false, &mut errors);
    if !default_source.is_empty() && !DEFAULT_SOURCES.contains(&default_source.as_str()) {
        push(
            &mut errors,
            "E_ERRATA_FIELD",
            format!("default_source 非法：{default_source}（允许 reprint／first_printing）"),
        );
    } else if default_source == "reprint" && default_text != reprint.text {
        push(
            &mut errors,
            "E_ERRATA_DEFAULT",
            "default_source=reprint 时 default_text 须等于 reprint.text",
        );
    } else if default_source == "first_printing" && default_text != first.text {
        push(
            &mut errors,
            "E_ERRATA_DEFAULT",
            "default_source=first_printing 时 default_text 须等于 first_printing.text",
        );
    }
    let classification = text_field(obj, "classification", "记录", false, &mut errors);
    if !classification.is_empty() && !CLASSIFICATIONS.contains(&classification.as_str()) {
        push(
            &mut errors,
            "E_ERRATA_CLASS",
            format!("classification 非法：{classification}"),
        );
    }
    let annotation_required = bool_field(obj, "annotation_required", &mut errors);
    let disposition = text_field(obj, "disposition", "记录", false, &mut errors);
    if !disposition.is_empty() && !DISPOSITIONS.contains(&disposition.as_str()) {
        push(
            &mut errors,
            "E_ERRATA_CLASS",
            format!("disposition 非法：{disposition}"),
        );
    }
    let status = text_field(obj, "status", "记录", false, &mut errors);
    if !status.is_empty() && !STATUSES.contains(&status.as_str()) {
        push(&mut errors, "E_ERRATA_CLASS", format!("status 非法：{status}"));
    }
    let evidence = match obj.get("evidence") {
        Some(Value::Array(items)) => {
            let mut out = Vec::new();
            for (i, item) in items.iter().enumerate() {
                match item.as_str() {
                    Some(s) if !s.is_empty() => out.push(s.to_string()),
                    _ => push(&mut errors, "E_ERRATA_FIELD", format!("evidence[{i}] 须为非空字符串")),
                }
            }
            if out.is_empty() && items.is_empty() {
                push(&mut errors, "E_ERRATA_FIELD", "evidence 至少须有 1 项");
            }
            out
        }
        _ => {
            push(&mut errors, "E_ERRATA_FIELD", "evidence 缺失或非数组");
            Vec::new()
        }
    };
    let recorded_at = text_field(obj, "recorded_at", "记录", false, &mut errors);
    if !recorded_at.is_empty() && !valid_date(&recorded_at) {
        push(
            &mut errors,
            "E_ERRATA_DATE",
            format!("recorded_at 须为 YYYY-MM-DD：{recorded_at}"),
        );
    }
    let comparison_type = text_field(obj, "comparison_type", "记录", false, &mut errors);
    if !comparison_type.is_empty() && !COMPARISON_TYPES.contains(&comparison_type.as_str()) {
        push(
            &mut errors,
            "E_ERRATA_FIELD",
            format!("comparison_type 非法：{comparison_type}（允许 printing_variant／transcription_error）"),
        );
    }
    let notes = match obj.get("notes") {
        Some(Value::String(s)) => s.clone(),
        Some(_) => {
            push(&mut errors, "E_ERRATA_FIELD", "notes 须为字符串");
            String::new()
        }
        None => String::new(),
    };

    // 原则一致性：仅实质性差异或残留错误出注；手滑类直改不出注；纯排版仅登记。
    let is_slip = classification.starts_with("slip_");
    match disposition.as_str() {
        "note" => {
            if !annotation_required {
                push(
                    &mut errors,
                    "E_ERRATA_CLASS",
                    "disposition=note 要求 annotation_required=true",
                );
            }
            if !matches!(classification.as_str(), "substantive" | "residual_error") {
                push(
                    &mut errors,
                    "E_ERRATA_CLASS",
                    "仅实质性差异（substantive）或残留错误（residual_error）可出注",
                );
            }
        }
        "direct_correct" => {
            if annotation_required {
                push(&mut errors, "E_ERRATA_CLASS", "disposition=direct_correct 不得要求出注");
            }
            if !is_slip {
                push(
                    &mut errors,
                    "E_ERRATA_CLASS",
                    "disposition=direct_correct 仅适用于手滑类（slip_*）",
                );
            }
        }
        "record_only" => {
            if annotation_required {
                push(&mut errors, "E_ERRATA_CLASS", "disposition=record_only 不得要求出注");
            }
            if !matches!(classification.as_str(), "typesetting_only" | "other") {
                push(
                    &mut errors,
                    "E_ERRATA_CLASS",
                    "disposition=record_only 仅适用于纯排版（typesetting_only）或其他（other）",
                );
            }
        }
        "unresolved" if annotation_required => {
            push(
                &mut errors,
                "E_ERRATA_CLASS",
                "disposition=unresolved 时 annotation_required 须为 false",
            );
        }
        _ => {}
    }
    if (status == "unresolved") != (disposition == "unresolved") {
        push(
            &mut errors,
            "E_ERRATA_CLASS",
            "status=unresolved 与 disposition=unresolved 须同时出现",
        );
    }
    if classification == "other" && notes.is_empty() {
        push(
            &mut errors,
            "E_ERRATA_CLASS",
            "classification=other 时 notes 须说明判定",
        );
    }
    // 差异来源分两类：两印真实异文要求两读法不同；`en/` 转写偏离两印共同读法时两读法相同。
    match comparison_type.as_str() {
        "printing_variant"
            if classification != "typesetting_only" && classification != "other" && first.text == reprint.text =>
        {
            push(
                &mut errors,
                "E_ERRATA_FIELD",
                "comparison_type=printing_variant 要求 first_printing.text 与 reprint.text 不同",
            );
        }
        "transcription_error"
            if !matches!(
                classification.as_str(),
                "slip_grammar" | "slip_duplication" | "slip_omission" | "slip_typo"
            ) =>
        {
            push(
                &mut errors,
                "E_ERRATA_CLASS",
                "comparison_type=transcription_error 仅适用于手滑类（slip_*）",
            );
        }
        _ => {}
    }

    if errors.is_empty() {
        Ok(Record {
            id,
            volume,
            chapter,
            printed_page,
            locator,
            first,
            reprint,
            default_text,
            default_source,
            classification,
            annotation_required,
            disposition,
            status,
            comparison_type,
            evidence,
            recorded_at,
            notes,
        })
    } else {
        Err(errors)
    }
}

fn parse_jsonl(text: &str, outcome: &mut Outcome) -> Vec<Record> {
    let mut records = Vec::new();
    let mut ids = BTreeSet::new();
    for (idx, line) in text.lines().enumerate() {
        if line.trim().is_empty() {
            continue;
        }
        let value: Value = match serde_json::from_str(line) {
            Ok(v) => v,
            Err(err) => {
                outcome.err("E_ERRATA_JSON", format!("第 {} 行不是有效 JSON: {err}", idx + 1));
                continue;
            }
        };
        match parse_record(&value) {
            Ok(record) => {
                if !ids.insert(record.id.clone()) {
                    outcome.err("E_ERRATA_ID", format!("第 {} 行 id 重复：{}", idx + 1, record.id));
                } else {
                    records.push(record);
                }
            }
            Err(problems) => {
                for (code, message) in problems {
                    outcome.err(&code, format!("第 {} 行：{message}", idx + 1));
                }
            }
        }
    }
    records
}

fn read_records(path: &Path, root: &Path, outcome: &mut Outcome) -> Result<Vec<Record>, AppError> {
    let text = fs::read_to_string(path).map_err(|e| AppError::Missing(format!("无法读取 {}: {e}", rel(root, path))))?;
    Ok(parse_jsonl(&text, outcome))
}

fn resolve(root: &Path, path: &Path) -> PathBuf {
    if path.is_absolute() {
        path.to_path_buf()
    } else {
        root.join(path)
    }
}

/// 按子命令分派。
pub fn run(what: &ErrataWhat, root: &Path) -> Result<Outcome, AppError> {
    match what {
        ErrataWhat::Check { file } => {
            let path = resolve(root, file.as_deref().unwrap_or_else(|| Path::new(DEFAULT_INPUT)));
            check_file(&path, root)
        }
        ErrataWhat::Render { file, out, check } => {
            let input = resolve(root, file.as_deref().unwrap_or_else(|| Path::new(DEFAULT_INPUT)));
            let output = resolve(root, out.as_deref().unwrap_or_else(|| Path::new(DEFAULT_OUTPUT)));
            render_file(&input, &output, *check, root)
        }
    }
}

fn check_file(path: &Path, root: &Path) -> Result<Outcome, AppError> {
    let mut outcome = Outcome::new(json!({
        "file": rel(root, path),
        "records": 0,
        "note_required": 0,
    }));
    let records = read_records(path, root, &mut outcome)?;
    let note_required = records.iter().filter(|r| r.annotation_required).count();
    outcome.data["records"] = json!(records.len());
    outcome.data["note_required"] = json!(note_required);
    Ok(outcome)
}

fn render_file(input: &Path, output: &Path, check: bool, root: &Path) -> Result<Outcome, AppError> {
    let mut outcome = Outcome::new(json!({
        "file": rel(root, input),
        "out": rel(root, output),
        "records": 0,
        "written": false,
    }));
    let records = read_records(input, root, &mut outcome)?;
    outcome.data["records"] = json!(records.len());
    if outcome.is_ok() {
        let content = render_markdown(&records);
        if check {
            match fs::read_to_string(output) {
                Ok(existing) if existing == content => {
                    outcome.data["matches"] = json!(true);
                }
                Ok(_) => {
                    outcome.err(
                        "E_ERRATA_OUT_DRIFT",
                        format!(
                            "{} 与 JSONL 渲染结果不一致；请运行 thorndike errata render（禁手改）",
                            rel(root, output)
                        ),
                    );
                    outcome.data["matches"] = json!(false);
                }
                Err(_) => {
                    outcome.err(
                        "E_ERRATA_OUT_MISSING",
                        format!("{} 不存在；请运行 thorndike errata render", rel(root, output)),
                    );
                    outcome.data["matches"] = json!(false);
                }
            }
            return Ok(outcome);
        }
        if let Some(parent) = output.parent()
            && !parent.as_os_str().is_empty()
        {
            fs::create_dir_all(parent)
                .map_err(|e| AppError::Data(format!("创建输出目录失败 {}: {e}", rel(root, parent))))?;
        }
        write_atomic(output, content.as_bytes())
            .map_err(|e| AppError::Data(format!("写 {} 失败: {e}", rel(root, output))))?;
        outcome.data["written"] = json!(true);
        outcome.data["bytes"] = json!(content.len());
    }
    Ok(outcome)
}

/// 原子写：同目录唯一临时文件 `create_new` → 写入并 fsync → 读回比对 → rename 替换。
fn write_atomic(out: &Path, bytes: &[u8]) -> std::io::Result<()> {
    let file_name = out.file_name().and_then(|n| n.to_str()).unwrap_or("errata-out");
    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_nanos());
    let tmp = out.with_file_name(format!(".{file_name}.tmp-{}-{stamp}", std::process::id()));
    let mut file = fs::OpenOptions::new().write(true).create_new(true).open(&tmp)?;
    let mut fail: Option<std::io::Error> = None;
    if let Err(err) = file.write_all(bytes) {
        fail = Some(err);
    }
    if fail.is_none()
        && let Err(err) = file.sync_all()
    {
        fail = Some(err);
    }
    drop(file);
    if fail.is_none() {
        match fs::read(&tmp) {
            Ok(back) if back == bytes => {}
            Ok(_) => fail = Some(std::io::Error::other("写入自校验失败：临时文件内容不符")),
            Err(err) => fail = Some(err),
        }
    }
    if fail.is_none()
        && let Err(err) = fs::rename(&tmp, out)
    {
        fail = Some(err);
    }
    if let Some(err) = fail {
        let _ = fs::remove_file(&tmp);
        return Err(err);
    }
    Ok(())
}

fn char_width(ch: char) -> usize {
    let u = ch as u32;
    if u == 0 {
        0
    } else if (0x1100..=0x115F).contains(&u)
        || (0x2E80..=0xA4CF).contains(&u)
        || (0xAC00..=0xD7A3).contains(&u)
        || (0xF900..=0xFAFF).contains(&u)
        || (0xFE30..=0xFE4F).contains(&u)
        || (0xFF00..=0xFF60).contains(&u)
        || (0xFFE0..=0xFFE6).contains(&u)
        || (0x20000..=0x3FFFD).contains(&u)
    {
        2
    } else {
        1
    }
}

fn display_width(text: &str) -> usize {
    text.chars().map(char_width).sum()
}

fn md_plain(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for ch in text.chars() {
        match ch {
            '|' => out.push_str("\\|"),
            '\n' | '\r' => out.push(' '),
            _ => out.push(ch),
        }
    }
    out
}

fn md_code(text: &str) -> String {
    if text.is_empty() {
        return "（空）".to_string();
    }
    let sanitized = md_plain(text);
    let mut longest = 0usize;
    let mut run = 0usize;
    for ch in sanitized.chars() {
        if ch == '`' {
            run += 1;
            longest = longest.max(run);
        } else {
            run = 0;
        }
    }
    let fence = "`".repeat(longest + 1);
    if sanitized.starts_with('`') || sanitized.ends_with('`') {
        format!("{fence} {sanitized} {fence}")
    } else {
        format!("{fence}{sanitized}{fence}")
    }
}

/// 生成符合 MD060 对齐规则的 GFM 表（表头空格紧缩，分隔线宽度按显示宽度对齐）。
fn md_table(headers: &[&str], rows: &[Vec<String>]) -> String {
    let mut out = String::new();
    out.push_str("| ");
    out.push_str(&headers.join(" | "));
    out.push_str(" |\n| ");
    let delimiters: Vec<String> = headers.iter().map(|h| "-".repeat(display_width(h).max(2))).collect();
    out.push_str(&delimiters.join(" | "));
    out.push_str(" |\n");
    for row in rows {
        out.push_str("| ");
        out.push_str(&row.join(" | "));
        out.push_str(" |\n");
    }
    out
}

fn classification_label(code: &str) -> &'static str {
    match code {
        "slip_grammar" => "手滑：语法疏忽",
        "slip_duplication" => "手滑：重复",
        "slip_omission" => "手滑：漏字",
        "slip_typo" => "手滑：拼写／排印",
        "substantive" => "实质性差异",
        "residual_error" => "残留错误",
        "typesetting_only" => "纯排版差异",
        "other" => "其他（见备注）",
        _ => "未知",
    }
}

fn disposition_label(code: &str) -> &'static str {
    match code {
        "direct_correct" => "译文直接改正（不出注）",
        "note" => "出注",
        "record_only" => "仅登记（不出注）",
        "unresolved" => "待裁定",
        _ => "未知",
    }
}

fn status_label(code: &str) -> &'static str {
    match code {
        "recorded" => "已登记",
        "verified" => "已核实",
        "unresolved" => "待裁定",
        _ => "未知",
    }
}

fn comparison_label(code: &str) -> &'static str {
    match code {
        "printing_variant" => "两印异文",
        "transcription_error" => "转写偏离",
        "" => "未标",
        _ => "未知",
    }
}

fn roman_volume(volume: u8) -> &'static str {
    match volume {
        1 => "I",
        2 => "II",
        3 => "III",
        4 => "IV",
        5 => "V",
        6 => "VI",
        7 => "VII",
        8 => "VIII",
        _ => "?",
    }
}

fn sort_key(record: &Record) -> (u8, u8, u32, String, String) {
    match page_label_kind(&record.printed_page) {
        (true, Some(n)) => (record.volume, 0, n, String::new(), record.id.clone()),
        (false, Some(n)) => (record.volume, 1, n, String::new(), record.id.clone()),
        _ => (record.volume, 2, 0, record.printed_page.clone(), record.id.clone()),
    }
}

fn reading_cell(reading: &Reading) -> String {
    format!(
        "{}（{}；{}）",
        md_code(&reading.text),
        md_plain(&reading.edition),
        md_code(&reading.witness)
    )
}

fn render_markdown(records: &[Record]) -> String {
    let mut sorted: Vec<Record> = records.to_vec();
    sorted.sort_by_key(sort_key);
    let mut out = String::new();
    out.push_str("# 全局勘误表\n\n");
    out.push_str(
        "> 本文件由 `thorndike errata render` 从 `baseline/errata/errata.jsonl` 生成，禁止手改。\n\
         > 机器事实源与字段契约见 `baseline/errata/errata.schema.json` 与 `specs/001-critical-en-base-text/contracts/errata-jsonl.md`。\n\n",
    );
    out.push_str("## 内部原则\n\n");
    out.push_str("1. 以重印或再版的为默认正确文本，通常不必专门加注。\n");
    out.push_str("2. 明显的语法疏忽、重复、漏字等“手滑”性质的错误，按翻译通行做法在译文中直接改正，通常不出注。\n");
    out.push_str("3. 仅对影响学术理解的实质性差异或残留错误出注。\n");
    out.push_str("4. 所有差异（手滑、实质性差异、残留错误与纯排版差异）均登记于本表。\n");
    out.push_str("5. **差异来源分两类**：`printing_variant` 为两印（初印与重印／再版）真实异文，按 D-16 取重印读法；`transcription_error` 为两印读法一致而 `en/` 转写偏离，属转写缺陷、按两印共同读法改正。\n\n");
    out.push_str("## 差异性质与处置判定\n\n");
    let legend_rows = vec![
        vec![
            "`slip_grammar`".to_string(),
            "手滑：语法疏忽".to_string(),
            "译文直接改正".to_string(),
            "否".to_string(),
        ],
        vec![
            "`slip_duplication`".to_string(),
            "手滑：重复".to_string(),
            "译文直接改正".to_string(),
            "否".to_string(),
        ],
        vec![
            "`slip_omission`".to_string(),
            "手滑：漏字".to_string(),
            "译文直接改正".to_string(),
            "否".to_string(),
        ],
        vec![
            "`slip_typo`".to_string(),
            "手滑：拼写／排印".to_string(),
            "译文直接改正".to_string(),
            "否".to_string(),
        ],
        vec![
            "`substantive`".to_string(),
            "实质性差异".to_string(),
            "出注".to_string(),
            "是".to_string(),
        ],
        vec![
            "`residual_error`".to_string(),
            "残留错误".to_string(),
            "出注".to_string(),
            "是".to_string(),
        ],
        vec![
            "`typesetting_only`".to_string(),
            "纯排版差异".to_string(),
            "仅登记".to_string(),
            "否".to_string(),
        ],
        vec![
            "`other`".to_string(),
            "其他（备注说明）".to_string(),
            "待裁定".to_string(),
            "否".to_string(),
        ],
    ];
    out.push_str(&md_table(&["差异性质", "中文名称", "处置", "出注"], &legend_rows));
    out.push('\n');

    out.push_str("## 汇总\n\n");
    let mut summary_rows = Vec::new();
    for volume in 1u8..=8 {
        let rows: Vec<&Record> = sorted.iter().filter(|r| r.volume == volume).collect();
        if rows.is_empty() {
            continue;
        }
        let count = rows.len();
        let notes = rows.iter().filter(|r| r.annotation_required).count();
        let direct = rows.iter().filter(|r| r.disposition == "direct_correct").count();
        let record_only = rows.iter().filter(|r| r.disposition == "record_only").count();
        let unresolved = rows.iter().filter(|r| r.disposition == "unresolved").count();
        let variant = rows.iter().filter(|r| r.comparison_type == "printing_variant").count();
        let trans = rows
            .iter()
            .filter(|r| r.comparison_type == "transcription_error")
            .count();
        summary_rows.push(vec![
            roman_volume(volume).to_string(),
            count.to_string(),
            variant.to_string(),
            trans.to_string(),
            notes.to_string(),
            direct.to_string(),
            record_only.to_string(),
            unresolved.to_string(),
        ]);
    }
    if summary_rows.is_empty() {
        out.push_str("（暂无登记）\n\n");
    } else {
        out.push_str(&md_table(
            &[
                "卷",
                "差异条数",
                "两印异文",
                "转写偏离",
                "需出注",
                "直接改正",
                "仅登记",
                "待裁定",
            ],
            &summary_rows,
        ));
        out.push('\n');
    }

    let headers = [
        "编号",
        "印刷页",
        "章",
        "位置",
        "初印读法（版本）",
        "重印／再版读法（版本）",
        "默认正确文本（来源）",
        "差异性质",
        "差异来源",
        "处置",
        "状态",
        "凭证",
        "登记与备注",
    ];
    for volume in 1u8..=8 {
        let rows: Vec<&Record> = sorted.iter().filter(|r| r.volume == volume).collect();
        if rows.is_empty() {
            continue;
        }
        out.push_str(&format!("## 卷 {}（{}）\n\n", roman_volume(volume), volume));
        let mut cells = Vec::new();
        for record in rows {
            let evidence = record.evidence.join("；");
            let default_source = if record.default_source == "reprint" {
                "重印／再版"
            } else {
                "初印"
            };
            let mut notes = format!("登记 {}", record.recorded_at);
            if !record.notes.is_empty() {
                notes.push('；');
                notes.push_str(&record.notes);
            }
            cells.push(vec![
                md_code(&record.id),
                md_code(&record.printed_page),
                md_plain(&record.chapter),
                md_plain(&record.locator),
                reading_cell(&record.first),
                reading_cell(&record.reprint),
                format!("{}（{default_source}）", md_code(&record.default_text)),
                classification_label(&record.classification).to_string(),
                comparison_label(&record.comparison_type).to_string(),
                disposition_label(&record.disposition).to_string(),
                status_label(&record.status).to_string(),
                md_plain(&evidence),
                md_plain(&notes),
            ]);
        }
        out.push_str(&md_table(&headers, &cells));
        out.push('\n');
    }
    format!("{}\n", out.trim_end_matches('\n'))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn valid_value() -> Value {
        json!({
            "id": "E-0001",
            "volume": 4,
            "chapter": "Chapter",
            "printed_page": "395",
            "locator": "正文",
            "first_printing": {
                "edition": "1934 first printing",
                "witness": "vol4_1934_spread",
                "text": "Paris, 1547"
            },
            "reprint": {
                "edition": "1960 third printing",
                "witness": "vol4_1960_dli",
                "text": "Paris, 1549"
            },
            "default_text": "Paris, 1549",
            "default_source": "reprint",
            "classification": "slip_typo",
            "annotation_required": false,
            "disposition": "direct_correct",
            "status": "recorded",
            "comparison_type": "printing_variant",
            "evidence": ["页图核验"],
            "recorded_at": "2026-12-22",
            "notes": ""
        })
    }

    fn with(mut value: Value, key: &str, new: Value) -> Value {
        value[key] = new;
        value
    }

    fn codes(value: &Value) -> Vec<String> {
        match parse_record(value) {
            Ok(_) => Vec::new(),
            Err(problems) => problems.into_iter().map(|(code, _)| code).collect(),
        }
    }

    #[test]
    fn accepts_valid_record() {
        let record = parse_record(&valid_value()).unwrap();
        assert_eq!(record.id, "E-0001");
        assert_eq!(record.volume, 4);
        assert_eq!(record.default_text, "Paris, 1549");
    }

    #[test]
    fn rejects_bad_id_and_unknown_field() {
        assert!(codes(&with(valid_value(), "id", json!("X-1"))).contains(&"E_ERRATA_ID".to_string()));
        assert!(codes(&with(valid_value(), "oops", json!(1))).contains(&"E_ERRATA_FIELD".to_string()));
    }

    #[test]
    fn enforces_principle_mapping() {
        let slip_note = with(valid_value(), "disposition", json!("note"));
        assert!(codes(&slip_note).contains(&"E_ERRATA_CLASS".to_string()));
        let mut substantive = valid_value();
        substantive["classification"] = json!("substantive");
        assert!(codes(&substantive).contains(&"E_ERRATA_CLASS".to_string()));
    }

    #[test]
    fn rejects_note_for_non_substantive() {
        let mut value = valid_value();
        value["disposition"] = json!("note");
        value["annotation_required"] = json!(true);
        assert!(codes(&value).contains(&"E_ERRATA_CLASS".to_string()));
    }

    #[test]
    fn accepts_substantive_note() {
        let mut value = valid_value();
        value["classification"] = json!("substantive");
        value["disposition"] = json!("note");
        value["annotation_required"] = json!(true);
        assert!(parse_record(&value).is_ok());
    }

    #[test]
    fn rejects_default_text_mismatch() {
        let value = with(valid_value(), "default_text", json!("Paris, 1548"));
        assert!(codes(&value).contains(&"E_ERRATA_DEFAULT".to_string()));
    }

    #[test]
    fn rejects_same_readings_and_bad_date() {
        let mut value = valid_value();
        value["reprint"]["text"] = json!("Paris, 1547");
        assert!(codes(&value).contains(&"E_ERRATA_FIELD".to_string()));
        let dated = with(valid_value(), "recorded_at", json!("2026-13-40"));
        assert!(codes(&dated).contains(&"E_ERRATA_DATE".to_string()));
    }

    #[test]
    fn unresolved_must_match_between_status_and_disposition() {
        let value = with(valid_value(), "status", json!("unresolved"));
        assert!(codes(&value).contains(&"E_ERRATA_CLASS".to_string()));
    }

    #[test]
    fn renders_sorted_deterministic_markdown() {
        let mut a = parse_record(&valid_value()).unwrap();
        let mut b = a.clone();
        a.id = "E-0002".to_string();
        a.printed_page = "10".to_string();
        a.first.text = "a".to_string();
        a.reprint.text = "b".to_string();
        b.id = "E-0003".to_string();
        b.printed_page = "xii".to_string();
        b.first.text = "c".to_string();
        b.reprint.text = "d".to_string();
        let first = render_markdown(&[b.clone(), a.clone()]);
        let second = render_markdown(&[a, b]);
        assert_eq!(first, second);
        assert!(first.contains("## 卷 IV（4）"));
        let pos_10 = first.find("E-0002").unwrap();
        let pos_xii = first.find("E-0003").unwrap();
        assert!(pos_10 < pos_xii);
    }

    #[test]
    fn md_code_handles_backticks_and_pipes() {
        assert_eq!(md_code(""), "（空）");
        assert_eq!(md_code("a|b"), "`a\\|b`");
        assert_eq!(md_code("`x`"), "`` `x` ``");
    }

    #[test]
    fn jsonl_parsing_reports_bad_lines_and_duplicates() {
        let mut outcome = Outcome::new(json!({}));
        let text = concat!(
            "{\"id\":\"E-0001\",\"volume\":1,\"chapter\":\"c\",\"printed_page\":\"1\",",
            "\"locator\":\"正文\",\"first_printing\":{\"edition\":\"e\",\"witness\":\"w\",\"text\":\"a\"},",
            "\"reprint\":{\"edition\":\"e\",\"witness\":\"w\",\"text\":\"b\"},\"default_text\":\"b\",",
            "\"default_source\":\"reprint\",\"classification\":\"slip_typo\",\"annotation_required\":false,",
            "\"disposition\":\"direct_correct\",\"status\":\"recorded\",\"comparison_type\":\"printing_variant\",\"evidence\":[\"e\"],",
            "\"recorded_at\":\"2026-12-22\",\"notes\":\"\"}\n",
            "not json\n",
            "{\"id\":\"E-0001\",\"volume\":1,\"chapter\":\"c\",\"printed_page\":\"1\",",
            "\"locator\":\"正文\",\"first_printing\":{\"edition\":\"e\",\"witness\":\"w\",\"text\":\"a\"},",
            "\"reprint\":{\"edition\":\"e\",\"witness\":\"w\",\"text\":\"b\"},\"default_text\":\"b\",",
            "\"default_source\":\"reprint\",\"classification\":\"slip_typo\",\"annotation_required\":false,",
            "\"disposition\":\"direct_correct\",\"status\":\"recorded\",\"comparison_type\":\"printing_variant\",\"evidence\":[\"e\"],",
            "\"recorded_at\":\"2026-12-22\",\"notes\":\"\"}\n",
        );
        let records = parse_jsonl(text, &mut outcome);
        assert_eq!(records.len(), 1, "重复 id 只保留首条");
        assert!(outcome.errors.iter().any(|e| e.code == "E_ERRATA_JSON"));
        assert!(outcome.errors.iter().any(|e| e.code == "E_ERRATA_ID"));
    }

    #[test]
    fn check_and_render_on_temp_files() {
        let root = std::env::temp_dir().join(format!("thorndike-errata-io-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(root.join("baseline/errata")).unwrap();
        let record = valid_value();
        fs::write(
            root.join("baseline/errata/errata.jsonl"),
            format!("{}\n", record).replace('\n', "\n"),
        )
        .unwrap();
        let ok = run(
            &ErrataWhat::Check {
                file: Some(PathBuf::from("baseline/errata/errata.jsonl")),
            },
            &root,
        )
        .unwrap();
        assert!(ok.is_ok(), "{:?}", ok.errors);
        assert_eq!(ok.data["records"], 1);

        let rendered = run(
            &ErrataWhat::Render {
                file: Some(PathBuf::from("baseline/errata/errata.jsonl")),
                out: Some(PathBuf::from("baseline/errata/errata.md")),
                check: false,
            },
            &root,
        )
        .unwrap();
        assert!(rendered.is_ok(), "{:?}", rendered.errors);
        assert_eq!(rendered.data["written"], true);
        assert!(root.join("baseline/errata/errata.md").is_file());

        let matches = run(
            &ErrataWhat::Render {
                file: Some(PathBuf::from("baseline/errata/errata.jsonl")),
                out: Some(PathBuf::from("baseline/errata/errata.md")),
                check: true,
            },
            &root,
        )
        .unwrap();
        assert!(matches.is_ok());
        assert_eq!(matches.data["matches"], true);

        let missing = run(
            &ErrataWhat::Render {
                file: Some(PathBuf::from("baseline/errata/errata.jsonl")),
                out: Some(PathBuf::from("baseline/errata/none.md")),
                check: true,
            },
            &root,
        )
        .unwrap();
        assert!(missing.errors.iter().any(|e| e.code == "E_ERRATA_OUT_MISSING"));

        fs::write(root.join("baseline/errata/errata.md"), "手改内容").unwrap();
        let drift = run(
            &ErrataWhat::Render {
                file: Some(PathBuf::from("baseline/errata/errata.jsonl")),
                out: Some(PathBuf::from("baseline/errata/errata.md")),
                check: true,
            },
            &root,
        )
        .unwrap();
        assert!(drift.errors.iter().any(|e| e.code == "E_ERRATA_OUT_DRIFT"));
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn missing_input_file_is_missing_error() {
        let root = std::env::temp_dir().join(format!("thorndike-errata-missing-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(&root).unwrap();
        let err = run(&ErrataWhat::Check { file: None }, &root).unwrap_err();
        assert_eq!(err.exit_code(), 2, "缺输入须 EXIT_INPUT_MISSING");
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn labels_and_roman_volumes_cover_all_variants() {
        for code in [
            "slip_grammar",
            "slip_duplication",
            "slip_omission",
            "slip_typo",
            "substantive",
            "residual_error",
            "typesetting_only",
            "other",
            "bogus",
        ] {
            assert!(!classification_label(code).is_empty());
        }
        for code in ["direct_correct", "note", "record_only", "unresolved", "bogus"] {
            assert!(!disposition_label(code).is_empty());
        }
        for code in ["recorded", "verified", "unresolved", "bogus"] {
            assert!(!status_label(code).is_empty());
        }
        assert_eq!(roman_volume(9), "?");
        assert_eq!(roman_volume(8), "VIII");
        assert_eq!(md_plain("**a** | b"), "**a** \\| b");
    }

    #[test]
    fn validates_more_field_branches() {
        let base = valid_value();
        let mut bad = base.clone();
        bad["volume"] = json!(9);
        assert!(codes(&bad).iter().any(|c| c == "E_ERRATA_FIELD"));
        let mut bad2 = base.clone();
        bad2["first_printing"] = json!("not-object");
        assert!(codes(&bad2).iter().any(|c| c == "E_ERRATA_FIELD"));
        let mut bad3 = base.clone();
        bad3["default_source"] = json!("manuscript");
        assert!(codes(&bad3).iter().any(|c| c == "E_ERRATA_FIELD"));
        let mut bad4 = base.clone();
        bad4["evidence"] = json!([]);
        assert!(codes(&bad4).iter().any(|c| c == "E_ERRATA_FIELD"));
        let mut bad5 = base.clone();
        bad5["classification"] = json!("other");
        bad5["notes"] = json!("");
        assert!(codes(&bad5).iter().any(|c| c == "E_ERRATA_CLASS"));
        let mut bad6 = base.clone();
        bad6["classification"] = json!("typesetting_only");
        bad6["disposition"] = json!("record_only");
        bad6["reprint"]["text"] = json!("same");
        bad6["first_printing"]["text"] = json!("same");
        bad6["default_text"] = json!("same");
        assert!(codes(&bad6).is_empty(), "{:?}", codes(&bad6));
        let mut bad7 = base.clone();
        bad7["status"] = json!("unresolved");
        bad7["disposition"] = json!("note");
        bad7["classification"] = json!("substantive");
        bad7["annotation_required"] = json!(true);
        assert!(codes(&bad7).iter().any(|c| c == "E_ERRATA_CLASS"));
        let mut bad8 = base.clone();
        bad8["recorded_at"] = json!("2026-13-40");
        assert!(codes(&bad8).iter().any(|c| c == "E_ERRATA_DATE"));
    }

    #[test]
    fn comparison_type_rules() {
        // transcription_error：两印同读、仅手滑类；printing_variant：两印须不同。
        let mut same = valid_value();
        same["reprint"]["text"] = json!(same["first_printing"]["text"].as_str().unwrap());
        same["default_text"] = same["first_printing"]["text"].clone();
        same["comparison_type"] = json!("printing_variant");
        assert!(codes(&same).iter().any(|c| c == "E_ERRATA_FIELD"), "{:?}", codes(&same));

        let mut trans = valid_value();
        trans["reprint"]["text"] = trans["first_printing"]["text"].clone();
        trans["default_text"] = trans["first_printing"]["text"].clone();
        trans["comparison_type"] = json!("transcription_error");
        assert!(codes(&trans).is_empty(), "{:?}", codes(&trans));

        let mut bad = valid_value();
        bad["comparison_type"] = json!("substantive_shift");
        assert!(codes(&bad).iter().any(|c| c == "E_ERRATA_FIELD"));

        let mut non_slip = trans.clone();
        non_slip["comparison_type"] = json!("transcription_error");
        non_slip["classification"] = json!("substantive");
        non_slip["disposition"] = json!("note");
        non_slip["annotation_required"] = json!(true);
        assert!(
            codes(&non_slip).iter().any(|c| c == "E_ERRATA_CLASS"),
            "{:?}",
            codes(&non_slip)
        );
    }

    #[test]
    fn comparison_label_and_summary() {
        for code in ["printing_variant", "transcription_error", "", "x"] {
            assert!(!comparison_label(code).is_empty());
        }
        let mut a = valid_value();
        let r: Record = parse_record(&a).unwrap();
        a["comparison_type"] = json!("transcription_error");
        a["reprint"]["text"] = a["first_printing"]["text"].clone();
        a["default_text"] = a["first_printing"]["text"].clone();
        let b: Record = parse_record(&a).unwrap();
        let md = render_markdown(&[r, b]);
        assert!(md.contains("两印异文"));
        assert!(md.contains("转写偏离"));
        assert!(md.contains("差异来源"));
    }
}
