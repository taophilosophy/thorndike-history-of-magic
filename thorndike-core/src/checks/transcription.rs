//! `check transcription`：原文转写治理检查。
//!
//! 覆盖三类判据：
//! 1. 页级台账（`pages.jsonl`）字段完整、无重页、源哈希与 `sources.json` 一致；
//! 2. `en/` 页锚点顺序、脚注引用/定义配对、脚注键页码归属与正文页界对应；
//! 3. 版式台账（`layout.jsonl`）与页级台账、`en/` 正文的页边段落小标题、脚注分栏、
//!    跨页续接一致性。

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::sync::LazyLock;

use regex::Regex;
use serde_json::{Value, json};

use crate::outcome::{AppError, Outcome};
use crate::util::{collect_files, json_str, json_u64, page_label_kind, read_text, rel};

static MARKER_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"<!--\s*(p|scan)\.([A-Za-z0-9-]+)\s*-->").expect("valid marker regex"));
static FN_REF_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\[\^fn([A-Za-z0-9-]+)\]").expect("valid fn ref regex"));
static FN_DEF_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?m)^\[\^fn([A-Za-z0-9-]+)\]:").expect("valid fn def regex"));
static FN_KEY_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^fn(\d+)-(\d+)$").expect("valid fn key regex"));
static BOLD_LINE_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?m)^\*\*([^*\n]+)\*\*").expect("valid bold line regex"));

/// 版式台账中的页边段落小标题。
#[derive(Debug, Clone)]
struct MarginHeading {
    side: String,
    text: String,
    printed_lines: Vec<String>,
    anchor: String,
}

/// 版式台账中的脚注条目。
#[derive(Debug, Clone)]
struct LayoutFootnote {
    key: String,
    columns: Vec<String>,
    continues_on_next_page: bool,
    continued_from_previous_page: bool,
}

/// 单页版式记录。
#[derive(Debug, Clone)]
struct LayoutPage {
    volume: u64,
    scan_page: u64,
    printed_page: String,
    running_head: Option<(String, String, String)>,
    margin_headings: Vec<MarginHeading>,
    footnote_columns: u8,
    footnotes: Vec<LayoutFootnote>,
}

/// 将按印刷行拆分的页边段落小标题行拼接为完整词句（还原行末连字符断词）。
#[must_use]
pub fn join_printed_lines(lines: &[String]) -> String {
    let mut out = String::new();
    for raw in lines {
        let line = raw.trim();
        if out.is_empty() {
            out.push_str(line);
        } else if out.ends_with('-') {
            out.pop();
            out.push_str(line);
        } else {
            out.push(' ');
            out.push_str(line);
        }
    }
    out
}

/// `sources.json` 中的卷号→目录名与卷号→PDF 哈希映射。
#[derive(Debug, Default)]
struct SourceRegistry {
    folders: BTreeMap<u64, String>,
    hashes: BTreeMap<u64, String>,
}

fn is_safe_segment(value: &str) -> bool {
    !value.is_empty()
        && value != "."
        && value != ".."
        && !value.contains(['/', '\\'])
        && !value.chars().any(char::is_control)
}

/// 从 `sources.json` 读取卷号→目录名、卷号→PDF 哈希映射。
fn load_source_registry(root: &Path) -> Result<SourceRegistry, AppError> {
    let path = root.join("baseline/sources.json");
    let text = read_text(&path, &rel(root, &path))?;
    let doc: Value =
        serde_json::from_str(&text).map_err(|e| AppError::Data(format!("baseline/sources.json 不是有效 JSON: {e}")))?;
    let Some(volumes) = doc.get("volumes").and_then(Value::as_array) else {
        return Err(AppError::Data("baseline/sources.json 缺少 volumes 数组".to_string()));
    };
    let mut registry = SourceRegistry::default();
    for vol in volumes {
        let number = json_u64(vol, "volume");
        let folder = json_str(vol, "folder");
        if number != 0 && is_safe_segment(&folder) {
            registry.folders.insert(number, folder);
        }
        let sha = vol.get("witness").map(|w| json_str(w, "sha256")).unwrap_or_default();
        if number != 0 && !sha.is_empty() {
            registry.hashes.insert(number, sha);
        }
    }
    Ok(registry)
}

/// 判断某卷页级台账是否存在（兼容 `vol<N>` 与 `sources.json` 登记目录名两种命名）。
fn page_ledger_present(root: &Path, volume: u64, folder: Option<&str>) -> bool {
    let base = root.join("baseline/transcription");
    if base.join(format!("vol{volume}")).join("pages.jsonl").is_file() {
        return true;
    }
    folder.is_some_and(|name| is_safe_segment(name) && base.join(name).join("pages.jsonl").is_file())
}

fn folder_to_volume(rel_en: &str, folders: &BTreeMap<u64, String>) -> Option<u64> {
    let rest = rel_en.strip_prefix("en/")?;
    let folder = rest.split('/').next()?;
    folders.iter().find_map(|(num, f)| (f == folder).then_some(*num))
}

/// 页级台账解析结果。
#[derive(Debug, Default)]
struct PageLedgers {
    /// `(卷, 扫描页)` → 印刷页标签。
    scan_map: BTreeMap<(u64, u64), String>,
    /// 卷号 → 该卷已登记的印刷页标签集合。
    by_volume: BTreeMap<u64, BTreeSet<String>>,
    /// 台账总条数。
    total: usize,
}

