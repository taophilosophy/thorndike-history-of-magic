//! `thorndike summary build`：由 `baseline/toc.json` 确定性生成三语 `SUMMARY.md`。
//!
//! ADR-0167：把原 `script/build_summaries.py`（本地草稿区、不入库）的生成逻辑收归工具链，
//! 使 ADR-0163／ADR-0165 的“SUMMARY 由脚本生成、禁手改”在仓库层面有受控实现：
//! 生成幂等、可 `--check` 只读比对、违规入门禁。
//!
//! 行形态三分（ADR-0161）：链接行 `* [题](路径)`、分组行 `* \*题`、注记行 `* 题`；
//! 章下细粒度标题为链接行（ADR-0163）；卷末未列索引与勘误附页入目录（ADR-0165）。

use std::path::Path;

use serde_json::Value;

use crate::outcome::{AppError, Outcome};
use crate::util::rel;

/// 各卷中文卷名（`00_Front_Matter.md` 的链接文字须等于其 H1）。
const VOLS_ZH: [&str; 8] = [
    "第一卷\u{3000}公元最初十三个世纪（上）",
    "第二卷\u{3000}公元最初十三个世纪（下）",
    "第三卷\u{3000}十四与十五世纪（上）",
    "第四卷\u{3000}十四与十五世纪（下）",
    "第五卷\u{3000}十六世纪（上）",
    "第六卷\u{3000}十六世纪（下）",
    "第七卷\u{3000}十七世纪（上）",
    "第八卷\u{3000}十七世纪（下）",
];

/// 各卷英文卷名（卷首页 H1 全称，ADR-0167）。
const VOLS_EN: [&str; 8] = [
    "A History of Magic and Experimental Science, Volume I: During the First Thirteen Centuries of Our Era",
    "A History of Magic and Experimental Science, Volume II: During the First Thirteen Centuries of Our Era",
    "A History of Magic and Experimental Science, Volume III: Fourteenth and Fifteenth Centuries",
    "A History of Magic and Experimental Science, Volume IV: Fourteenth and Fifteenth Centuries",
    "A History of Magic and Experimental Science, Volume V: The Sixteenth Century",
    "A History of Magic and Experimental Science, Volume VI: The Sixteenth Century",
    "A History of Magic and Experimental Science, Volume VII: The Seventeenth Century",
    "A History of Magic and Experimental Science, Volume VIII: The Seventeenth Century",
];

/// 各编中文名（卷一、二）。
const BOOKS_ZH: [&str; 5] = [
    "第一编 罗马帝国",
    "第二编 早期基督教思想",
    "第三编 中世纪早期",
    "第四编 十二世纪",
    "第五编 十三世纪",
];

/// `ru/` 卷首页链接文字。
const FRONT_MATTER_RU: &str =
    "A History of Magic and Experimental Science, Volume I: During the First Thirteen Centuries of Our Era";

/// `ru/` 覆盖的章号区间（卷一第 1–23 章）。
const RU_CHAPTER_MAX: u64 = 23;

/// 转义 Markdown 链接文字中的方括号，并把控制字符（CR/LF/Tab 等）降为空格。
///
/// 2026-12-30 全仓审计 C-03：旧实现只转义 `[]`，标题里的换行会破坏 SUMMARY 列表行，
/// 导致链接静默丢失而 `check summary` 仍绿。此处作纵深防御；生成入口另有
/// [`validate_summary_toc`] 直接拒绝含控制字符的 `toc.json`。
fn esc(text: &str) -> String {
    let sanitized: String = text.chars().map(|c| if c.is_control() { ' ' } else { c }).collect();
    sanitized.replace('[', r"\[").replace(']', r"\]")
}

/// 页码尾缀：无页码则不输出。
fn page_suffix(page: Option<&str>) -> String {
    match page {
        None | Some("-") | Some("") => String::new(),
        Some(p) => format!(" {p}"),
    }
}

/// 从 JSON 对象取字符串字段（缺省或非字符串视为空）。
fn str_field(obj: &Value, key: &str) -> Option<String> {
    obj.get(key).and_then(Value::as_str).map(str::to_string)
}

/// 取条目的非空字符串字段，按优先级尝试多个键。
fn pick(item: &Value, keys: &[&str]) -> Option<String> {
    keys.iter()
        .filter_map(|key| str_field(item, key))
        .find(|s| !s.is_empty())
}

/// 去掉章号前缀：阿拉伯（`2. `）或罗马（`I. `、`XIV. `）数字后接句点。
///
/// en 侧 H1 不含章号（ADR-0167）；前置页、索引、编前言本无编号，函数对其无副作用。
fn strip_leading_number(text: &str) -> &str {
    let trimmed = text.trim_start();
    let digits: String = trimmed.chars().take_while(char::is_ascii_digit).collect();
    if let Some(after) = (!digits.is_empty())
        .then(|| trimmed[digits.len()..].strip_prefix('.'))
        .flatten()
    {
        return after.trim_start();
    }
    // 罗马数字章号：大写 I/V/X/L/C/D/M 序列后接 `.`，且其后为空格（避免误伤 `I.` 开头的正文）。
    let roman: String = trimmed
        .chars()
        .take_while(|c| matches!(c, 'I' | 'V' | 'X' | 'L' | 'C' | 'D' | 'M'))
        .collect();
    if !roman.is_empty() {
        let rest = &trimmed[roman.len()..];
        if let Some(after) = rest.strip_prefix(". ") {
            return after.trim_start();
        }
    }
    text
}

