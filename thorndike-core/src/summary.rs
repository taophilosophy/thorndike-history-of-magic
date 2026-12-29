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

/// 转义 Markdown 链接文字中的方括号。
fn esc(text: &str) -> String {
    text.replace('[', r"\[").replace(']', r"\]")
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
fn link_line(pad: &str, text: &str, path: &str) -> String {
    format!("{pad}* [{text}]({path})")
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

/// 执行 `summary build`。
pub fn run(what: &SummaryWhat, root: &Path) -> Result<Outcome, AppError> {
    match what {
        SummaryWhat::Build { check, lang } => {
            let toc_path = root.join("baseline/toc.json");
            let text = crate::util::read_text(&toc_path, &rel(root, &toc_path))?;
            let toc: Value =
                serde_json::from_str(&text).map_err(|e| AppError::Data(format!("toc.json 不是有效 JSON：{e}")))?;
            let pairs = targets(lang.as_deref())?;
            let mut outcome = Outcome::new(serde_json::json!({"written": 0, "matched": 0, "languages": []}));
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
                    if existing.replace("\r\n", "\n") == generated {
                        matched += 1;
                    } else {
                        outcome.err(
                            "E_SUMMARY_BUILD_DRIFT",
                            format!("{rel_path} 与 `toc.json` 生成结果不一致（禁手改，请运行 `summary build`）"),
                        );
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
        assert_eq!(page_suffix(None), "");
        assert_eq!(page_suffix(Some("-")), "");
        assert_eq!(page_suffix(Some("")), "");
        assert_eq!(page_suffix(Some("ix")), " ix");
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
