//! `check summary`：核对 `zh/SUMMARY.md` 链接与目标页面 H1 一致性。
//!
//! ADR-0161：链接文字允许带原书印刷页码尾缀（`题 41`、`序言 ix`）；比对时接受
//! “H1” 或 “H1 + 空格 + 页码”两形态，页码限阿拉伯数字或罗马数字。

use std::collections::BTreeSet;
use std::path::Path;
use std::sync::LazyLock;

use regex::Regex;
use serde_json::json;

use crate::outcome::{AppError, Outcome};
use crate::util::{read_text, rel};

static LINK_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^\s*[-*]\s+\[(.+?)\]\(([^)]*)\)\s*$").expect("valid summary link regex"));

/// 生成器写入的链接总数标记（2026-12-30 审计 C-03）：`<!-- summary-links: N -->`。
static LINKS_MARKER_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"<!--\s*summary-links:\s*(\d+)\s*-->").expect("valid summary links marker regex"));

/// 印刷页码尾缀：阿拉伯数字或罗马数字（ADR-0161）。
static PAGE_SUFFIX_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^(?:[0-9]+|[ivxlcdm]+)$").expect("valid page suffix regex"));

/// 目录文字与页面 H1 是否一致；允许 `<H1> <页码>` 尾缀，忽略大小写（ADR-0167）。
///
/// 大小写容忍的缘由：原书 CONTENTS 有全大写排印（卷一 `INTRODUCTION`），
/// 而文件 H1 为标题式大小写（`Introduction`），二者是同一标题的两种排字。
fn title_matches(title: &str, h1: &str) -> bool {
    if title.eq_ignore_ascii_case(h1) {
        return true;
    }
    let title_len = h1.len();
    if title.len() <= title_len {
        return false;
    }
    // 按 H1 的**字符**边界切前缀，避免非 ASCII 边界 panic。
    let Some(prefix) = title.get(..title_len) else {
        return false;
    };
    if !prefix.eq_ignore_ascii_case(h1) {
        return false;
    }
    let Some(suffix) = title.get(title_len..).and_then(|s| s.strip_prefix(' ')) else {
        return false;
    };
    PAGE_SUFFIX_RE.is_match(suffix)
}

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

/// 判断链接目标是否为显式允许的根 README 特例（仅限 `../README.md`）。
fn is_root_readme(target: &str) -> bool {
    target == "../README.md"
}

/// 校验 SUMMARY 链接目标是否为安全的相对路径；违规时返回原因。
fn target_path_error(target: &str) -> Option<&'static str> {
    if target.is_empty() {
        return Some("链接目标为空");
    }
    if target.contains('\\') {
        return Some("链接目标含反斜杠");
    }
    if target.chars().any(char::is_control) {
        return Some("链接目标含控制字符");
    }
    if target.starts_with('/') {
        return Some("链接目标为绝对路径");
    }
    let bytes = target.as_bytes();
    if bytes.len() >= 2 && bytes[0].is_ascii_alphabetic() && bytes[1] == b':' {
        return Some("链接目标含 Windows 盘符");
    }
    if is_root_readme(target) {
        return None;
    }
    if target.split('/').any(|part| part == "..") {
        return Some("链接目标含上一级组件（..）");
    }
    None
}