/// 目录条目标题（按语言取值），并附页码尾缀。
///
/// * `zh`：`zh_title`（含中文章号），与 zh 文件 H1 逐字相等。
/// * `en`：`heading` 去章号前缀，与 en 文件 H1 相等（ADR-0167 用户裁定）。
/// * `ru`：取 `ru/` 现有文件 H1（`ru_table`，文件名 → H1），无对应文件回退 `heading`。
fn label(
    lang: &str,
    item: &Value,
    with_page: bool,
    keep_number: bool,
    ru_table: &std::collections::BTreeMap<String, String>,
) -> String {
    let text = if lang == "ru" {
        str_field(item, "path")
            .and_then(|p| p.rsplit('/').next().map(str::to_string))
            .and_then(|name| ru_table.get(&name).cloned())
            .or_else(|| pick(item, &["heading", "title"]))
            .unwrap_or_default()
    } else if lang == "en" {
        let raw = pick(item, &["heading", "title"]).unwrap_or_default();
        // 章 H1 不含原书编号；附录 H1 保留编号（`# 1. Magister Romanus`），故按调用点区分。
        if keep_number {
            raw
        } else {
            strip_leading_number(&raw).to_string()
        }
    } else {
        pick(item, &["zh_title", "heading", "title"]).unwrap_or_default()
    };
    let mut out = esc(&text);
    if with_page {
        out.push_str(&page_suffix(item.get("entry_page").and_then(Value::as_str)));
    }
    out
}

/// 收集 `ru/` 各文件 H1（文件名 → H1 文本），供 `ru` 标题取用。
///
/// 对应 Python 版 `build_summaries.py` 的 `ru_titles()`：`toc.json` 不含俄文题，
/// 俄文题的唯一来源是 `ru/` 现有文件的 H1（ADR-0161 决策 3 的 `ru` 侧）。
/// `ru/` 自 ADR-0161 起为 Book 子目录结构，故**递归**遍历。
fn ru_titles(root: &Path) -> std::collections::BTreeMap<String, String> {
    let mut table = std::collections::BTreeMap::new();
    let mut stack = vec![root.join("ru")];
    while let Some(dir) = stack.pop() {
        let Ok(read_dir) = std::fs::read_dir(&dir) else {
            continue;
        };
        for entry in read_dir.flatten() {
            let path = entry.path();
            if path.is_dir() {
                stack.push(path);
                continue;
            }
            if path.extension().and_then(|e| e.to_str()) != Some("md") {
                continue;
            }
            let Some(name) = path.file_name().and_then(|n| n.to_str()) else {
                continue;
            };
            // `SUMMARY.md` 自身不含条目 H1，跳过。
            if name == "SUMMARY.md" {
                continue;
            }
            let Ok(text) = crate::util::read_text(&path, &rel(root, &path)) else {
                continue;
            };
            if let Some(h1) = crate::checks::summary::first_h1(&text) {
                table.insert(name.to_string(), h1);
            }
        }
    }
    table
}

/// 分组行题（`* \*题`）。
fn group_line(pad: &str, title: &str) -> String {
    format!("{pad}* \\*{}", esc(title))
}

/// 链接行（`* [题](路径)`）。
///
/// 路径中的控制字符直接剔除（纵深防御；正常 `toc.json` 路径不应含控制字符，
/// 生成入口会先用 [`validate_summary_toc`] 拒绝）。
fn link_line(pad: &str, text: &str, path: &str) -> String {
    let path: String = path.chars().filter(|c| !c.is_control()).collect();
    format!("{pad}* [{text}]({path})")
}

/// 去掉生成器写入的 `<!-- summary-links: N -->` 标记（含其后一个空行）。
///
/// 兼容 2026-12-30 之前生成的 SUMMARY：`--check` 对不含标记的旧文件按“无标记版本”比对，
/// 避免升级生成器后所有历史夹具/旧检出因多一行标记而误报漂移；含标记的新文件按原文严格比对。
fn without_links_marker(text: &str) -> String {
    let mut out = String::new();
    let mut skip_blank = false;
    for line in text.lines() {
        if skip_blank && line.is_empty() {
            skip_blank = false;
            continue;
        }
        if line.trim_start().starts_with("<!-- summary-links:") {
            skip_blank = true;
            continue;
        }
        out.push_str(line);
        out.push('\n');
    }
    out
}
///
/// 2026-12-30 全仓审计 C-03：标题或路径含换行时，生成出的 SUMMARY 会多出/拆断列表行，
/// 旧门禁因 `LINK_RE` 失配静默跳过而全绿（实测 727→726/724 条链接丢失）。生成前
/// 直接 fail-closed，错误路径指向具体字段。
fn validate_summary_toc(toc: &Value) -> Result<(), AppError> {
    let mut bad: Vec<String> = Vec::new();
    fn walk(value: &Value, at: &str, bad: &mut Vec<String>) {
        match value {
            Value::String(s) => {
                if s.chars().any(char::is_control) {
                    bad.push(at.to_string());
                }
            }
            Value::Object(map) => {
                for (key, child) in map {
                    walk(child, &format!("{at}.{key}"), bad);
                }
            }
            Value::Array(items) => {
                for (index, child) in items.iter().enumerate() {
                    walk(child, &format!("{at}[{index}]"), bad);
                }
            }
            _ => {}
        }
    }
    walk(toc, "toc", &mut bad);
    if bad.is_empty() {
        Ok(())
    } else {
        Err(AppError::Data(format!(
            "toc.json 含控制字符（CR/LF/Tab）的字段会破坏 SUMMARY 列表结构：{}",
            bad.join("、")
        )))
    }
}

