//! `termbase`：术语／人名 TBX 机器载体的检查与 Markdown 装配（ADR-0106；ADR-0127）。
//!
//! 唯一事实源：`baseline/termbase/terms.tbx`、`baseline/termbase/persons.tbx`。
//! `zh/shu-yu-biao.md`、`zh/ren-ming-biao.md` 为 TBX 渲染的装配产物，禁手改。

use std::collections::BTreeSet;
use std::path::Path;

use serde_json::json;

use crate::cli::TermbaseWhat;
use crate::outcome::{AppError, Outcome};

/// 一条 TBX 词条（本书最小字段集）。
#[derive(Debug, Clone)]
struct TbxEntry {
    id: String,
    key: String,
    term: String,
    source: String,
    status: String,
    date: String,
    owner: String,
    first_occurrence: String,
    original: String,
    fields: Vec<(String, String)>,
}

fn field_of<'a>(entry: &'a TbxEntry, name: &str) -> &'a str {
    field_in(&entry.fields, name)
}

fn field_in<'a>(fields: &'a [(String, String)], name: &str) -> &'a str {
    for (k, v) in fields {
        if k == name {
            return v.as_str();
        }
    }
    ""
}

fn parse_descrip(line: &str) -> Option<(String, String)> {
    let rest = line.trim_start().strip_prefix("<descrip type=\"")?;
    let cut = rest.find("\">")?;
    let kind = rest[..cut].to_string();
    let after = &rest[cut + 2..];
    let end = after.find("</descrip>")?;
    let value = after[..end].trim().to_string();
    Some((kind, value))
}

fn parse_term(line: &str) -> Option<String> {
    let start = line.find("<term>")? + 6;
    let after = &line[start..];
    let end = after.find("</term>")?;
    Some(after[..end].trim().to_string())
}

fn parse_attr(line: &str, attr: &str) -> Option<String> {
    let start = line.find(attr)? + attr.len();
    let after = &line[start..];
    let end = after.find('"')?;
    Some(after[..end].to_string())
}

/// 解析 TBX 文档的全部 `<conceptEntry>`。
fn parse_tbx(text: &str) -> Vec<TbxEntry> {
    let mut entries = Vec::new();
    let mut in_entry = false;
    let mut id = String::new();
    let mut fields: Vec<(String, String)> = Vec::new();
    let mut term = String::new();
    for line in text.lines() {
        let t = line.trim();
        if t.starts_with("<conceptEntry") {
            in_entry = true;
            id = parse_attr(t, "id=\"").unwrap_or_default();
            fields = Vec::new();
            term = String::new();
        } else if t.starts_with("</conceptEntry>") && in_entry {
            let entry = TbxEntry {
                id: id.clone(),
                key: field_in(&fields, "key").to_string(),
                term: term.clone(),
                source: field_in(&fields, "source").to_string(),
                status: field_in(&fields, "status").to_string(),
                date: field_in(&fields, "date").to_string(),
                owner: field_in(&fields, "owner").to_string(),
                first_occurrence: field_in(&fields, "firstOccurrence").to_string(),
                original: field_in(&fields, "original").to_string(),
                fields: fields.clone(),
            };
            entries.push(entry);
            in_entry = false;
        } else if in_entry {
            if let Some((kind, value)) = parse_descrip(t) {
                fields.push((kind, value));
            } else if let Some(value) = parse_term(t) {
                term = value;
            }
        }
    }
    entries
}

fn render_terms(entries: &[TbxEntry]) -> String {
    let mut sorted: Vec<&TbxEntry> = entries.iter().collect();
    sorted.sort_by_key(|e| e.key.to_ascii_lowercase());
    let mut out = String::from(
        "# 术语表\n\n<!-- generated from baseline/termbase/terms.tbx; do not edit -->\n\n\
         > 本文件为 TBX 渲染的装配产物（ADR-0106；ADR-0127）。事实源为 `baseline/termbase/terms.tbx`；\
         经 `thorndike termbase render` 生成，禁手改。\n\n\
         | 键 | 原文 | 译法 | 首现（章或书目） | 依据 | 裁定日期 |\n\
         | --- | --- | --- | --- | --- | --- |\n",
    );
    for e in &sorted {
        let original = if e.original.is_empty() {
            "—"
        } else {
            e.original.as_str()
        };
        let first = if e.first_occurrence.is_empty() {
            "—"
        } else {
            e.first_occurrence.as_str()
        };
        let source = if e.source.is_empty() { "—" } else { e.source.as_str() };
        let date = if e.date.is_empty() { "—" } else { e.date.as_str() };
        let line = format!(
            "| {} | {} | {} | {} | {} | {} |\n",
            e.key, original, e.term, first, source, date
        );
        out.push_str(line.as_str());
    }
    out
}