/// 解析 `pages.jsonl`，返回扫描页键到印刷页码的映射、按卷的印刷页集合与总条数。
fn parse_page_ledgers(
    root: &Path,
    source_hashes: &BTreeMap<u64, String>,
    outcome: &mut Outcome,
) -> Result<PageLedgers, AppError> {
    let mut ledgers = Vec::new();
    collect_files(&root.join("baseline/transcription"), "jsonl", &mut ledgers);
    ledgers.retain(|p| p.file_name().and_then(|s| s.to_str()) == Some("pages.jsonl"));
    ledgers.sort();
    let mut scan_map: BTreeMap<(u64, u64), String> = BTreeMap::new();
    let mut by_volume: BTreeMap<u64, BTreeSet<String>> = BTreeMap::new();
    let mut seen_scan: BTreeSet<(u64, u64)> = BTreeSet::new();
    let mut seen_printed: BTreeSet<(u64, String)> = BTreeSet::new();
    let mut total = 0usize;
    for ledger in &ledgers {
        let rel_ledger = rel(root, ledger);
        let text = read_text(ledger, &rel_ledger)?;
        for (idx, line) in text.lines().enumerate() {
            if line.trim().is_empty() {
                continue;
            }
            let value: Value = serde_json::from_str(line)
                .map_err(|e| AppError::Data(format!("{rel_ledger}:{} 不是有效 JSONL: {e}", idx + 1)))?;
            let volume = json_u64(&value, "volume");
            let scan = json_u64(&value, "scan_page");
            let printed = json_str(&value, "printed_page");
            let status = json_str(&value, "status");
            let source_sha = json_str(&value, "source_sha256");
            if volume == 0 || scan == 0 || printed.is_empty() || source_sha.is_empty() {
                outcome.err(
                    "E_TR_LEDGER_FIELD",
                    format!(
                        "{rel_ledger}:{} 缺少 volume/scan_page/printed_page/source_sha256",
                        idx + 1
                    ),
                );
            }
            if let Some(expected) = source_hashes.get(&volume)
                && !source_sha.is_empty()
                && &source_sha != expected
            {
                outcome.err(
                    "E_TR_LEDGER_SHA",
                    format!("{rel_ledger}:{} 源哈希与 sources.json 不一致", idx + 1),
                );
            }
            if !seen_scan.insert((volume, scan)) {
                outcome.err(
                    "E_TR_LEDGER_DUP_SCAN",
                    format!("{rel_ledger}:{} 重复 scan_page={scan}", idx + 1),
                );
            }
            if !seen_printed.insert((volume, printed.clone())) {
                outcome.err(
                    "E_TR_LEDGER_DUP_PRINTED",
                    format!("{rel_ledger}:{} 重复 printed_page={printed}", idx + 1),
                );
            }
            if !matches!(status.as_str(), "ok" | "unclear" | "missing" | "blank") {
                outcome.err(
                    "E_TR_LEDGER_STATUS",
                    format!("{rel_ledger}:{} 非法页面状态 {status}", idx + 1),
                );
            } else if status != "ok" && status != "blank" {
                outcome.warn(
                    "W_TR_LEDGER_STATUS",
                    format!("{rel_ledger}:{} 页面状态为 {status}", idx + 1),
                );
            }
            if volume != 0 && scan != 0 && !printed.is_empty() {
                scan_map.entry((volume, scan)).or_insert_with(|| printed.clone());
                by_volume.entry(volume).or_default().insert(printed);
            }
            total += 1;
        }
    }
    Ok(PageLedgers {
        scan_map,
        by_volume,
        total,
    })
}

/// 解析一页版式记录为结构化对象。
fn parse_layout_entry(value: &Value) -> Result<LayoutPage, String> {
    let volume = json_u64(value, "volume");
    let scan_page = json_u64(value, "scan_page");
    let printed_page = json_str(value, "printed_page");
    if volume == 0 || scan_page == 0 || printed_page.is_empty() {
        return Err("缺少 volume/scan_page/printed_page".to_string());
    }
    let running_head = match value.get("running_head") {
        Some(Value::Null) | None => None,
        Some(Value::Object(obj)) => {
            let left = obj.get("left").and_then(Value::as_str).unwrap_or_default().to_string();
            let center = obj
                .get("center")
                .and_then(Value::as_str)
                .unwrap_or_default()
                .to_string();
            let right = obj.get("right").and_then(Value::as_str).unwrap_or_default().to_string();
            if left.is_empty() && center.is_empty() && right.is_empty() {
                return Err("running_head 需至少含一段非空（left/center/right 可缺）".to_string());
            }
            Some((left, center, right))
        }
        Some(_) => return Err("running_head 只能为 null 或对象".to_string()),
    };
    let mut margin_headings = Vec::new();
    if let Some(arr) = value.get("margin_headings").and_then(Value::as_array) {
        for note in arr {
            let side = json_str(note, "side");
            let text = json_str(note, "text");
            let anchor = json_str(note, "paragraph_anchor");
            let printed_lines: Vec<String> = note
                .get("printed_lines")
                .and_then(Value::as_array)
                .map(|a| a.iter().filter_map(Value::as_str).map(ToString::to_string).collect())
                .unwrap_or_default();
            if !matches!(side.as_str(), "left" | "right") {
                return Err(format!("margin_headings side 非法: {side}"));
            }
            if text.is_empty() || anchor.is_empty() || printed_lines.is_empty() {
                return Err("margin_headings 缺少 text/paragraph_anchor/printed_lines".to_string());
            }
            if join_printed_lines(&printed_lines) != text {
                return Err(format!(
                    "margin_headings printed_lines 拼接（{}）与 text（{text}）不一致",
                    join_printed_lines(&printed_lines)
                ));
            }
            margin_headings.push(MarginHeading {
                side,
                text,
                printed_lines,
                anchor,
            });
        }
    } else if value.get("margin_headings").is_some() {
        return Err("margin_headings 必须为数组".to_string());
    }
    let footnote_columns_raw = value
        .get("footnote_columns")
        .and_then(Value::as_u64)
        .ok_or_else(|| "缺少 footnote_columns".to_string())?;
    if footnote_columns_raw > 2 {
        return Err(format!("footnote_columns 非法: {footnote_columns_raw}"));
    }
    let footnote_columns = footnote_columns_raw as u8;
    let mut footnotes = Vec::new();
    if let Some(arr) = value.get("footnotes").and_then(Value::as_array) {
        for item in arr {
            let key = json_str(item, "key");
            let columns: Vec<String> = item
                .get("columns")
                .and_then(Value::as_array)
                .map(|a| a.iter().filter_map(Value::as_str).map(ToString::to_string).collect())
                .unwrap_or_default();
            let continues_on_next_page = item
                .get("continues_on_next_page")
                .and_then(Value::as_bool)
                .unwrap_or(false);
            let continued_from_previous_page = item
                .get("continued_from_previous_page")
                .and_then(Value::as_bool)
                .unwrap_or(false);
            footnotes.push(LayoutFootnote {
                key,
                columns,
                continues_on_next_page,
                continued_from_previous_page,
            });
        }
    } else if value.get("footnotes").is_some() {
        return Err("footnotes 必须为数组".to_string());
    }
    Ok(LayoutPage {
        volume,
        scan_page,
        printed_page,
        running_head,
        margin_headings,
        footnote_columns,
        footnotes,
    })
}

