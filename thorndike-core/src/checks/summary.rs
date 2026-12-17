//! `check summary`：核对 `zh/SUMMARY.md` 链接与目标页面 H1 一致性。

use std::collections::BTreeSet;
use std::path::Path;
use std::sync::LazyLock;

use regex::Regex;
use serde_json::json;

use crate::outcome::{AppError, Outcome};
use crate::util::rel;

static LINK_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^\s*\*\s+\[(.+?)\]\(([^)]+)\)\s*$").expect("valid summary link regex"));

/// 提取正文中第一个 H1 文本（跳过 YAML frontmatter）。
#[must_use]
pub fn first_h1(text: &str) -> Option<String> {
    let mut lines = text.lines();
    let first = lines.next()?;
    let mut rest: Vec<&str> = Vec::new();
    if first.trim() == "---" {
        let mut in_fm = true;
        for line in lines.by_ref() {
            if line.trim() == "---" && in_fm {
                in_fm = false;
                continue;
            }
            if !in_fm {
                rest.push(line);
            }
        }
    } else {
        rest.push(first);
        rest.extend(lines);
    }
    rest.into_iter()
        .find(|line| !line.trim().is_empty())
        .and_then(|line| line.strip_prefix("# ").map(|s| s.trim().to_string()))
}

/// 执行目录检查。
pub fn check(root: &Path) -> Result<Outcome, AppError> {
    let path = root.join("zh/SUMMARY.md");
    let text =
        std::fs::read_to_string(&path).map_err(|e| AppError::Missing(format!("无法读取 {}: {e}", rel(root, &path))))?;
    let zh_dir = root.join("zh");
    let mut outcome = Outcome::new(json!({"links": 0, "checked": 0}));
    let mut links = 0usize;
    let mut checked = 0usize;
    let mut seen = BTreeSet::new();
    if text.lines().next().map(|l| l.trim_end_matches('\r')) != Some("# Table of contents") {
        outcome.err("E_SUMMARY_HEADER", "zh/SUMMARY.md 首行必须为 `# Table of contents`");
    }
    for (idx, line) in text.lines().enumerate() {
        let Some(cap) = LINK_RE.captures(line) else {
            continue;
        };
        links += 1;
        let title = cap[1].trim().to_string();
        let target = cap[2].trim().to_string();
        if target.starts_with("http://") || target.starts_with("https://") {
            outcome.warn("W_SUMMARY_EXTERNAL", format!("第 {} 行外链: {target}", idx + 1));
            continue;
        }
        if !seen.insert(target.clone()) {
            outcome.warn("W_SUMMARY_DUP", format!("第 {} 行重复路径: {target}", idx + 1));
        }
        let resolved = zh_dir.join(&target);
        if !resolved.exists() {
            outcome.err(
                "E_SUMMARY_MISSING",
                format!("第 {} 行链接目标不存在: {target}", idx + 1),
            );
            continue;
        }
        checked += 1;
        let is_readme = target.starts_with("../") || target.ends_with("README.md");
        if !is_readme && target.ends_with(".md") {
            match std::fs::read_to_string(&resolved) {
                Ok(content) => match first_h1(&content) {
                    Some(h1) if h1 == title => {}
                    Some(h1) => outcome.err(
                        "E_SUMMARY_H1",
                        format!("第 {} 行 H1 不一致: 目录“{title}”，文件“{h1}”（{target}）", idx + 1),
                    ),
                    None => outcome.err(
                        "E_SUMMARY_H1_MISSING",
                        format!("第 {} 行目标缺少 H1: {target}", idx + 1),
                    ),
                },
                Err(e) => outcome.err("E_SUMMARY_READ", format!("{target}: {e}")),
            }
        }
    }
    outcome.data["links"] = json!(links);
    outcome.data["checked"] = json!(checked);
    Ok(outcome)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    fn temp_root(tag: &str) -> std::path::PathBuf {
        let dir = std::env::temp_dir().join(format!("thorndike-summary-{tag}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(dir.join("zh/vol")).unwrap();
        dir
    }

    #[test]
    fn first_h1_skips_front_matter() {
        let text = "---\ntitle: x\n---\n\n# 第一章 导论 Introduction\n";
        assert_eq!(first_h1(text).as_deref(), Some("第一章 导论 Introduction"));
    }

    #[test]
    fn first_h1_requires_leading_heading() {
        let text = "正文\n\n# 标题\n";
        assert_eq!(first_h1(text), None);
        assert_eq!(first_h1(""), None);
    }

    #[test]
    fn check_summary_accepts_matching_headers_and_flags_errors() {
        let root = temp_root("match");
        fs::write(
            root.join("zh/SUMMARY.md"),
            "# Table of contents\n\n* [第一章 导论 Introduction](vol/a.md)\n",
        )
        .unwrap();
        fs::write(root.join("zh/vol/a.md"), "# 第一章 导论 Introduction\n").unwrap();
        let outcome = check(&root).unwrap();
        assert!(outcome.is_ok(), "{:?}", outcome.errors);
        assert_eq!(outcome.data["links"], 1);

        fs::write(root.join("zh/vol/a.md"), "# 别的标题\n").unwrap();
        let bad = check(&root).unwrap();
        assert!(bad.errors.iter().any(|f| f.code == "E_SUMMARY_H1"));
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn check_summary_flags_header_missing_target_and_external() {
        let root = temp_root("bad");
        fs::write(
            root.join("zh/SUMMARY.md"),
            "# Wrong\n\n* [缺失](vol/none.md)\n* [外链](https://example.com)\n",
        )
        .unwrap();
        let outcome = check(&root).unwrap();
        let codes: Vec<_> = outcome.errors.iter().map(|f| f.code.as_str()).collect();
        assert!(codes.contains(&"E_SUMMARY_HEADER"));
        assert!(codes.contains(&"E_SUMMARY_MISSING"));
        assert!(outcome.warnings.iter().any(|f| f.code == "W_SUMMARY_EXTERNAL"));
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn missing_summary_is_missing_input() {
        let root = temp_root("missing");
        let err = check(&root).unwrap_err();
        assert_eq!(err.exit_code(), 2);
        let _ = fs::remove_dir_all(&root);
    }
}