/// 注记行（`* 题`，无链接无 `\*`）。
fn note_line(pad: &str, text: &str) -> String {
    format!("{pad}* {}", esc(text))
}

/// 递归遍历条目，产出 SUMMARY 行。
fn walk(
    lang: &str,
    items: &[Value],
    depth: usize,
    ru_chapter_max: u64,
    ru_table: &std::collections::BTreeMap<String, String>,
    out: &mut String,
) {
    let pad = "  ".repeat(depth);
    for item in items {
        let kind = str_field(item, "kind").unwrap_or_default();
        match kind.as_str() {
            "book" => {
                let title = match (lang, item.get("book").and_then(Value::as_u64)) {
                    ("zh", Some(n)) => BOOKS_ZH.get(n as usize - 1).copied().unwrap_or("").to_string(),
                    _ => pick(item, &["heading"]).unwrap_or_default(),
                };
                out.push_str(&group_line(&pad, &title));
                out.push('\n');
                let children = item.get("children").and_then(Value::as_array);
                if let Some(children) = children {
                    walk(lang, children, depth + 1, ru_chapter_max, ru_table, out);
                }
            }
            "chapter" => {
                let chapter = item.get("chapter").and_then(Value::as_u64).unwrap_or(0);
                if lang == "ru" && chapter > ru_chapter_max {
                    continue;
                }
                let path = str_field(item, "path").unwrap_or_default();
                out.push_str(&link_line(&pad, &label(lang, item, true, false, ru_table), &path));
                out.push('\n');
                let sub_pad = format!("{pad}  ");
                if let Some(sections) = item.get("sections").and_then(Value::as_array) {
                    for sec in sections {
                        let sec_title = match lang {
                            "zh" => pick(sec, &["zh_title", "heading"]),
                            _ => pick(sec, &["heading"]),
                        }
                        .unwrap_or_default();
                        let suffix = page_suffix(sec.get("entry_page").and_then(Value::as_str));
                        match str_field(sec, "path") {
                            // ADR-0163：节标题已独立成文件，作链接行。
                            Some(p) if !p.is_empty() => {
                                out.push_str(&link_line(&sub_pad, &format!("{}{suffix}", esc(&sec_title)), &p));
                            }
                            _ => {
                                out.push_str(&note_line(&sub_pad, &format!("{sec_title}{suffix}")));
                            }
                        }
                        out.push('\n');
                    }
                }
                // 提要：注记行（ADR-0161 决策 1）。
                let synopsis = match lang {
                    "zh" => pick(item, &["zh_synopsis"]),
                    "en" => pick(item, &["synopsis"]),
                    _ => None,
                };
                if let Some(syn) = synopsis {
                    out.push_str(&note_line(&sub_pad, &syn));
                    out.push('\n');
                }
            }
            "front" => {
                if lang == "ru" {
                    continue;
                }
                let path = str_field(item, "path").unwrap_or_default();
                out.push_str(&link_line(&pad, &label(lang, item, true, false, ru_table), &path));
                out.push('\n');
            }
            "foreword" => {
                let path = str_field(item, "path").unwrap_or_default();
                out.push_str(&link_line(&pad, &label(lang, item, true, false, ru_table), &path));
                out.push('\n');
            }
            "appendix_group" => {
                if lang == "ru" {
                    continue;
                }
                let title = pick(item, &["heading"]).unwrap_or_default();
                let title = if lang == "zh" { "附录".to_string() } else { title };
                out.push_str(&group_line(&pad, &title));
                out.push('\n');
                if let Some(apps) = item.get("items").and_then(Value::as_array) {
                    for app in apps {
                        let path = str_field(app, "path").unwrap_or_default();
                        out.push_str(&link_line(
                            &format!("{pad}  "),
                            &label(lang, app, true, true, ru_table),
                            &path,
                        ));
                        out.push('\n');
                    }
                }
            }
            "index_group" => {
                if lang == "ru" {
                    continue;
                }
                let title = pick(item, &["heading"]).unwrap_or_default();
                let title = if lang == "zh" { "索引".to_string() } else { title };
                out.push_str(&group_line(&pad, &title));
                out.push('\n');
                if let Some(idxs) = item.get("items").and_then(Value::as_array) {
                    for idx in idxs {
                        let path = str_field(idx, "path").unwrap_or_default();
                        out.push_str(&link_line(
                            &format!("{pad}  "),
                            &label(lang, idx, true, false, ru_table),
                            &path,
                        ));
                        out.push('\n');
                    }
                }
            }
            "index" => {
                if lang == "ru" {
                    continue;
                }
                let path = str_field(item, "path").unwrap_or_default();
                out.push_str(&link_line(&pad, &label(lang, item, true, false, ru_table), &path));
                out.push('\n');
            }
            "errata" => {
                if lang == "ru" {
                    continue;
                }
                // 卷末勘误附页无印刷页码，链接行不带页码尾缀（ADR-0165）。
                let path = str_field(item, "path").unwrap_or_default();
                out.push_str(&link_line(&pad, &label(lang, item, false, false, ru_table), &path));
                out.push('\n');
            }
            _ => {}
        }
    }
}