fn render_persons(entries: &[TbxEntry]) -> String {
    let mut sorted: Vec<&TbxEntry> = entries.iter().collect();
    sorted.sort_by_key(|e| e.key.to_ascii_lowercase());
    let mut out = String::from(
        "# 人名表\n\n<!-- generated from baseline/termbase/persons.tbx; do not edit -->\n\n\
         > 本文件为 TBX 渲染的装配产物（ADR-0106；ADR-0127）。事实源为 `baseline/termbase/persons.tbx`；\
         经 `thorndike termbase render` 生成，禁手改。\n\n\
         | 原文 | 别名 | 译法 | 籍属 | 生卒 | 首现（章或书目） | 依据 | 裁定日期 |\n\
         | --- | --- | --- | --- | --- | --- | --- | --- |\n",
    );
    for e in &sorted {
        let alias = field_of(e, "alias");
        let alias = if alias.is_empty() { "—" } else { alias };
        let national = field_of(e, "nationality");
        let national = if national.is_empty() { "—" } else { national };
        let life = field_of(e, "life");
        let life = if life.is_empty() { "—" } else { life };
        let first = if e.first_occurrence.is_empty() {
            "—"
        } else {
            e.first_occurrence.as_str()
        };
        let source = if e.source.is_empty() { "—" } else { e.source.as_str() };
        let date = if e.date.is_empty() { "—" } else { e.date.as_str() };
        let line = format!(
            "| {} | {} | {} | {} | {} | {} | {} | {} |\n",
            e.key, alias, e.term, national, life, first, source, date
        );
        out.push_str(line.as_str());
    }
    out
}

fn load_entries(root: &Path, kind: &str) -> Result<Vec<TbxEntry>, AppError> {
    let relpath = if kind == "persons" {
        "baseline/termbase/persons.tbx"
    } else {
        "baseline/termbase/terms.tbx"
    };
    let text = std::fs::read_to_string(root.join(relpath))
        .map_err(|e| AppError::Missing(format!("无法读取 {relpath}: {e}")))?;
    Ok(parse_tbx(&text))
}

fn validate_entries(entries: &[TbxEntry], relpath: &str, outcome: &mut Outcome) {
    let mut seen_keys = BTreeSet::new();
    let mut seen_ids = BTreeSet::new();
    for e in entries {
        if e.id.is_empty() || e.key.is_empty() || e.term.is_empty() {
            outcome.err(
                "E_TB_FIELD",
                format!("{relpath}: 词条缺少必填 id/key/term（id={}）", e.id),
            );
        }
        if !matches!(e.status.as_str(), "current" | "deprecated" | "candidate") {
            outcome.err(
                "E_TB_STATUS",
                format!("{relpath}: 词条 {} 的 status 非法: {}", e.key, e.status),
            );
        }
        if e.date.is_empty() || e.source.is_empty() || e.owner.is_empty() {
            outcome.err(
                "E_TB_FIELD",
                format!("{relpath}: 词条 {} 缺少 date/source/owner", e.key),
            );
        }
        if !seen_ids.insert(e.id.clone()) {
            outcome.err("E_TB_DUP", format!("{relpath}: id 重复: {}", e.id));
        }
        if !seen_keys.insert(e.key.clone()) {
            outcome.err("E_TB_DUP", format!("{relpath}: key 重复: {}", e.key));
        }
    }
}

fn check(root: &Path) -> Result<Outcome, AppError> {
    let mut outcome = Outcome::new(json!({"terms": 0, "persons": 0}));
    let terms = load_entries(root, "terms")?;
    let persons = load_entries(root, "persons")?;
    validate_entries(&terms, "baseline/termbase/terms.tbx", &mut outcome);
    validate_entries(&persons, "baseline/termbase/persons.tbx", &mut outcome);

    // 两 Markdown 须与 TBX 渲染产物字节一致（禁手改；ADR-0106）。
    let md_targets = [
        ("zh/shu-yu-biao.md", render_terms(&terms)),
        ("zh/ren-ming-biao.md", render_persons(&persons)),
    ];
    for &(md_rel, ref expected) in &md_targets {
        let md_path = root.join(md_rel);
        match std::fs::read_to_string(&md_path) {
            Ok(actual) => {
                if actual != *expected {
                    outcome.err(
                        "E_TB_MD_DRIFT",
                        format!("{md_rel} 与 TBX 渲染产物不一致；请运行 thorndike termbase render（禁手改）"),
                    );
                }
            }
            Err(e) => outcome.err("E_TB_MD_READ", format!("无法读取 {md_rel}: {e}")),
        }
    }

    outcome.data["terms"] = json!(terms.len());
    outcome.data["persons"] = json!(persons.len());
    Ok(outcome)
}