/// 校验单页脚注分栏与键格式；返回错误消息列表。
fn validate_footnote_layout(page: &LayoutPage) -> Vec<String> {
    let mut errors = Vec::new();
    if page.footnote_columns == 0 && !page.footnotes.is_empty() {
        errors.push("footnote_columns=0 但 footnotes 非空".to_string());
    }
    let mut seen = BTreeSet::new();
    for note in &page.footnotes {
        if !seen.insert(note.key.clone()) {
            errors.push(format!("页内脚注键重复: {}", note.key));
        }
        let Some(caps) = FN_KEY_RE.captures(&note.key) else {
            errors.push(format!("脚注键格式应为 fn<页>-<序号>: {}", note.key));
            continue;
        };
        if let Ok(page_no) = page.printed_page.parse::<u32>()
            && !note.continued_from_previous_page
            && caps[1].parse::<u32>().ok() != Some(page_no)
        {
            errors.push(format!(
                "脚注键 {} 的页号与印刷页 {} 不一致（且未标记续接）",
                note.key, page.printed_page
            ));
        }
        match page.footnote_columns {
            0 => errors.push(format!("footnote_columns=0 不应有条目 {}", note.key)),
            1 => {
                if note.columns != ["full"] {
                    errors.push(format!("单栏脚注 {} 的 columns 应为 [\"full\"]", note.key));
                }
            }
            2 => {
                let valid = !note.columns.is_empty()
                    && note.columns.iter().all(|c| c == "left" || c == "right")
                    && note.columns.windows(2).all(|w| !(w[0] == "right" && w[1] == "left"))
                    && note.columns.iter().collect::<BTreeSet<_>>().len() == note.columns.len();
                if !valid {
                    errors.push(format!("双栏脚注 {} 的 columns 非法: {:?}", note.key, note.columns));
                }
            }
            _ => {}
        }
    }
    errors
}

/// 读取并校验全部版式台账，与页级台账核对。
fn parse_layout_ledgers(
    root: &Path,
    scan_map: &BTreeMap<(u64, u64), String>,
    outcome: &mut Outcome,
) -> Result<BTreeMap<(u64, u64), LayoutPage>, AppError> {
    let mut files = Vec::new();
    collect_files(&root.join("baseline/transcription"), "jsonl", &mut files);
    files.retain(|p| p.file_name().and_then(|s| s.to_str()) == Some("layout.jsonl"));
    files.sort();
    let mut pages: BTreeMap<(u64, u64), LayoutPage> = BTreeMap::new();
    let mut covered: BTreeSet<(u64, u64)> = BTreeSet::new();
    for file in &files {
        let rel_layout = rel(root, file);
        let text = read_text(file, &rel_layout)?;
        let pages_path = file.with_file_name("pages.jsonl");
        if !pages_path.exists() {
            outcome.err(
                "E_LAYOUT_LEDGER_MISSING",
                format!("{rel_layout}: 同目录缺少 pages.jsonl"),
            );
        }
        for (idx, line) in text.lines().enumerate() {
            if line.trim().is_empty() {
                continue;
            }
            let value: Value = serde_json::from_str(line)
                .map_err(|e| AppError::Data(format!("{rel_layout}:{} 不是有效 JSONL: {e}", idx + 1)))?;
            let page = match parse_layout_entry(&value) {
                Ok(p) => p,
                Err(msg) => {
                    outcome.err("E_LAYOUT_FIELD", format!("{rel_layout}:{} {msg}", idx + 1));
                    continue;
                }
            };
            let key = (page.volume, page.scan_page);
            if pages.contains_key(&key) {
                outcome.err(
                    "E_LAYOUT_DUP",
                    format!("{rel_layout}:{} 重复版式记录 scan_page={}", idx + 1, page.scan_page),
                );
                continue;
            }
            if let Some(expected_printed) = scan_map.get(&key) {
                if expected_printed != &page.printed_page {
                    outcome.err(
                        "E_LAYOUT_PAGE",
                        format!(
                            "{rel_layout}:{} 印刷页 {} 与 pages.jsonl 的 {} 不一致",
                            idx + 1,
                            page.printed_page,
                            expected_printed
                        ),
                    );
                }
                covered.insert(key);
            } else {
                outcome.err(
                    "E_LAYOUT_ORPHAN",
                    format!(
                        "{rel_layout}:{} pages.jsonl 无对应页 volume={} scan_page={}",
                        idx + 1,
                        page.volume,
                        page.scan_page
                    ),
                );
            }
            if let Some((left, center, right)) = &page.running_head {
                let has_page =
                    left == &page.printed_page || center == &page.printed_page || right == &page.printed_page;
                if !has_page {
                    outcome.err(
                        "E_LAYOUT_RUNNING_HEAD",
                        format!("{rel_layout}:{} 页眉各段均未含印刷页 {}", idx + 1, page.printed_page),
                    );
                }
            }
            for msg in validate_footnote_layout(&page) {
                outcome.err("E_LAYOUT_FN", format!("{rel_layout}:{} {msg}", idx + 1));
            }
            pages.insert(key, page);
        }
    }
    for key in scan_map.keys() {
        if !covered.contains(key) {
            outcome.err(
                "E_LAYOUT_MISSING",
                format!("pages.jsonl 页 volume={} scan_page={} 缺少版式台账", key.0, key.1),
            );
        }
    }
    Ok(pages)
}