/// 由 `toc.json` 生成某一语言的 SUMMARY 全文。
fn build(lang: &str, toc: &Value, ru_table: &std::collections::BTreeMap<String, String>) -> Result<String, AppError> {
    let volumes = toc
        .get("volumes")
        .and_then(Value::as_array)
        .ok_or_else(|| AppError::Data("toc.json 缺少 volumes 数组".to_string()))?;
    let mut out = String::new();
    out.push_str("# Table of contents\n\n");
    let root_link = match lang {
        "zh" => "* [魔法与实验科学史](../README.md)",
        "en" => "* [A History of Magic and Experimental Science](../README.md)",
        _ => "* [README](../README.md)",
    };
    out.push_str(root_link);
    out.push_str("\n\n");
    for vol in volumes {
        let vnum = vol.get("volume").and_then(Value::as_u64).unwrap_or(0);
        if lang == "ru" && vnum != 1 {
            continue;
        }
        let roman = str_field(vol, "roman").unwrap_or_default();
        let (head, group) = match lang {
            "zh" => (format!("## 第{vnum}卷"), format!("第{vnum}卷")),
            "en" => (format!("## Volume {roman}"), format!("Volume {roman}")),
            _ => (format!("## Том {roman}"), format!("Том {roman}")),
        };
        out.push_str(&head);
        out.push_str("\n\n");
        out.push_str(&group_line("", &group));
        out.push_str("\n\n");
        // 卷首页：卷下首个链接行，链接文字须等于该页 H1（ADR-0161 决策 4）。
        let folder = str_field(vol, "folder").unwrap_or_default();
        let fm_path = format!("{folder}/00_Front_Matter.md");
        let fm_label = match lang {
            "zh" => VOLS_ZH.get(vnum as usize - 1).copied().unwrap_or("").to_string(),
            "en" => VOLS_EN.get(vnum as usize - 1).copied().unwrap_or("").to_string(),
            _ => FRONT_MATTER_RU.to_string(),
        };
        out.push_str(&link_line("  ", &esc(&fm_label), &fm_path));
        out.push('\n');
        if let Some(items) = vol.get("items").and_then(Value::as_array) {
            walk(lang, items, 1, RU_CHAPTER_MAX, ru_table, &mut out);
        }
        out.push('\n');
    }
    // 2026-12-30 审计 C-03：写入可核对的链接总数标记，供 `check summary` 对账，
    // 防止换行/手改导致链接静默丢失（标记本身不计入链接）。
    let link_count = out.lines().filter(|line| line.trim_start().starts_with("* [")).count();
    let out = out.replacen(
        "# Table of contents\n\n",
        &format!("# Table of contents\n\n<!-- summary-links: {link_count} -->\n\n"),
        1,
    );
    Ok(format!("{}\n", out.trim_end_matches('\n')))
}

/// `summary` 子命令入口。
#[derive(Debug, Clone, PartialEq, Eq, clap::Subcommand)]
pub enum SummaryWhat {
    /// 由 `baseline/toc.json` 生成三语 SUMMARY（`--check` 只读比对，不写盘）
    Build {
        /// 仅比对既有 SUMMARY 与生成结果，不写盘
        #[arg(long)]
        check: bool,
        /// 只处理指定语言（`en`／`zh`／`ru`；缺省全部）
        #[arg(long)]
        lang: Option<String>,
    },
}

/// 语言及其 SUMMARY 相对路径。
fn targets(lang_filter: Option<&str>) -> Result<Vec<(&'static str, &'static str)>, AppError> {
    const ALL: [(&str, &str); 3] = [
        ("en", "en/SUMMARY.md"),
        ("zh", "zh/SUMMARY.md"),
        ("ru", "ru/SUMMARY.md"),
    ];
    match lang_filter {
        None => Ok(ALL.to_vec()),
        Some(lang) => ALL
            .iter()
            .find(|(code, _)| *code == lang)
            .map(|pair| vec![*pair])
            .ok_or_else(|| AppError::Data(format!("未知语言：{lang}（允许 en／zh／ru）"))),
    }
}

/// 递归收集 `toc.json` 中的全部 `path` 字段（去重后的集合）。
fn collect_paths(value: &Value, out: &mut std::collections::BTreeSet<String>) {
    match value {
        Value::Object(map) => {
            if let Some(path) = map.get("path").and_then(Value::as_str) {
                out.insert(path.to_string());
            }
            for child in map.values() {
                collect_paths(child, out);
            }
        }
        Value::Array(items) => {
            for item in items {
                collect_paths(item, out);
            }
        }
        _ => {}
    }
}