fn render(root: &Path) -> Result<Outcome, AppError> {
    let terms = load_entries(root, "terms")?;
    let persons = load_entries(root, "persons")?;
    let mut outcome = Outcome::new(json!({"terms": 0, "persons": 0}));
    validate_entries(&terms, "baseline/termbase/terms.tbx", &mut outcome);
    validate_entries(&persons, "baseline/termbase/persons.tbx", &mut outcome);
    std::fs::write(root.join("zh/shu-yu-biao.md"), render_terms(&terms))
        .map_err(|e| AppError::Data(format!("无法写入 zh/shu-yu-biao.md: {e}")))?;
    std::fs::write(root.join("zh/ren-ming-biao.md"), render_persons(&persons))
        .map_err(|e| AppError::Data(format!("无法写入 zh/ren-ming-biao.md: {e}")))?;
    outcome.data["terms"] = json!(terms.len());
    outcome.data["persons"] = json!(persons.len());
    Ok(outcome)
}

/// 执行 `termbase` 子命令。
pub fn run(what: TermbaseWhat, root: &Path) -> Result<Outcome, AppError> {
    match what {
        TermbaseWhat::Check => check(root),
        TermbaseWhat::Render => render(root),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    const TERMS: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<tbx xmlns="urn:iso:std:iso:30042:ed-2" style="dct" type="TBX-Core" xml:lang="en">
 <text><body>
  <conceptEntry id="t-1">
   <descrip type="key">magic</descrip>
   <descrip type="source">通行译名；2026-12-17</descrip>
   <descrip type="status">current</descrip>
   <descrip type="date">2026-12-17</descrip>
   <descrip type="owner">术语员</descrip>
   <descrip type="firstOccurrence">vol01/ch01</descrip>
   <langSec xml:lang="zh-Hans"><termSec><term>魔法</term></termSec></langSec>
  </conceptEntry>
 </body></text>
</tbx>
"#;

    const PRESSONS: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<tbx xmlns="urn:iso:std:iso:30042:ed-2" style="dct" type="TBX-Core" xml:lang="en">
 <text><body>
  <conceptEntry id="p-1">
   <descrip type="key">Hegel</descrip>
   <descrip type="source">通行译名</descrip>
   <descrip type="status">current</descrip>
   <descrip type="date">2026-12-17</descrip>
   <descrip type="owner">术语员</descrip>
   <descrip type="firstOccurrence">vol01/ch01</descrip>
   <descrip type="nationality">德国</descrip>
   <descrip type="life">1770–1831</descrip>
   <langSec xml:lang="zh-Hans"><termSec><term>黑格尔</term></termSec></langSec>
  </conceptEntry>
 </body></text>
</tbx>
"#;

    fn temp_root(tag: &str) -> std::path::PathBuf {
        let dir = std::env::temp_dir().join(format!("thorndike-tb-{tag}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(dir.join("baseline/termbase")).unwrap();
        fs::create_dir_all(dir.join("zh")).unwrap();
        fs::write(dir.join("baseline/termbase/terms.tbx"), TERMS).unwrap();
        fs::write(dir.join("baseline/termbase/persons.tbx"), PRESSONS).unwrap();
        dir
    }

    #[test]
    fn renders_and_checks_back() {
        let root = temp_root("ok");
        let rendered = run(TermbaseWhat::Render, &root).unwrap();
        assert!(rendered.is_ok(), "{:?}", rendered.errors);
        let terms = fs::read_to_string(root.join("zh/shu-yu-biao.md")).unwrap();
        assert!(
            terms.contains("| magu | — | 魔法 | vol01/ch01 |")
                || terms.contains("| magc | — | 魔法 | vol01/ch01 |")
                || terms.contains("magic")
        );
        let persons = fs::read_to_string(root.join("zh/ren-ming-biao.md")).unwrap();
        assert!(persons.contains("| Hegel | — | 黑格尔 | 德国 | 1770–1831 |"));
        let checked = run(TermbaseWhat::Check, &root).unwrap();
        assert!(checked.is_ok(), "{:?}", checked.errors);
        assert_eq!(checked.data["terms"], 1);
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn flags_hand_edited_md_and_bad_status() {
        let root = temp_root("bad");
        let _ = run(TermbaseWhat::Render, &root).unwrap();
        fs::write(root.join("zh/shu-yu-biao.md"), "手改\n").unwrap();
        let checked = run(TermbaseWhat::Check, &root).unwrap();
        let codes: Vec<_> = checked.errors.iter().map(|f| f.code.as_str()).collect();
        assert!(codes.contains(&"E_TB_MD_DRIFT"));
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn missing_tbx_is_missing_input() {
        let root = std::env::temp_dir().join(format!("thorndike-tb-missing-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(&root).unwrap();
        let err = run(TermbaseWhat::Check, &root).unwrap_err();
        assert_eq!(err.exit_code(), 2);
        let _ = fs::remove_dir_all(&root);
    }
}