/// 检查版式记录与 `en/` 正文的对应关系及跨页脚注续接。
fn validate_layout_against_en(
    layouts: &BTreeMap<(u64, u64), LayoutPage>,
    page_slices: &BTreeMap<(u64, String), String>,
    pre_en_volumes: &BTreeSet<u64>,
    outcome: &mut Outcome,
) {
    for page in layouts.values() {
        // D-24 预转写台账（如卷四 p.261 内容形态首例）：该卷 en/ 尚无任何页锚点时，
        // 只校验台账内部一致性，版式与 en 正文的对账待该卷转写启动后再执行。
        if pre_en_volumes.contains(&page.volume) {
            continue;
        }
        let key = (page.volume, page.printed_page.clone());
        let Some(slice) = page_slices.get(&key) else {
            outcome.err(
                "E_LAYOUT_NO_PAGE",
                format!(
                    "版式记录 volume={} scan_page={} 在 en/ 中找不到页锚点 p.{}",
                    page.volume, page.scan_page, page.printed_page
                ),
            );
            continue;
        };
        let en_notes: BTreeSet<String> = BOLD_LINE_RE
            .captures_iter(slice)
            .map(|c| c[1].trim().to_string())
            .collect();
        let layout_notes: BTreeSet<String> = page.margin_headings.iter().map(|n| n.text.clone()).collect();
        if en_notes != layout_notes {
            let missing: Vec<_> = layout_notes.difference(&en_notes).cloned().collect();
            let extra: Vec<_> = en_notes.difference(&layout_notes).cloned().collect();
            outcome.err(
                "E_LAYOUT_MARGIN",
                format!(
                    "p.{} 页边段落小标题集合不一致：版式台账多 {missing:?}，en/ 多 {extra:?}",
                    page.printed_page
                ),
            );
        }
        for note in &page.margin_headings {
            if !slice.contains(&note.anchor) {
                outcome.err(
                    "E_LAYOUT_ANCHOR",
                    format!(
                        "p.{} 页边段落小标题“{}”的段落锚点在 en/ 未找到",
                        page.printed_page, note.text
                    ),
                );
            }
            if !matches!(note.side.as_str(), "left" | "right") {
                outcome.warn(
                    "W_LAYOUT_SIDE",
                    format!("p.{} 页边段落小标题侧别异常", page.printed_page),
                );
            }
            let _ = &note.printed_lines;
        }
        let en_refs: BTreeSet<String> = FN_REF_RE.captures_iter(slice).map(|c| c[1].to_string()).collect();
        let layout_refs: BTreeSet<String> = page
            .footnotes
            .iter()
            .filter(|n| !n.continued_from_previous_page)
            .map(|n| n.key.trim_start_matches("fn").to_string())
            .collect();
        if en_refs != layout_refs {
            outcome.err(
                "E_LAYOUT_FN_SET",
                format!(
                    "p.{} 脚注引用集合与版式台账不一致：en={en_refs:?}，layout={layout_refs:?}",
                    page.printed_page
                ),
            );
        }
        let has_note = |scan: u64, key: &str, flag: fn(&LayoutFootnote) -> bool| {
            layouts
                .get(&(page.volume, scan))
                .is_some_and(|p| p.footnotes.iter().any(|n| n.key == key && flag(n)))
        };
        for note in &page.footnotes {
            if note.continues_on_next_page {
                match page.scan_page.checked_add(1) {
                    Some(next) => {
                        if !has_note(next, &note.key, |n| n.continued_from_previous_page) {
                            outcome.err(
                                "E_LAYOUT_CONT",
                                format!(
                                    "p.{} 脚注 {} 标记继续至下一页，但下一页无对应续接记录",
                                    page.printed_page, note.key
                                ),
                            );
                        }
                    }
                    None => outcome.err(
                        "E_LAYOUT_CONT",
                        format!(
                            "p.{} 脚注 {} 标记继续至下一页，但 scan_page={} 已达上界",
                            page.printed_page, note.key, page.scan_page
                        ),
                    ),
                }
            }
            if note.continued_from_previous_page {
                match page.scan_page.checked_sub(1) {
                    Some(previous) => {
                        if !has_note(previous, &note.key, |n| n.continues_on_next_page) {
                            outcome.err(
                                "E_LAYOUT_CONT",
                                format!(
                                    "p.{} 脚注 {} 标记承接上页，但上一页无对应续出记录",
                                    page.printed_page, note.key
                                ),
                            );
                        }
                    }
                    None => outcome.err(
                        "E_LAYOUT_CONT",
                        format!(
                            "p.{} 脚注 {} 标记承接上页，但 scan_page={} 无上一页",
                            page.printed_page, note.key, page.scan_page
                        ),
                    ),
                }
            }
        }
    }
}