/// 复算 `toc.json` 自报计数并与实测比对（ADR-0168）。
///
/// 背景：`structure.paths_count`、`structure.section_files_count` 长期为手写台账值，
/// 从未被工具复算；实测已多次出现偏差（如 `paths_count` 记 352、实测 351）。
/// 本函数把两个计数变为**可复算断言**：只在 `--check` 时执行，只读不写。
///
/// 口径：
/// * `paths_count`：`volumes` 树内全部 `path` 字段的**去重**条数（含 `.md` 与非 `.md` 目录路径）。
/// * `section_files_count`：`volumes` 树内带 `sections` 数组的章条目所生成的节文件总数
///   （即所有 `sections[]` 深度最细粒度的 `.md` 条目数）。
fn check_structure_counts(toc: &Value, outcome: &mut Outcome) {
    let Some(structure) = toc.get("structure").and_then(Value::as_object) else {
        outcome.err("E_TOC_STRUCTURE_MISSING", "`toc.json` 缺少 `structure` 对象");
        return;
    };
    let volumes = toc.get("volumes").cloned().unwrap_or(Value::Null);

    let mut paths = std::collections::BTreeSet::new();
    collect_paths(&volumes, &mut paths);
    let actual_paths = paths.len() as u64;

    let declared_paths = structure.get("paths_count").and_then(Value::as_u64);
    match declared_paths {
        Some(d) if d == actual_paths => {}
        Some(d) => outcome.err(
            "E_TOC_PATHS_COUNT",
            format!(
                "`structure.paths_count` 记 {d}，实测 `volumes` 树内去重 path = {actual_paths}（差 {}）",
                i128::from(d) - i128::from(actual_paths)
            ),
        ),
        None => outcome.err(
            "E_TOC_PATHS_COUNT",
            format!("`structure.paths_count` 缺失或非无符号整数；实测 = {actual_paths}"),
        ),
    }

    let actual_sections = count_section_files(&volumes);
    let declared_sections = structure.get("section_files_count").and_then(Value::as_u64);
    match declared_sections {
        Some(d) if d == actual_sections => {}
        Some(d) => outcome.err(
            "E_TOC_SECTION_FILES",
            format!("`structure.section_files_count` 记 {d}，实测节文件 = {actual_sections}"),
        ),
        None => outcome.err(
            "E_TOC_SECTION_FILES",
            format!("`structure.section_files_count` 缺失或非无符号整数；实测 = {actual_sections}"),
        ),
    }

    // 2026-12-30 审计 D-01：`max_path_len` 也是手写台账值，按 `volumes` 树内 path 的字符数复算。
    // 缺失只告警（兼容历史 toc 夹具），声明值与实测不符即硬错。
    let actual_max_len = paths.iter().map(|p| p.chars().count() as u64).max().unwrap_or(0);
    let declared_max = structure.get("max_path_len").and_then(Value::as_u64);
    match declared_max {
        Some(d) if d == actual_max_len => {}
        Some(d) => outcome.err(
            "E_TOC_MAX_PATH_LEN",
            format!("`structure.max_path_len` 记 {d}，实测 `volumes` 树内最长 path = {actual_max_len}"),
        ),
        None => outcome.warn(
            "W_TOC_MAX_PATH_LEN_MISSING",
            format!("`structure.max_path_len` 缺失；实测最长 path = {actual_max_len}"),
        ),
    }

    outcome.data["structure_counts"] = serde_json::json!({
        "paths_count": {"declared": declared_paths, "actual": actual_paths},
        "section_files_count": {"declared": declared_sections, "actual": actual_sections},
        "max_path_len": {"declared": declared_max, "actual": actual_max_len},
    });
}

/// 统计 `volumes` 树中的最细粒度节文件数（带 `sections` 的章条目下、无再下级 `sections` 的条目）。
///
/// `sections` 数组由本函数单独下钻，故遍历其余字段时跳过该键，避免重复计数。
fn count_section_files(value: &Value) -> u64 {
    let mut count = 0u64;
    if let Value::Object(map) = value {
        if let Some(sections) = map.get("sections").and_then(Value::as_array) {
            for section in sections {
                let has_children = section
                    .as_object()
                    .and_then(|o| o.get("sections"))
                    .and_then(Value::as_array)
                    .is_some_and(|a| !a.is_empty());
                if has_children {
                    count += count_section_files(section);
                } else if section
                    .as_object()
                    .and_then(|o| o.get("path"))
                    .and_then(Value::as_str)
                    .is_some_and(|p| p.ends_with(".md"))
                {
                    count += 1;
                }
            }
        }
        for (key, child) in map {
            if key != "sections" {
                count += count_section_files(child);
            }
        }
    } else if let Value::Array(items) = value {
        for item in items {
            count += count_section_files(item);
        }
    }
    count
}