/// 单语 SUMMARY 校验（ADR-0167：zh／en／ru 同一原则，链接文字须等于目标 H1）。
fn check_one(
    root: &Path,
    lang_dir: &str,
    root_canonical: &Path,
    root_readme: &Path,
    root_readme_canonical: Option<&std::path::PathBuf>,
    outcome: &mut Outcome,
) -> Result<(usize, usize), AppError> {
    let rel_summary = format!("{lang_dir}/SUMMARY.md");
    let path = root.join(&rel_summary);
    let text = read_text(&path, &rel_summary)?;
    let declared_links = LINKS_MARKER_RE
        .captures(&text)
        .and_then(|cap| cap[1].parse::<usize>().ok());
    if declared_links.is_none() {
        outcome.warn(
            "W_SUMMARY_LINKS_MARKER_MISSING",
            format!(
                "{rel_summary} 缺少 `<!-- summary-links: N -->` 标记，无法核对链接总数（建议重新 `summary build`）"
            ),
        );
    }
    let dir = root.join(lang_dir);
    let canonical_dir =
        std::fs::canonicalize(&dir).map_err(|e| AppError::Missing(format!("无法解析 {}: {e}", rel(root, &dir))))?;
    if !canonical_dir.starts_with(root_canonical) {
        return Err(AppError::Data(format!(
            "{lang_dir}/ 目录逃逸仓库根目录: {}",
            canonical_dir.display()
        )));
    }
    let mut links = 0usize;
    let mut checked = 0usize;
    let mut seen = BTreeSet::new();
    if text.lines().next().map(|l| l.trim_end_matches('\r')) != Some("# Table of contents") {
        outcome.err(
            "E_SUMMARY_HEADER",
            format!("{rel_summary} 首行必须为 `# Table of contents`"),
        );
    }
    for (idx, line) in text.lines().enumerate() {
        let Some(cap) = LINK_RE.captures(line) else {
            continue;
        };
        links += 1;
        let title = cap[1].trim().to_string();
        let raw_target = cap[2].trim();
        let target = raw_target.split(['#', '?']).next().unwrap_or("").trim().to_string();
        if target.starts_with("http://") || target.starts_with("https://") {
            outcome.warn(
                "W_SUMMARY_EXTERNAL",
                format!("{rel_summary} 第 {} 行外链: {target}", idx + 1),
            );
            continue;
        }
        if !seen.insert(target.clone()) {
            outcome.warn(
                "W_SUMMARY_DUP",
                format!("{rel_summary} 第 {} 行重复路径: {target}", idx + 1),
            );
        }
        if let Some(reason) = target_path_error(&target) {
            outcome.err(
                "E_SUMMARY_PATH",
                format!(
                    "{rel_summary} 第 {} 行链接目标不安全: {raw_target}（{reason}）",
                    idx + 1
                ),
            );
            continue;
        }
        let is_readme = is_root_readme(&target);
        if !is_readme && !target.ends_with(".md") {
            outcome.err(
                "E_SUMMARY_TARGET",
                format!("{rel_summary} 第 {} 行链接目标必须为 .md 文件: {target}", idx + 1),
            );
            continue;
        }
        let resolved = if is_readme {
            root_readme.to_path_buf()
        } else {
            dir.join(&target)
        };
        if !resolved.is_file() {
            outcome.err(
                "E_SUMMARY_MISSING",
                format!("{rel_summary} 第 {} 行链接目标文件不存在: {target}", idx + 1),
            );
            continue;
        }
        let Ok(canonical) = std::fs::canonicalize(&resolved) else {
            outcome.err(
                "E_SUMMARY_PATH",
                format!("{rel_summary} 第 {} 行链接目标无法解析真实路径: {target}", idx + 1),
            );
            continue;
        };
        let confined = if is_readme {
            root_readme_canonical.is_some_and(|path| path == &canonical)
        } else {
            canonical.starts_with(&canonical_dir)
        };
        if !confined {
            outcome.err(
                "E_SUMMARY_PATH",
                format!("{rel_summary} 第 {} 行链接目标逃逸 {lang_dir}/ 范围: {target}", idx + 1),
            );
            continue;
        }
        checked += 1;
        if !is_readme {
            let content = read_text(&resolved, &target)?;
            match first_h1(&content) {
                Some(h1) if title_matches(&title, &h1) => {}
                Some(h1) => outcome.err(
                    "E_SUMMARY_H1",
                    format!(
                        "{rel_summary} 第 {} 行 H1 不一致: 目录“{title}”，文件“{h1}”（{target}）",
                        idx + 1
                    ),
                ),
                None => outcome.err(
                    "E_SUMMARY_H1_MISSING",
                    format!("{rel_summary} 第 {} 行目标缺少 H1: {target}", idx + 1),
                ),
            }
        }
    }
    if links == 0 {
        outcome.err(
            "E_SUMMARY_EMPTY",
            format!("{rel_summary} 未解析到任何目录链接（须为 * 或 - 列表项）"),
        );
    }
    // 2026-12-30 审计 C-03：与生成器标记对账。链接行被换行/手改拆断时，`LINK_RE`
    // 会失配而静默少计；只靠上面逐行校验无法发现“少了一条”。标记由生成器按链接
    // 行数写入，数量不等即报错（标记缺失仅告警，兼容历史/外部夹具）。
    if let Some(expected) = declared_links {
        if links != expected {
            outcome.err(
                "E_SUMMARY_LINKS",
                format!("{rel_summary} 链接数 {links} 与生成标记 {expected} 不一致（列表行被拆断/手改）"),
            );
        }
    }
    Ok((links, checked))
}