/// 执行原文转写治理检查。
pub fn check(root: &Path) -> Result<Outcome, AppError> {
    let mut outcome = Outcome::new(json!({
        "ledger_entries": 0,
        "layout_entries": 0,
        "en_files": 0,
        "markers": 0,
        "footnote_refs": 0,
        "footnote_defs": 0,
        "margin_headings": 0
    }));
    let registry = load_source_registry(root)?;
    let ledgers = parse_page_ledgers(root, &registry.hashes, &mut outcome)?;
    outcome.data["ledger_entries"] = json!(ledgers.total);
    let layouts = parse_layout_ledgers(root, &ledgers.scan_map, &mut outcome)?;
    outcome.data["layout_entries"] = json!(layouts.len());

    let mut en_files = Vec::new();
    collect_files(&root.join("en"), "md", &mut en_files);
    en_files.sort();
    let mut markers_total = 0usize;
    let mut refs_total = 0usize;
    let mut defs_total = 0usize;
    let mut margin_headings = 0usize;
    let mut markers_by_volume: BTreeMap<u64, BTreeSet<String>> = BTreeMap::new();
    let mut page_slices: BTreeMap<(u64, String), String> = BTreeMap::new();

    if en_files.is_empty() {
        return Err(AppError::Missing("en/ 下无 Markdown 文件".to_string()));
    }
    for file in &en_files {
        let rel_file = rel(root, file);
        let volume = folder_to_volume(&rel_file, &registry.folders);
        let text = read_text(file, &rel_file)?;
        let body_end = FN_DEF_RE.find(&text).map_or(text.len(), |m| m.start());
        let body = &text[..body_end];
        let marker_matches: Vec<_> = MARKER_RE.captures_iter(body).collect();
        let mut labels = Vec::new();
        for cap in &marker_matches {
            let prefix = cap.get(1).map(|m| m.as_str()).unwrap_or("p");
            let raw = cap.get(2).map(|m| m.as_str()).unwrap_or_default();
            let label = if prefix == "scan" {
                format!("scan.{raw}")
            } else {
                raw.to_string()
            };
            labels.push((cap.get(0).expect("RE 捕获组 0").start(), label));
        }
        let mut seen_labels = BTreeSet::new();
        let mut prev_kind: Option<bool> = None;
        let mut prev_num: Option<u32> = None;
        for (_, label) in &labels {
            if !seen_labels.insert(label.clone()) {
                outcome.err("E_TR_PAGE_DUP", format!("{rel_file}: 重复页锚点 p.{label}"));
            }
            let (is_numeric, num) = page_label_kind(label);
            if let (Some(pk), Some(pn), Some(n)) = (prev_kind, prev_num, num)
                && is_numeric == pk
                && n != pn + 1
            {
                outcome.err("E_TR_PAGE_SEQ", format!("{rel_file}: 页锚点不连续 p.{pn} → p.{label}"));
            }
            prev_kind = Some(is_numeric);
            prev_num = num;
            if let Some(vol) = volume {
                markers_by_volume.entry(vol).or_default().insert(label.clone());
            }
        }
        markers_total += labels.len();

        // 生成逐页正文切片（到下一个页锚点为止，末尾页截至脚注定义区之前）。
        for (i, (start, label)) in labels.iter().enumerate() {
            let end = labels.get(i + 1).map_or(body.len(), |(s, _)| *s);
            let slice = body[*start..end].to_string();
            if let Some(vol) = volume {
                let key = (vol, label.clone());
                if page_slices.insert(key, slice.clone()).is_some() {
                    outcome.err(
                        "E_TR_PAGE_DUP",
                        format!("{rel_file}: 跨文件重复页锚点 volume={vol} p.{label}"),
                    );
                }
            }
            // 页内脚注引用键的页号前缀应等于当前阿拉伯数字页号。
            if let Ok(page_no) = label.parse::<u32>() {
                for cap in FN_REF_RE.captures_iter(&slice) {
                    let key = cap[1].to_string();
                    let expected_prefix = format!("{page_no}-");
                    if !key.starts_with(&expected_prefix) {
                        outcome.err(
                            "E_TR_FN_PAGE",
                            format!("{rel_file}: 第 {page_no} 页引用了非本页脚注 [^fn{key}]"),
                        );
                    }
                }
            }
        }
        margin_headings += BOLD_LINE_RE.captures_iter(body).count();

        let mut refs = BTreeSet::new();
        let mut defs = BTreeSet::new();
        let mut def_dups = BTreeSet::new();
        for cap in FN_REF_RE.captures_iter(body) {
            refs.insert(cap[1].to_string());
        }
        for cap in FN_DEF_RE.captures_iter(&text) {
            let label = cap[1].to_string();
            if !FN_KEY_RE.is_match(&format!("fn{label}")) {
                outcome.err(
                    "E_TR_FN_KEY",
                    format!("{rel_file}: 脚注定义键 [^fn{label}] 不符合 fn<页>-<序号>"),
                );
            }
            if !defs.insert(label.clone()) {
                def_dups.insert(label);
            }
        }
        for dup in def_dups {
            outcome.err("E_TR_FN_DUP", format!("{rel_file}: 脚注定义重复 fn{dup}"));
        }
        for r in refs.difference(&defs) {
            outcome.err("E_TR_FN_REF", format!("{rel_file}: 脚注引用 [^fn{r}] 无定义"));
        }
        for d in defs.difference(&refs) {
            outcome.err("E_TR_FN_DEF", format!("{rel_file}: 脚注定义 [^fn{d}] 无引用"));
        }
        refs_total += refs.len();
        defs_total += defs.len();
    }

    // 预转写卷：台账已建（如为内容形态首例建账）但 en/ 尚无任何页锚点。
    let pre_en_volumes: BTreeSet<u64> = ledgers
        .by_volume
        .keys()
        .copied()
        .filter(|vol| !markers_by_volume.contains_key(vol))
        .collect();
    validate_layout_against_en(&layouts, &page_slices, &pre_en_volumes, &mut outcome);

    // 页级台账与 en/ 页锚点全集对账（按卷）；整卷台账缺失单独报告。
    let mut reconcile_volumes: BTreeSet<u64> = ledgers.by_volume.keys().copied().collect();
    reconcile_volumes.extend(markers_by_volume.keys().copied());
    for vol in reconcile_volumes {
        let folder = registry.folders.get(&vol).map(String::as_str);
        let Some(marker_pages) = markers_by_volume.get(&vol) else {
            // D-24：预转写台账（该卷 en/ 尚无页锚点）不报错，记告警提示对账待启。
            if pre_en_volumes.contains(&vol) {
                outcome.warn(
                    "W_TR_LEDGER_PRE_EN",
                    format!("第 {vol} 卷台账已建但 en/ 尚无页锚点（预转写台账，跳过对账）"),
                );
            } else {
                outcome.err(
                    "E_TR_LEDGER_MARKER",
                    format!("第 {vol} 卷台账存在，但 en/ 中无任何页锚点"),
                );
            }
            continue;
        };
        let Some(ledger_pages) = ledgers.by_volume.get(&vol) else {
            if page_ledger_present(root, vol, folder) {
                outcome.err(
                    "E_TR_LEDGER_MARKER",
                    format!("第 {vol} 卷 pages.jsonl 存在但未登记该卷页记录；en/ 锚点为 {marker_pages:?}"),
                );
            } else {
                outcome.err(
                    "E_TR_LEDGER_MISSING",
                    format!(
                        "第 {vol} 卷 en/ 有 {} 个页锚点，但 baseline/transcription/vol{vol}/pages.jsonl 缺失",
                        marker_pages.len()
                    ),
                );
            }
            continue;
        };
        let missing: Vec<_> = ledger_pages.difference(marker_pages).cloned().collect();
        let extra: Vec<_> = marker_pages.difference(ledger_pages).cloned().collect();
        if !missing.is_empty() || !extra.is_empty() {
            outcome.err(
                "E_TR_LEDGER_MARKER",
                format!("第 {vol} 卷 pages.jsonl 与 en/ 页锚点不一致：台账独有 {missing:?}，锚点独有 {extra:?}"),
            );
        }
    }

    outcome.data["en_files"] = json!(en_files.len());
    outcome.data["markers"] = json!(markers_total);
    outcome.data["footnote_refs"] = json!(refs_total);
    outcome.data["footnote_defs"] = json!(defs_total);
    outcome.data["margin_headings"] = json!(margin_headings);
    Ok(outcome)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    fn temp_root(tag: &str) -> std::path::PathBuf {
        let dir = std::env::temp_dir().join(format!("thorndike-tr-{tag}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(dir.join("baseline/transcription/vol1")).unwrap();
        fs::create_dir_all(dir.join("en/Volume_I")).unwrap();
        let manifest = json!({
            "volumes": [{
                "volume": 1,
                "folder": "Volume_I",
                "witness": {"file": "x.pdf", "sha256": "abc", "bytes": 1, "pdf_pages": 2}
            }]
        });
        fs::write(dir.join("baseline/sources.json"), manifest.to_string()).unwrap();
        dir
    }

    fn write_fixture(root: &Path) {
        let ledger = [
            r#"{"volume":1,"scan_page":1,"printed_page":"1","status":"ok","notes":"","source_sha256":"abc"}"#,
            r#"{"volume":1,"scan_page":2,"printed_page":"2","status":"ok","notes":"","source_sha256":"abc"}"#,
        ]
        .join("\n");
        fs::write(root.join("baseline/transcription/vol1/pages.jsonl"), ledger + "\n").unwrap();
        let layout = [
            r#"{"volume":1,"scan_page":1,"printed_page":"1","running_head":null,"margin_headings":[{"side":"right","text":"Aim of this book.","printed_lines":["Aim of","this book."],"paragraph_anchor":"This book aims"}],"footnote_columns":1,"footnotes":[{"key":"fn1-1","columns":["full"]}]}"#,
            r#"{"volume":1,"scan_page":2,"printed_page":"2","running_head":{"left":"2","center":"TITLE","right":"CHAP."},"margin_headings":[{"side":"left","text":"Period covered.","printed_lines":["Period","covered."],"paragraph_anchor":"At first"}],"footnote_columns":2,"footnotes":[{"key":"fn2-1","columns":["left","right"]}]}"#,
        ]
        .join("\n");
        fs::write(root.join("baseline/transcription/vol1/layout.jsonl"), layout + "\n").unwrap();
        let en = "# Chapter\n\n<!-- p.1 -->\n\n**Aim of this book.** This book aims[^fn1-1]\n\n<!-- p.2 -->\n\n**Period covered.** At first[^fn2-1]\n\n[^fn1-1]: note one\n\n[^fn2-1]: note two\n";
        fs::write(root.join("en/Volume_I/01.md"), en).unwrap();
    }

    #[test]
    fn join_printed_lines_restores_hyphenation() {
        let lines = ["does civ-", "ilization", "originate"].map(String::from);
        assert_eq!(join_printed_lines(&lines), "does civilization originate");
        let lines = ["Aim of", "this book."].map(String::from);
        assert_eq!(join_printed_lines(&lines), "Aim of this book.");
    }

    #[test]
    fn valid_fixture_passes() {
        let root = temp_root("valid");
        write_fixture(&root);
        let outcome = check(&root).unwrap();
        assert!(outcome.is_ok(), "{:?}", outcome.errors);
        assert_eq!(outcome.data["ledger_entries"], 2);
        assert_eq!(outcome.data["layout_entries"], 2);
        assert_eq!(outcome.data["markers"], 2);
        assert_eq!(outcome.data["footnote_refs"], 2);
        assert_eq!(outcome.data["margin_headings"], 2);
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn detects_ledger_duplicate_missing_fields_and_hash_mismatch() {
        let root = temp_root("ledgerbad");
        write_fixture(&root);
        let ledger = [
            r#"{"volume":1,"scan_page":1,"printed_page":"1","status":"ok","source_sha256":"WRONG"}"#,
            r#"{"volume":1,"scan_page":1,"printed_page":"1","status":"ok","source_sha256":"abc"}"#,
            r#"{"volume":1,"scan_page":0,"printed_page":"","status":"weird","source_sha256":""}"#,
        ]
        .join("\n");
        fs::write(root.join("baseline/transcription/vol1/pages.jsonl"), ledger + "\n").unwrap();
        let outcome = check(&root).unwrap();
        let codes: Vec<_> = outcome.errors.iter().map(|f| f.code.as_str()).collect();
        assert!(codes.contains(&"E_TR_LEDGER_SHA"));
        assert!(codes.contains(&"E_TR_LEDGER_DUP_SCAN"));
        assert!(codes.contains(&"E_TR_LEDGER_FIELD"));
        assert!(codes.contains(&"E_TR_LEDGER_STATUS"));
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn detects_marker_sequence_dup_and_footnote_mismatch() {
        let root = temp_root("enbad");
        write_fixture(&root);
        let en = "# C\n\n<!-- p.1 -->\n\n**Aim of this book.** This book aims[^fn1-1]\n\n<!-- p.3 -->\n\n**Period covered.** At first[^fn1-2]\n\n[^fn1-1]: one\n";
        fs::write(root.join("en/Volume_I/01.md"), en).unwrap();
        let outcome = check(&root).unwrap();
        let codes: Vec<_> = outcome.errors.iter().map(|f| f.code.as_str()).collect();
        assert!(codes.contains(&"E_TR_PAGE_SEQ"));
        assert!(codes.contains(&"E_TR_FN_REF"));
        assert!(codes.contains(&"E_TR_FN_PAGE"));
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn detects_layout_mismatches() {
        let root = temp_root("layoutbad");
        write_fixture(&root);
        let layout = [
            r#"{"volume":1,"scan_page":1,"printed_page":"1","running_head":null,"margin_headings":[{"side":"right","text":"Wrong text.","printed_lines":["Wrong","text."],"paragraph_anchor":"missing anchor"}],"footnote_columns":1,"footnotes":[{"key":"fn1-9","columns":["full"]}]}"#,
        ]
        .join("\n");
        fs::write(root.join("baseline/transcription/vol1/layout.jsonl"), layout + "\n").unwrap();
        let outcome = check(&root).unwrap();
        let codes: Vec<_> = outcome.errors.iter().map(|f| f.code.as_str()).collect();
        assert!(codes.contains(&"E_LAYOUT_MISSING"));
        assert!(codes.contains(&"E_LAYOUT_MARGIN"));
        assert!(codes.contains(&"E_LAYOUT_ANCHOR"));
        assert!(codes.contains(&"E_LAYOUT_FN_SET"));
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn detects_continuation_link_errors() {
        let root = temp_root("cont");
        write_fixture(&root);
        let layout = [
            r#"{"volume":1,"scan_page":1,"printed_page":"1","running_head":null,"margin_headings":[],"footnote_columns":1,"footnotes":[{"key":"fn1-1","columns":["full"],"continues_on_next_page":true}]}"#,
            r#"{"volume":1,"scan_page":2,"printed_page":"2","running_head":{"left":"2","center":"TITLE","right":"CHAP."},"margin_headings":[],"footnote_columns":2,"footnotes":[{"key":"fn2-1","columns":["left","right"]}]}"#,
        ]
        .join("\n");
        fs::write(root.join("baseline/transcription/vol1/layout.jsonl"), layout + "\n").unwrap();
        let outcome = check(&root).unwrap();
        let codes: Vec<_> = outcome.errors.iter().map(|f| f.code.as_str()).collect();
        assert!(codes.contains(&"E_LAYOUT_CONT"));
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn invalid_ledger_json_is_data_error() {
        let root = temp_root("badjson");
        fs::write(root.join("baseline/transcription/vol1/pages.jsonl"), "{bad\n").unwrap();
        let err = check(&root).unwrap_err();
        assert_eq!(err.exit_code(), 3);
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn missing_volume_ledger_is_reported_when_en_has_markers() {
        let root = temp_root("ledgermissing");
        write_fixture(&root);
        fs::remove_file(root.join("baseline/transcription/vol1/pages.jsonl")).unwrap();
        let outcome = check(&root).unwrap();
        let missing = outcome
            .errors
            .iter()
            .filter(|f| f.code == "E_TR_LEDGER_MISSING")
            .count();
        assert_eq!(missing, 1, "{:?}", outcome.errors);
        assert!(!outcome.errors.iter().any(|f| f.code == "E_TR_LEDGER_MARKER"));
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn folder_named_page_ledger_satisfies_volume_presence() {
        let root = temp_root("folderledger");
        write_fixture(&root);
        let folder = root.join("baseline/transcription/Volume_I");
        fs::create_dir_all(&folder).unwrap();
        fs::rename(
            root.join("baseline/transcription/vol1/pages.jsonl"),
            folder.join("pages.jsonl"),
        )
        .unwrap();
        fs::rename(
            root.join("baseline/transcription/vol1/layout.jsonl"),
            folder.join("layout.jsonl"),
        )
        .unwrap();
        let outcome = check(&root).unwrap();
        assert!(outcome.is_ok(), "{:?}", outcome.errors);
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn missing_sources_registry_is_input_error() {
        let root = temp_root("nosources");
        fs::remove_file(root.join("baseline/sources.json")).unwrap();
        let err = check(&root).unwrap_err();
        assert_eq!(err.exit_code(), 2);
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn invalid_sources_registry_is_data_error() {
        let root = temp_root("badsources");
        fs::write(root.join("baseline/sources.json"), "{not-json").unwrap();
        let err = check(&root).unwrap_err();
        assert_eq!(err.exit_code(), 3);

        fs::write(root.join("baseline/sources.json"), r#"{"volumes":{}}"#).unwrap();
        let err = check(&root).unwrap_err();
        assert_eq!(err.exit_code(), 3);
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn scan_page_upper_bound_does_not_overflow() {
        let root = temp_root("overflow");
        let ledger = format!(
            r#"{{"volume":1,"scan_page":{},"printed_page":"1","status":"ok","source_sha256":"abc"}}"#,
            u64::MAX
        );
        fs::write(root.join("baseline/transcription/vol1/pages.jsonl"), ledger + "\n").unwrap();
        let layout = format!(
            r#"{{"volume":1,"scan_page":{},"printed_page":"1","running_head":null,"margin_headings":[],"footnote_columns":1,"footnotes":[{{"key":"fn1-1","columns":["full"],"continues_on_next_page":true}}]}}"#,
            u64::MAX
        );
        fs::write(root.join("baseline/transcription/vol1/layout.jsonl"), layout + "\n").unwrap();
        let en = "# C\n\n<!-- p.1 -->\n\nText[^fn1-1]\n\n[^fn1-1]: note\n";
        fs::write(root.join("en/Volume_I/01.md"), en).unwrap();
        let outcome = check(&root).unwrap();
        assert!(
            outcome.errors.iter().any(|f| f.code == "E_LAYOUT_CONT"),
            "{:?}",
            outcome.errors
        );
        let _ = fs::remove_dir_all(&root);
    }
    #[test]
    fn rejects_invalid_layout_fields_and_orphan_pages() {
        let root = temp_root("layoutfields");
        write_fixture(&root);
        let layout = [
            r#"{"volume":1,"scan_page":99,"printed_page":"99","running_head":{"left":"99"},"margin_headings":[{"side":"middle","text":"X","printed_lines":["Y"],"paragraph_anchor":"Z"}],"footnote_columns":3,"footnotes":[]}"#,
            r#"{"volume":1,"scan_page":99,"printed_page":"2","running_head":{"left":"3","center":"TITLE","right":"CHAP."},"margin_headings":[{"side":"left","text":"Period covered.","printed_lines":["Period","covered."],"paragraph_anchor":"At first"}],"footnote_columns":2,"footnotes":[{"key":"bad","columns":["right","left"]},{"key":"fn2-1","columns":["middle"]}]}"#,
        ]
        .join("\n");
        fs::write(root.join("baseline/transcription/vol1/layout.jsonl"), layout + "\n").unwrap();
        let outcome = check(&root).unwrap();
        let codes: Vec<_> = outcome.errors.iter().map(|f| f.code.as_str()).collect();
        assert!(codes.contains(&"E_LAYOUT_FIELD"));
        assert!(codes.contains(&"E_LAYOUT_ORPHAN"));
        assert!(codes.contains(&"E_LAYOUT_RUNNING_HEAD"));
        assert!(codes.contains(&"E_LAYOUT_FN"));
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn detects_ledger_marker_set_mismatch() {
        let root = temp_root("ledgermarker");
        write_fixture(&root);
        let ledger = "{\"volume\":1,\"scan_page\":1,\"printed_page\":\"1\",\"status\":\"ok\",\"source_sha256\":\"abc\"}\n{\"volume\":1,\"scan_page\":3,\"printed_page\":\"3\",\"status\":\"unclear\",\"source_sha256\":\"abc\"}\n";
        fs::write(root.join("baseline/transcription/vol1/pages.jsonl"), ledger).unwrap();
        let outcome = check(&root).unwrap();
        let codes: Vec<_> = outcome.errors.iter().map(|f| f.code.as_str()).collect();
        assert!(codes.contains(&"E_TR_LEDGER_MARKER"));
        assert!(outcome.warnings.iter().any(|w| w.code == "W_TR_LEDGER_STATUS"));
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn detects_bad_footnote_definition_key_and_duplicate_definition() {
        let root = temp_root("fnkeys");
        write_fixture(&root);
        let en = "# C\n\n<!-- p.1 -->\n\n**Aim of this book.** Text[^fn1-1][^fnbad]\n\n<!-- p.2 -->\n\n**Period covered.** Text[^fn2-1]\n\n[^fn1-1]: one\n\n[^fn1-1]: dup\n\n[^fn2-1]: two\n\n[^fnbad]: bad\n";
        fs::write(root.join("en/Volume_I/01.md"), en).unwrap();
        let outcome = check(&root).unwrap();
        let codes: Vec<_> = outcome.errors.iter().map(|f| f.code.as_str()).collect();
        assert!(codes.contains(&"E_TR_FN_KEY"));
        assert!(codes.contains(&"E_TR_FN_DUP"));
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn accepts_blank_status_and_two_segment_running_head() {
        let root = temp_root("blanktwo");
        write_fixture(&root);
        let ledger = [
            r#"{"volume":1,"scan_page":1,"printed_page":"1","status":"ok","notes":"","source_sha256":"abc"}"#,
            r#"{"volume":1,"scan_page":2,"printed_page":"2","status":"blank","notes":"","source_sha256":"abc"}"#,
        ]
        .join("\n");
        fs::write(root.join("baseline/transcription/vol1/pages.jsonl"), ledger + "\n").unwrap();
        let layout = [
            r#"{"volume":1,"scan_page":1,"printed_page":"1","running_head":null,"margin_headings":[{"side":"right","text":"Aim of this book.","printed_lines":["Aim of","this book."],"paragraph_anchor":"This book aims"}],"footnote_columns":1,"footnotes":[{"key":"fn1-1","columns":["full"]}]}"#,
            r#"{"volume":1,"scan_page":2,"printed_page":"2","running_head":{"left":"NATURAL HISTORY","center":"","right":"2"},"margin_headings":[{"side":"left","text":"Period covered.","printed_lines":["Period","covered."],"paragraph_anchor":"At first"}],"footnote_columns":2,"footnotes":[{"key":"fn2-1","columns":["left","right"]}]}"#,
        ]
        .join("\n");
        fs::write(root.join("baseline/transcription/vol1/layout.jsonl"), layout + "\n").unwrap();
        let outcome = check(&root).unwrap();
        assert!(outcome.is_ok(), "{:?}", outcome.errors);
        assert_eq!(outcome.data["ledger_entries"], 2);
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn footnote_columns_overflow_wrap_is_rejected() {
        let root = temp_root("colwrap");
        write_fixture(&root);
        let text = fs::read_to_string(root.join("baseline/transcription/vol1/layout.jsonl")).unwrap();
        fs::write(
            root.join("baseline/transcription/vol1/layout.jsonl"),
            text.replace("\"footnote_columns\":1", "\"footnote_columns\":257"),
        )
        .unwrap();
        let outcome = check(&root).unwrap();
        assert!(outcome.errors.iter().any(|f| f.code == "E_LAYOUT_FIELD"));
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn missing_layout_file_entirely_is_flagged_per_page() {
        let root = temp_root("nolayout");
        write_fixture(&root);
        fs::remove_file(root.join("baseline/transcription/vol1/layout.jsonl")).unwrap();
        let outcome = check(&root).unwrap();
        assert_eq!(
            outcome.errors.iter().filter(|f| f.code == "E_LAYOUT_MISSING").count(),
            2
        );
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn cross_directory_duplicate_scan_and_printed_are_caught() {
        let root = temp_root("crossdup");
        write_fixture(&root);
        let dup_dir = root.join("baseline/transcription/vol1-alias");
        fs::create_dir_all(&dup_dir).unwrap();
        let one = r#"{"volume":1,"scan_page":1,"printed_page":"1","status":"ok","source_sha256":"abc"}"#;
        fs::write(dup_dir.join("pages.jsonl"), format!("{one}\n")).unwrap();
        let outcome = check(&root).unwrap();
        let codes: Vec<_> = outcome.errors.iter().map(|f| f.code.as_str()).collect();
        assert!(codes.contains(&"E_TR_LEDGER_DUP_SCAN"), "{codes:?}");
        assert!(codes.contains(&"E_TR_LEDGER_DUP_PRINTED"), "{codes:?}");
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn line_start_footnote_reference_without_colon_does_not_cut_body() {
        let root = temp_root("lstartref");
        write_fixture(&root);
        // 行首 [^fn1-1] 是引用而非定义（定义须带冒号）；旧实现按 "\n[^fn" 定位会在此处
        // 提前截断正文，导致后续 p.2 页锚点与脚注引用全部漏检。
        let en = "# C\n\n<!-- p.1 -->\n\n**Aim of this book.** This book aims\n\n[^fn1-1] 行首引用不是定义\n\n<!-- p.2 -->\n\n**Period covered.** At first[^fn2-1]\n\n[^fn1-1]: one\n\n[^fn2-1]: two\n";
        fs::write(root.join("en/Volume_I/01.md"), en).unwrap();
        let outcome = check(&root).unwrap();
        assert_eq!(outcome.data["markers"], 2);
        assert!(outcome.is_ok(), "{:?}", outcome.errors);
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn non_utf8_ledger_and_empty_en_are_input_errors() {
        let root = temp_root("utf8ledger");
        write_fixture(&root);
        fs::write(root.join("baseline/transcription/vol1/pages.jsonl"), [0xff, 0xfe]).unwrap();
        assert_eq!(check(&root).unwrap_err().exit_code(), 3);

        let root = temp_root("emptyen");
        write_fixture(&root);
        fs::remove_file(root.join("en/Volume_I/01.md")).unwrap();
        assert_eq!(check(&root).unwrap_err().exit_code(), 2);
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn pre_en_volume_layout_is_skipped_only_when_declared() {
        let mut layouts = BTreeMap::new();
        layouts.insert(
            (4, 139),
            LayoutPage {
                volume: 4,
                scan_page: 139,
                printed_page: "261".to_string(),
                running_head: None,
                margin_headings: Vec::new(),
                footnote_columns: 0,
                footnotes: Vec::new(),
            },
        );
        let slices = BTreeMap::new();
        let mut pre = BTreeSet::new();
        pre.insert(4);
        let mut outcome = Outcome::new(json!({}));
        validate_layout_against_en(&layouts, &slices, &pre, &mut outcome);
        assert!(outcome.is_ok(), "{:?}", outcome.errors);
        let mut outcome = Outcome::new(json!({}));
        validate_layout_against_en(&layouts, &slices, &BTreeSet::new(), &mut outcome);
        assert!(outcome.errors.iter().any(|e| e.code == "E_LAYOUT_NO_PAGE"));
    }
}