/// 执行 `summary build`。
pub fn run(what: &SummaryWhat, root: &Path) -> Result<Outcome, AppError> {
    match what {
        SummaryWhat::Build { check, lang } => {
            let toc_path = root.join("baseline/toc.json");
            let text = crate::util::read_text(&toc_path, &rel(root, &toc_path))?;
            let toc: Value =
                serde_json::from_str(&text).map_err(|e| AppError::Data(format!("toc.json 不是有效 JSON：{e}")))?;
            validate_summary_toc(&toc)?;
            let pairs = targets(lang.as_deref())?;
            let mut outcome = Outcome::new(serde_json::json!({"written": 0, "matched": 0, "languages": []}));
            // ADR-0168：`--check` 时复算 `toc.json` 自报结构计数，杜绝手写台账漂移。
            // 不限语言（`--lang` 也照常执行），因计数与语言无关；写盘路径不校验。
            if *check {
                check_structure_counts(&toc, &mut outcome);
            }
            let mut written = 0usize;
            let mut matched = 0usize;
            let mut langs = Vec::new();
            for (code, rel_path) in pairs {
                let path = root.join(rel_path);
                // `--check` 时只比对**存在**的 SUMMARY（ADR-0167）：
                // 未建 en／ru 的语言不因缺文件而失败；`summary build` 才创建它们。
                if *check && !path.is_file() {
                    continue;
                }
                let ru_table = ru_titles(root);
                let generated = build(code, &toc, &ru_table)?;
                if *check {
                    let existing = match crate::util::read_text(&path, &rel(root, &path)) {
                        Ok(existing) => existing,
                        Err(_) => {
                            outcome.err("E_SUMMARY_BUILD_MISSING", format!("缺少 {rel_path}"));
                            continue;
                        }
                    };
                    if existing.contains("<!-- summary-links:") {
                        if existing.replace("\r\n", "\n") == generated {
                            matched += 1;
                        } else {
                            outcome.err(
                                "E_SUMMARY_BUILD_DRIFT",
                                format!("{rel_path} 与 `toc.json` 生成结果不一致（禁手改，请运行 `summary build`）"),
                            );
                        }
                    } else {
                        // 兼容旧生成物（无标记行）：按去掉标记的生成结果比对。
                        let legacy = without_links_marker(&generated);
                        if existing.replace("\r\n", "\n") == legacy {
                            matched += 1;
                        } else {
                            outcome.err(
                                "E_SUMMARY_BUILD_DRIFT",
                                format!("{rel_path} 与 `toc.json` 生成结果不一致（禁手改，请运行 `summary build`）"),
                            );
                        }
                    }
                } else {
                    crate::util::write_atomic(&path, generated.as_bytes())
                        .map_err(|e| AppError::Data(format!("写入 {rel_path} 失败：{e}")))?;
                    written += 1;
                }
                langs.push(code);
            }
            outcome.data["written"] = serde_json::json!(written);
            outcome.data["matched"] = serde_json::json!(matched);
            outcome.data["languages"] = serde_json::json!(langs);
            Ok(outcome)
        }
    }
}