/// 执行目录检查：`zh` 必查；`en`、`ru` 存在时同样校验（ADR-0167）。
pub fn check(root: &Path) -> Result<Outcome, AppError> {
    // 根目录不存在属输入缺失（exit 2），与历史行为一致。
    let root_canonical = std::fs::canonicalize(root)
        .map_err(|e| AppError::Missing(format!("无法解析仓库根目录 {}: {e}", root.display())))?;
    let root_readme = root.join("README.md");
    let root_readme_canonical = std::fs::canonicalize(&root_readme).ok();
    let mut outcome = Outcome::new(json!({"links": 0, "checked": 0, "languages": []}));
    let mut total_links = 0usize;
    let mut total_checked = 0usize;
    let mut langs: Vec<&str> = Vec::new();
    for lang_dir in ["zh", "en", "ru"] {
        // zh 为既有必查项：缺文件即输入错误（沿用历史行为）。
        // en／ru 存在才查（ADR-0167 扩面，不强制新增）。
        let exists = root.join(lang_dir).join("SUMMARY.md").is_file();
        if !exists && lang_dir != "zh" {
            continue;
        }
        let (links, checked) = check_one(
            root,
            lang_dir,
            &root_canonical,
            &root_readme,
            root_readme_canonical.as_ref(),
            &mut outcome,
        )?;
        total_links += links;
        total_checked += checked;
        langs.push(lang_dir);
    }
    outcome.data["links"] = json!(total_links);
    outcome.data["checked"] = json!(total_checked);
    outcome.data["languages"] = json!(langs);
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
        let crlf = "---\r\ntitle: x\r\n---\r\n\r\n# 第一章 导论 Introduction\r\n";
        assert_eq!(first_h1(crlf).as_deref(), Some("第一章 导论 Introduction"));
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
    fn rejects_absolute_parent_and_backslash_targets_but_allows_root_readme() {
        let root = temp_root("escape");
        fs::write(root.join("README.md"), "# 根 README\n").unwrap();
        fs::write(root.join("zh/vol/a.md"), "# 允许的页面\n").unwrap();
        fs::write(
            root.join("zh/SUMMARY.md"),
            "# Table of contents\n\n* [绝对](/etc/passwd)\n* [盘符](C:/Windows/win.ini)\n* [上级](../secret.md)\n* [反斜杠](vol\\a.md)\n* [根 README](../README.md)\n* [允许的页面](vol/a.md)\n",
        )
        .unwrap();
        let outcome = check(&root).unwrap();
        let path_errors = outcome.errors.iter().filter(|f| f.code == "E_SUMMARY_PATH").count();
        assert_eq!(path_errors, 4, "{:?}", outcome.errors);
        assert!(!outcome.errors.iter().any(|f| f.code == "E_SUMMARY_MISSING"));
        assert_eq!(outcome.data["links"], 6);
        assert_eq!(outcome.data["checked"], 2);
        // 根 README 特例不做 H1 比对；zh/ 内页面正常比对。
        assert!(
            !outcome
                .errors
                .iter()
                .any(|f| f.code == "E_SUMMARY_H1" || f.code == "E_SUMMARY_H1_MISSING")
        );
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn summary_links_marker_must_match_parsed_links() {
        let root = temp_root("marker");
        fs::write(root.join("zh/vol/a.md"), "# 页面\n").unwrap();
        // 标记写 2，但实际只有 1 条链接：应报 E_SUMMARY_LINKS（模拟换行拆断丢失）。
        fs::write(
            root.join("zh/SUMMARY.md"),
            "# Table of contents\n\n<!-- summary-links: 2 -->\n\n* [页面](vol/a.md)\n",
        )
        .unwrap();
        let outcome = check(&root).unwrap();
        assert!(outcome.errors.iter().any(|f| f.code == "E_SUMMARY_LINKS"));
        // 标记缺失只告警，不影响通过。
        fs::write(
            root.join("zh/SUMMARY.md"),
            "# Table of contents\n\n* [页面](vol/a.md)\n",
        )
        .unwrap();
        let legacy = check(&root).unwrap();
        assert!(legacy.is_ok(), "{:?}", legacy.errors);
        assert!(
            legacy
                .warnings
                .iter()
                .any(|f| f.code == "W_SUMMARY_LINKS_MARKER_MISSING")
        );
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn duplicate_links_warn_and_are_checked_twice() {
        let root = temp_root("dup");
        fs::write(root.join("zh/vol/a.md"), "# 重复页\n").unwrap();
        fs::write(
            root.join("zh/SUMMARY.md"),
            "# Table of contents\n\n* [重复页](vol/a.md)\n* [重复页](vol/a.md)\n",
        )
        .unwrap();
        let outcome = check(&root).unwrap();
        assert!(outcome.is_ok(), "{:?}", outcome.errors);
        assert!(outcome.warnings.iter().any(|f| f.code == "W_SUMMARY_DUP"));
        assert_eq!(outcome.data["links"], 2);
        assert_eq!(outcome.data["checked"], 2);
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn target_front_matter_is_skipped_for_h1_comparison() {
        let root = temp_root("frontmatter");
        fs::write(
            root.join("zh/vol/a.md"),
            "---\ntitle: 元数据\n---\n\n# 第一章 导论 Introduction\n",
        )
        .unwrap();
        fs::write(
            root.join("zh/SUMMARY.md"),
            "# Table of contents\n\n* [第一章 导论 Introduction](vol/a.md)\n",
        )
        .unwrap();
        let outcome = check(&root).unwrap();
        assert!(outcome.is_ok(), "{:?}", outcome.errors);
        let _ = fs::remove_dir_all(&root);
    }

    #[cfg(unix)]
    #[test]
    fn rejects_symlink_target_escaping_zh_even_if_it_exists() {
        let root = temp_root("symlink");
        fs::write(root.join("zh/vol/a.md"), "# 正常\n").unwrap();
        fs::write(root.join("secret.md"), "# 仓库外\n").unwrap();
        std::os::unix::fs::symlink(root.join("secret.md"), root.join("zh/vol/link.md")).unwrap();
        fs::write(
            root.join("zh/SUMMARY.md"),
            "# Table of contents\n\n* [链接](vol/link.md)\n",
        )
        .unwrap();
        let outcome = check(&root).unwrap();
        assert!(outcome.errors.iter().any(|f| f.code == "E_SUMMARY_PATH"));
        assert!(!outcome.errors.iter().any(|f| f.code == "E_SUMMARY_MISSING"));
        let _ = fs::remove_dir_all(&root);
    }

    #[cfg(windows)]
    #[test]
    fn rejects_symlink_target_escaping_zh_on_windows() {
        let root = temp_root("symlink");
        fs::write(root.join("zh/vol/a.md"), "# 正常\n").unwrap();
        fs::write(root.join("secret.md"), "# 仓库外\n").unwrap();
        let link = root.join("zh/vol/link.md");
        if std::os::windows::fs::symlink_file(root.join("secret.md"), &link).is_ok() {
            fs::write(
                root.join("zh/SUMMARY.md"),
                "# Table of contents\n\n* [链接](vol/link.md)\n",
            )
            .unwrap();
            let outcome = check(&root).unwrap();
            assert!(outcome.errors.iter().any(|f| f.code == "E_SUMMARY_PATH"));
        } else {
            // Windows 普通账户默认无符号链接特权：改用目录符号链接逃逸断言路径校验本身。
            assert!(target_path_error("../secret.md").is_some());
            assert!(target_path_error("vol/link.md").is_none());
        }
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn missing_summary_is_missing_input() {
        let root = temp_root("missing");
        let err = check(&root).unwrap_err();
        assert_eq!(err.exit_code(), 2);
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn accepts_dash_bullets_strips_anchors_and_rejects_zero_links_or_empty_target() {
        let root = temp_root("dash");
        fs::write(root.join("zh/vol/a.md"), "# 标题甲\n").unwrap();
        fs::write(
            root.join("zh/SUMMARY.md"),
            "# Table of contents\n\n- [标题甲](vol/a.md#sec)\n",
        )
        .unwrap();
        let ok = check(&root).unwrap();
        assert!(ok.is_ok(), "{:?}", ok.errors);
        assert_eq!(ok.data["links"], 1);

        fs::write(root.join("zh/SUMMARY.md"), "# Table of contents\n\n- [空]( )\n").unwrap();
        let empty_target = check(&root).unwrap();
        assert!(empty_target.errors.iter().any(|f| f.code == "E_SUMMARY_PATH"));

        fs::write(root.join("zh/SUMMARY.md"), "# Table of contents\n\n无链接说明文字\n").unwrap();
        assert!(check(&root).unwrap().errors.iter().any(|f| f.code == "E_SUMMARY_EMPTY"));
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn rejects_non_markdown_targets_and_missing_h1_and_non_utf8() {
        let root = temp_root("nonmd");
        fs::create_dir_all(root.join("zh/vol/dir")).unwrap();
        fs::write(root.join("zh/notes.txt"), "text").unwrap();
        fs::write(
            root.join("zh/SUMMARY.md"),
            "# Table of contents\n\n* [文本](notes.txt)\n* [目录](vol/dir)\n",
        )
        .unwrap();
        let outcome = check(&root).unwrap();
        assert_eq!(
            outcome.errors.iter().filter(|f| f.code == "E_SUMMARY_TARGET").count(),
            2
        );

        fs::write(root.join("zh/vol/no-h1.md"), "正文无标题\n").unwrap();
        fs::write(
            root.join("zh/SUMMARY.md"),
            "# Table of contents\n\n* [缺 H1](vol/no-h1.md)\n",
        )
        .unwrap();
        assert!(
            check(&root)
                .unwrap()
                .errors
                .iter()
                .any(|f| f.code == "E_SUMMARY_H1_MISSING")
        );

        fs::write(root.join("zh/vol/no-h1.md"), [0xff, 0xfe]).unwrap();
        assert_eq!(check(&root).unwrap_err().exit_code(), 3);
        fs::write(root.join("zh/SUMMARY.md"), [0xff, 0xfe]).unwrap();
        assert_eq!(check(&root).unwrap_err().exit_code(), 3);
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn first_h1_handles_unclosed_front_matter_and_crlf_header() {
        assert_eq!(first_h1("---\ntitle: x\n# 不是正文\n"), None);
        assert_eq!(first_h1("---\ntitle: x\n---\n"), None);
        assert_eq!(first_h1("# 直接标题\n正文\n").as_deref(), Some("直接标题"));
        let root = temp_root("crlf-hdr");
        fs::write(
            root.join("zh/SUMMARY.md"),
            "# Table of contents\r\n\r\n* [项目](../README.md)\r\n",
        )
        .unwrap();
        fs::write(root.join("README.md"), "# R\n").unwrap();
        let outcome = check(&root).unwrap();
        assert!(outcome.errors.iter().all(|f| f.code != "E_SUMMARY_HEADER"));
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn title_matches_accepts_page_suffix_only() {
        assert!(title_matches(
            "第二章 普林尼的《自然史》 41",
            "第二章 普林尼的《自然史》"
        ));
        assert!(title_matches("序言 ix", "序言"));
        assert!(title_matches("第二章 普林尼的《自然史》", "第二章 普林尼的《自然史》"));
        assert!(title_matches(
            "第二章 普林尼的《自然史》 xli",
            "第二章 普林尼的《自然史》"
        ));
        assert!(!title_matches(
            "第二章 普林尼的《自然史》 abc",
            "第二章 普林尼的《自然史》"
        ));
        assert!(!title_matches(
            "第二章 普林尼的《自然史》 41a",
            "第二章 普林尼的《自然史》"
        ));
        assert!(!title_matches(
            "第二章 普林尼的《自然史》41",
            "第二章 普林尼的《自然史》"
        ));
        assert!(!title_matches(
            "第二章 普林尼的《自然史》 41 页",
            "第二章 普林尼的《自然史》"
        ));
        assert!(!title_matches("第一章 导论 INTRODUCTION", "第一章 导论"));
    }

    #[test]
    fn check_summary_accepts_page_suffix_in_link_text() {
        let root = temp_root("page-suffix");
        fs::write(root.join("zh/vol/a.md"), "# 第二章 普林尼的《自然史》\n").unwrap();
        fs::write(
            root.join("zh/SUMMARY.md"),
            "# Table of contents\n\n* [第二章 普林尼的《自然史》 41](vol/a.md)\n",
        )
        .unwrap();
        let outcome = check(&root).unwrap();
        assert!(outcome.is_ok(), "{:?}", outcome.errors);
        let _ = fs::remove_dir_all(&root);
    }
}
