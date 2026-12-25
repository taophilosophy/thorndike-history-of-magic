//! `check pages`：核对 `en/` 页锚点与 `zh/` 页码脚注配对（支持翻译暂停后的骨架待译状态）。

use std::collections::BTreeSet;
use std::path::Path;
use std::sync::LazyLock;

use regex::Regex;
use serde_json::json;

use std::collections::BTreeMap;

use crate::outcome::{AppError, Outcome};
use crate::util::{collect_files, read_text, rel};

static MARKER_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"<!--\s*p\.([A-Za-z0-9-]+)\s*-->").expect("valid marker regex"));
static DEF_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?m)^\[\^pg([A-Za-z0-9-]+)\]:\s*原书第\s*([^\s。]+)\s*页。\s*$").expect("valid page def regex")
});
static REF_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\[\^pg([A-Za-z0-9-]+)\]").expect("valid page ref regex"));

/// 执行页锚点配对检查。
pub fn check(root: &Path) -> Result<Outcome, AppError> {
    let en_dir = root.join("en");
    let zh_dir = root.join("zh");
    if !en_dir.is_dir() {
        return Err(AppError::Missing(format!("en/ 目录不存在: {}", rel(root, &en_dir))));
    }
    let mut en_files = Vec::new();
    collect_files(&en_dir, "md", &mut en_files);
    en_files.sort();
    if en_files.is_empty() {
        return Err(AppError::Missing(format!(
            "en/ 下无 Markdown 文件: {}",
            rel(root, &en_dir)
        )));
    }

    let mut outcome = Outcome::new(json!({"en_files": en_files.len(), "markers": 0, "translated_markers": 0}));
    let mut total_markers = 0usize;
    let mut translated = 0usize;
    for en_file in &en_files {
        let rel_en = rel(root, en_file);
        let en_text = read_text(en_file, &rel_en)?;
        let mut en_counts: BTreeMap<String, usize> = BTreeMap::new();
        for cap in MARKER_RE.captures_iter(&en_text) {
            *en_counts.entry(cap[1].to_string()).or_insert(0) += 1;
        }
        for (label, count) in &en_counts {
            if *count > 1 {
                outcome.err(
                    "E_PAGES_DUP_ANCHOR",
                    format!("{rel_en}: 页锚点 <!-- p.{label} --> 重复出现 {count} 次"),
                );
            }
        }
        let en_markers: BTreeSet<String> = en_counts.into_keys().collect();
        total_markers += en_markers.len();
        let rel_zh = rel_en.strip_prefix("en/").unwrap_or(&rel_en);
        let zh_file = zh_dir.join(rel_zh);
        if !zh_file.exists() {
            if !en_markers.is_empty() {
                outcome.warn("W_PAGES_NO_ZH", format!("缺少中文镜像文件: zh/{rel_zh}"));
            }
            continue;
        }
        let zh_text = read_text(&zh_file, &format!("zh/{rel_zh}"))?;
        let zh_content_lines = zh_text.lines().filter(|line| !line.trim().is_empty()).count();
        let mut refs = BTreeSet::new();
        let mut defs = BTreeSet::new();
        let mut def_counts: BTreeMap<String, usize> = BTreeMap::new();
        for line in zh_text.lines() {
            if let Some(cap) = DEF_RE.captures(line) {
                let key = cap[1].to_string();
                let value = cap[2].to_string();
                if key != value {
                    outcome.err(
                        "E_PAGES_DEF",
                        format!("zh/{rel_zh}: 脚注 pg{key} 的页码文本为“{value}”"),
                    );
                }
                *def_counts.entry(key.clone()).or_insert(0) += 1;
                defs.insert(key);
            } else {
                for cap in REF_RE.captures_iter(line) {
                    refs.insert(cap[1].to_string());
                }
            }
        }
        for (key, count) in &def_counts {
            if *count > 1 {
                outcome.err(
                    "E_PAGES_DUP_DEF",
                    format!("zh/{rel_zh}: 页码脚注定义 [^pg{key}] 重复 {count} 次"),
                );
            }
        }
        for r in &refs {
            if !defs.contains(r) {
                outcome.err("E_PAGES_REF", format!("zh/{rel_zh}: 脚注引用 [^pg{r}] 无定义"));
            }
        }
        for d in &defs {
            if !refs.contains(d) {
                outcome.err("E_PAGES_DEF", format!("zh/{rel_zh}: 脚注定义 [^pg{d}] 无引用"));
            }
        }
        if refs.is_empty() && defs.is_empty() {
            if !en_markers.is_empty() && zh_content_lines > 1 {
                outcome.warn(
                    "W_PAGES_PENDING",
                    format!("zh/{rel_zh}: 尚未转写页码脚注（en 有 {} 个页锚点）", en_markers.len()),
                );
            }
            continue;
        }
        translated += refs.len();
        if refs != en_markers {
            let missing: Vec<_> = en_markers.difference(&refs).cloned().collect();
            let extra: Vec<_> = refs.difference(&en_markers).cloned().collect();
            outcome.err(
                "E_PAGES_SET",
                format!("zh/{rel_zh}: 页脚注集合与 en 页锚点不一致；缺 {missing:?}，多 {extra:?}"),
            );
        }
    }
    outcome.data["markers"] = json!(total_markers);
    outcome.data["translated_markers"] = json!(translated);
    Ok(outcome)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    fn temp_root(tag: &str) -> std::path::PathBuf {
        let dir = std::env::temp_dir().join(format!("thorndike-pages-{tag}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(dir.join("en/vol")).unwrap();
        fs::create_dir_all(dir.join("zh/vol")).unwrap();
        dir
    }

    #[test]
    fn skeleton_zh_without_page_notes_is_clean() {
        let root = temp_root("skeleton");
        fs::write(root.join("en/vol/a.md"), "# A\n\n<!-- p.1 -->\n\ntext").unwrap();
        fs::write(root.join("zh/vol/a.md"), "# 甲\n").unwrap();
        let outcome = check(&root).unwrap();
        assert!(outcome.is_ok());
        assert!(outcome.warnings.is_empty());
        assert_eq!(outcome.data["translated_markers"], 0);
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn translated_zh_requires_exact_marker_set() {
        let root = temp_root("translated");
        fs::write(
            root.join("en/vol/a.md"),
            "# A\n\n<!-- p.1 -->\n\nx\n\n<!-- p.2 -->\n\ny",
        )
        .unwrap();
        fs::write(
            root.join("zh/vol/a.md"),
            "# 甲\n\n[^pg1]\n\n正文[^pg2]\n\n[^pg1]: 原书第 1 页。\n\n[^pg2]: 原书第 2 页。\n",
        )
        .unwrap();
        let outcome = check(&root).unwrap();
        assert!(outcome.is_ok(), "{:?}", outcome.errors);
        assert_eq!(outcome.data["translated_markers"], 2);

        fs::write(root.join("zh/vol/a.md"), "# 甲\n\n正文[^pg1]\n").unwrap();
        let bad = check(&root).unwrap();
        assert!(bad.errors.iter().any(|f| f.code == "E_PAGES_SET"));
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn detects_def_mismatch_and_unpaired_refs() {
        let root = temp_root("def");
        fs::write(root.join("en/vol/a.md"), "# A\n\n<!-- p.1 -->\n").unwrap();
        fs::write(
            root.join("zh/vol/a.md"),
            "# 甲\n\n正文[^pg1]\n\n[^pg1]: 原书第 9 页。\n\n[^pg2]: 原书第 2 页。\n",
        )
        .unwrap();
        let outcome = check(&root).unwrap();
        let codes: Vec<_> = outcome.errors.iter().map(|f| f.code.as_str()).collect();
        assert!(codes.contains(&"E_PAGES_DEF"));
        let _ = fs::remove_dir_all(&root);
    }
    #[test]
    fn warns_pending_when_zh_has_body_but_no_page_notes() {
        let root = temp_root("pending");
        fs::write(root.join("en/vol/a.md"), "# A\n\n<!-- p.1 -->\n\nhello").unwrap();
        fs::write(root.join("zh/vol/a.md"), "# 甲\n\n这里是尚未退出的译文。\n").unwrap();
        let outcome = check(&root).unwrap();
        assert!(outcome.is_ok());
        assert!(outcome.warnings.iter().any(|w| w.code == "W_PAGES_PENDING"));
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn flags_unresolved_reference_and_unpaired_pair() {
        let root = temp_root("refbad");
        fs::write(root.join("en/vol/a.md"), "# A\n\n<!-- p.1 -->\n").unwrap();
        fs::write(root.join("zh/vol/a.md"), "# 甲\n\n正文[^pg2]\n").unwrap();
        let outcome = check(&root).unwrap();
        let codes: Vec<_> = outcome.errors.iter().map(|f| f.code.as_str()).collect();
        assert!(codes.contains(&"E_PAGES_REF"));
        assert!(codes.contains(&"E_PAGES_SET"));
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn missing_or_empty_en_is_input_missing_not_fake_green() {
        let root = temp_root("empty-en");
        fs::remove_dir_all(root.join("en")).unwrap();
        assert_eq!(check(&root).unwrap_err().exit_code(), 2);
        fs::create_dir_all(root.join("en")).unwrap();
        assert_eq!(check(&root).unwrap_err().exit_code(), 2);
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn flags_duplicate_en_anchors_and_duplicate_zh_definitions() {
        let root = temp_root("dups");
        fs::write(root.join("en/vol/a.md"), "# A\n\n<!-- p.1 -->\ntext\n<!-- p.1 -->\n").unwrap();
        fs::write(
            root.join("zh/vol/a.md"),
            "# 甲\n\n正文[^pg1]\n\n[^pg1]: 原书第 1 页。\n[^pg1]: 原书第 1 页。\n",
        )
        .unwrap();
        let outcome = check(&root).unwrap();
        let codes: Vec<_> = outcome.errors.iter().map(|f| f.code.as_str()).collect();
        assert!(codes.contains(&"E_PAGES_DUP_ANCHOR"), "{codes:?}");
        assert!(codes.contains(&"E_PAGES_DUP_DEF"), "{codes:?}");
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn missing_zh_mirror_warns_and_invalid_utf8_is_data_error() {
        let root = temp_root("edges");
        fs::write(root.join("en/vol/a.md"), "# A\n<!-- p.1 -->\n").unwrap();
        let no_zh = check(&root).unwrap();
        assert!(no_zh.is_ok());
        assert!(no_zh.warnings.iter().any(|w| w.code == "W_PAGES_NO_ZH"));

        fs::write(root.join("zh/vol/a.md"), [0xff, 0xfe]).unwrap();
        let err = check(&root).unwrap_err();
        assert_eq!(err.exit_code(), 3);
        let _ = fs::remove_dir_all(&root);
    }
}