/// 供测试与 `--check` 使用：生成并返回全文。
#[cfg(test)]
fn build_for(lang: &str, toc: &Value) -> String {
    build(lang, toc, &std::collections::BTreeMap::new()).expect("build")
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn toc() -> Value {
        json!({
          "structure": {
            "paths_count": 5,
            "section_files_count": 1
          },
          "volumes": [
            {
              "volume": 1, "roman": "I", "folder": "Vol_I",
              "items": [
                {"kind": "front", "heading": "PREFACE", "zh_title": "序言", "entry_page": "ix", "path": "Vol_I/Preface.md"},
                {"kind": "book", "book": 1, "heading": "BOOK I. THE ROMAN EMPIRE", "title": "x",
                 "children": [
                    {"kind": "foreword", "heading": "Foreword", "zh_title": "前言", "entry_page": "39", "path": "Vol_I/Book_I/00_Foreword.md"},
                    {"kind": "chapter", "chapter": 2, "heading": "2. Pliny's Natural History", "zh_title": "第二章 普林尼的《自然史》",
                     "entry_page": "41", "path": "Vol_I/Book_I/02_Plinys/00_Plinys.md",
                     "sections": [
                        {"heading": "I. Its Place", "zh_title": "一、地位", "entry_page": "42", "path": "Vol_I/Book_I/02_Plinys/I_Its_Place.md"}
                     ],
                     "synopsis": "About Pliny.", "zh_synopsis": "论普林尼。"}
                 ]},
                {"kind": "index_group", "heading": "INDICES:", "items": [
                    {"kind": "index", "heading": "General", "zh_title": "总索引", "entry_page": "783", "path": "Vol_I/Indices/General.md"}
                ]}
              ]
            }
          ]
        })
    }

    #[test]
    fn builds_three_line_forms_and_section_links() {
        let t = toc();
        let en = build_for("en", &t);
        assert!(en.starts_with("# Table of contents\n"));
        assert!(en.contains("* [A History of Magic and Experimental Science, Volume I: During the First Thirteen Centuries of Our Era](Vol_I/00_Front_Matter.md)"));
        assert!(en.contains("* \\*Volume I"));
        assert!(en.contains("* [PREFACE ix](Vol_I/Preface.md)"));
        assert!(en.contains("  * \\*BOOK I. THE ROMAN EMPIRE"));
        assert!(en.contains("    * [Foreword 39](Vol_I/Book_I/00_Foreword.md)"));
        // en 章链接去原书编号（与 en 文件 H1 相等，ADR-0167）。
        assert!(en.contains("    * [Pliny's Natural History 41](Vol_I/Book_I/02_Plinys/00_Plinys.md)"));
        assert!(!en.contains("2. Pliny's Natural History"), "en 不应保留章号前缀");
        // 节标题为链接行（ADR-0163），提要为注记行。
        assert!(en.contains("      * [I. Its Place 42](Vol_I/Book_I/02_Plinys/I_Its_Place.md)"));
        assert!(en.contains("      * About Pliny."));
        assert!(en.contains("  * \\*INDICES:"));
        assert!(en.contains("    * [General 783](Vol_I/Indices/General.md)"));
    }

    #[test]
    fn zh_uses_chinese_titles_and_group_words() {
        let t = toc();
        let zh = build_for("zh", &t);
        assert!(zh.contains("* [魔法与实验科学史](../README.md)"));
        assert!(zh.contains("## 第1卷"));
        assert!(zh.contains("* \\*第1卷"));
        assert!(zh.contains("* [第一卷\u{3000}公元最初十三个世纪（上）](Vol_I/00_Front_Matter.md)"));
        assert!(zh.contains("  * \\*第一编 罗马帝国"));
        assert!(zh.contains("[第二章 普林尼的《自然史》 41](Vol_I/Book_I/02_Plinys/00_Plinys.md)"));
        assert!(zh.contains("      * [一、地位 42](Vol_I/Book_I/02_Plinys/I_Its_Place.md)"));
        assert!(zh.contains("      * 论普林尼。"));
        assert!(zh.contains("  * \\*索引"));
        assert!(zh.contains("    * [总索引 783](Vol_I/Indices/General.md)"));
    }

    #[test]
    fn ru_limits_to_volume_one_and_chapters_1_to_23() {
        let mut t = toc();
        // 追加第 24 章与第二卷，ru 均应跳过。
        t["volumes"][0]["items"][1]["children"].as_array_mut().unwrap().push(
            json!({"kind": "chapter", "chapter": 24, "heading": "24. X", "entry_page": "1", "path": "Vol_I/24_X.md"}),
        );
        t["volumes"]
            .as_array_mut()
            .unwrap()
            .push(json!({"volume": 2, "roman": "II", "folder": "Vol_II", "items": []}));
        let ru = build_for("ru", &t);
        assert!(ru.contains("* [README](../README.md)"));
        assert!(ru.contains("## Том I"));
        assert!(!ru.contains("24. X"));
        assert!(!ru.contains("Том II"));
        assert!(!ru.contains("INDICES"), "ru 不列索引分组");
        assert!(!ru.contains("PREFACE"), "ru 不列前置页");
    }

    #[test]
    fn errata_line_has_no_page_suffix() {
        let t = json!({"volumes": [{"volume": 4, "roman": "IV", "folder": "Vol_IV", "items": [
            {"kind": "errata", "heading": "ERRATA AND ADDENDA", "zh_title": "勘误与增补", "entry_page": null, "path": "Vol_IV/Errata.md"}
        ]}]});
        let en = build_for("en", &t);
        assert!(en.contains("* [ERRATA AND ADDENDA](Vol_IV/Errata.md)"));
        let zh = build_for("zh", &t);
        assert!(zh.contains("* [勘误与增补](Vol_IV/Errata.md)"));
    }

    #[test]
    fn escaping_and_page_suffix_edge_cases() {
        assert_eq!(esc("a[b]c"), r"a\[b\]c");
        assert_eq!(esc("a\nb"), "a b");
        assert_eq!(page_suffix(None), "");
        assert_eq!(page_suffix(Some("-")), "");
        assert_eq!(page_suffix(Some("")), "");
        assert_eq!(page_suffix(Some("ix")), " ix");
    }

    #[test]
    fn rejects_toc_strings_with_control_chars() {
        let mut t = toc();
        t["volumes"][0]["items"][0]["zh_title"] = json!("序言\n* [注入](Vol_I/Evil.md)");
        let err = validate_summary_toc(&t).expect_err("含换行的标题必须被拒绝");
        assert_eq!(err.exit_code(), 3);
        assert!(err.message().contains("zh_title"), "{}", err.message());
        let mut t2 = toc();
        t2["volumes"][0]["items"][0]["path"] = json!("Vol_I/Preface.md\n注入");
        let err2 = validate_summary_toc(&t2).expect_err("含换行的路径必须被拒绝");
        assert!(err2.message().contains("path"), "{}", err2.message());
    }

    #[test]
    fn build_is_deterministic() {
        let t = toc();
        let a = build_for("en", &t);
        let b = build_for("en", &t);
        assert_eq!(a, b);
    }

    #[test]
    fn unknown_language_is_data_error() {
        let err = targets(Some("fr")).unwrap_err();
        assert_eq!(err.exit_code(), 3);
        assert_eq!(targets(None).unwrap().len(), 3);
        assert_eq!(targets(Some("zh")).unwrap().len(), 1);
    }

    #[test]
    fn missing_toc_is_missing_input() {
        let dir = std::env::temp_dir().join(format!("thorndike-sumbuild-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let err = run(
            &SummaryWhat::Build {
                check: true,
                lang: None,
            },
            &dir,
        )
        .unwrap_err();
        assert_eq!(err.exit_code(), 2);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn structure_counts_accept_matching_declarations() {
        let mut outcome = Outcome::new(json!({}));
        check_structure_counts(&toc(), &mut outcome);
        assert!(outcome.is_ok(), "{:?}", outcome.errors);
        assert_eq!(outcome.data["structure_counts"]["paths_count"]["declared"], 5);
        assert_eq!(outcome.data["structure_counts"]["paths_count"]["actual"], 5);
        assert_eq!(outcome.data["structure_counts"]["section_files_count"]["actual"], 1);
    }

    #[test]
    fn structure_counts_reject_paths_drift() {
        let mut t = toc();
        t["structure"]["paths_count"] = json!(6);
        let mut outcome = Outcome::new(json!({}));
        check_structure_counts(&t, &mut outcome);
        let failure = outcome
            .errors
            .iter()
            .find(|f| f.code == "E_TOC_PATHS_COUNT")
            .expect("应报 paths_count 漂移");
        assert!(failure.message.contains("记 6"), "{}", failure.message);
        assert!(
            failure.message.contains("实测 `volumes` 树内去重 path = 5"),
            "{}",
            failure.message
        );
    }

    #[test]
    fn structure_counts_reject_section_files_drift() {
        let mut t = toc();
        t["structure"]["section_files_count"] = json!(2);
        let mut outcome = Outcome::new(json!({}));
        check_structure_counts(&t, &mut outcome);
        assert!(outcome.errors.iter().any(|f| f.code == "E_TOC_SECTION_FILES"));
    }

    #[test]
    fn structure_counts_reject_missing_declarations() {
        let mut t = toc();
        t["structure"] = json!({});
        let mut outcome = Outcome::new(json!({}));
        check_structure_counts(&t, &mut outcome);
        assert!(outcome.errors.iter().any(|f| f.code == "E_TOC_PATHS_COUNT"));
        assert!(outcome.errors.iter().any(|f| f.code == "E_TOC_SECTION_FILES"));
    }

    #[test]
    fn structure_counts_require_structure_object() {
        let mut t = toc();
        t.as_object_mut().unwrap().remove("structure");
        let mut outcome = Outcome::new(json!({}));
        check_structure_counts(&t, &mut outcome);
        assert!(outcome.errors.iter().any(|f| f.code == "E_TOC_STRUCTURE_MISSING"));
    }

    #[test]
    fn structure_counts_count_nested_sections_and_dedupe_paths() {
        // 两级 sections：最细粒度两节计入 section_files_count；
        // 重复的 path 只计一次（含非 .md 目录路径一并计入 paths_count）。
        let t = json!({
          "structure": {"paths_count": 6, "section_files_count": 3},
          "volumes": [{
            "folder": "Vol", "path": "Vol",
            "items": [{
              "kind": "chapter", "path": "Vol/C.md",
              "sections": [
                {"heading": "I", "path": "Vol/C/I.md"},
                {"heading": "II", "path": "Vol/C/II",
                 "sections": [
                   {"heading": "A", "path": "Vol/C/II/A.md"},
                   {"heading": "B", "path": "Vol/C/II/B.md"}
                 ]}
              ]
            }, {"kind": "front", "path": "Vol/C.md"}]
          }]
        });
        let mut outcome = Outcome::new(json!({}));
        check_structure_counts(&t, &mut outcome);
        assert!(outcome.is_ok(), "{:?}", outcome.errors);
        // path 集合：Vol, Vol/C.md, Vol/C/I.md, Vol/C/II, Vol/C/II/A.md, Vol/C/II/B.md = 6
        // （中间层目录 `Vol/C/II` 也是 path，按 paths_count 口径计入）。
        assert_eq!(outcome.data["structure_counts"]["paths_count"]["actual"], 6);
        // 最细粒度节：I.md、A.md、B.md = 3（中间层 Vol/C/II 不是 .md 且带子级，不计）。
        assert_eq!(outcome.data["structure_counts"]["section_files_count"]["actual"], 3);
    }

    #[test]
    fn structure_counts_reject_max_path_len_drift() {
        let mut t = toc();
        t["structure"]["max_path_len"] = json!(1);
        let mut outcome = Outcome::new(json!({}));
        check_structure_counts(&t, &mut outcome);
        assert!(outcome.errors.iter().any(|f| f.code == "E_TOC_MAX_PATH_LEN"));
        // 缺失时只告警，不阻断历史夹具。
        let mut t2 = toc();
        t2["structure"].as_object_mut().unwrap().remove("max_path_len");
        let mut outcome2 = Outcome::new(json!({}));
        check_structure_counts(&t2, &mut outcome2);
        assert!(outcome2.is_ok());
        assert!(outcome2.warnings.iter().any(|f| f.code == "W_TOC_MAX_PATH_LEN_MISSING"));
    }

    #[test]
    fn writes_and_then_check_matches() {
        let dir = std::env::temp_dir().join(format!("thorndike-sumbuild-w-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("baseline")).unwrap();
        std::fs::create_dir_all(dir.join("en")).unwrap();
        std::fs::create_dir_all(dir.join("zh")).unwrap();
        std::fs::create_dir_all(dir.join("ru")).unwrap();
        let t = toc();
        std::fs::write(dir.join("baseline/toc.json"), serde_json::to_string(&t).unwrap()).unwrap();
        let wrote = run(
            &SummaryWhat::Build {
                check: false,
                lang: None,
            },
            &dir,
        )
        .unwrap();
        assert_eq!(wrote.data["written"], 3);
        let checked = run(
            &SummaryWhat::Build {
                check: true,
                lang: None,
            },
            &dir,
        )
        .unwrap();
        assert!(checked.is_ok(), "{:?}", checked.errors);
        assert_eq!(checked.data["matched"], 3);
        // 手改后 --check 必须报漂移。
        std::fs::write(dir.join("en/SUMMARY.md"), "# Table of contents\n\n手改\n").unwrap();
        let drift = run(
            &SummaryWhat::Build {
                check: true,
                lang: Some("en".to_string()),
            },
            &dir,
        )
        .unwrap();
        assert!(drift.errors.iter().any(|f| f.code == "E_SUMMARY_BUILD_DRIFT"));
        let _ = std::fs::remove_dir_all(&dir);
    }
}
