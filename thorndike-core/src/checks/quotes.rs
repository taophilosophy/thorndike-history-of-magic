//! `check quotes`：检查 `zh/` 中禁止的引号字符与引号配对。

use std::path::Path;

use serde_json::json;

use crate::outcome::{AppError, Outcome};
use crate::util::{collect_files, count_quote_marks, is_apostrophe, read_text, rel};

/// 围栏代码块的开闭状态（字符与围栏长度，闭合围栏不得短于开启围栏）。
#[derive(Clone, Copy)]
struct Fence {
    marker: char,
    len: usize,
}

/// 去除最多 3 个前导空格（CommonMark 围栏缩进上限；4 个及以上空格属于缩进代码块，不开围栏）。
fn strip_fence_indent(line: &str) -> Option<&str> {
    let trimmed = line.trim_start_matches(' ');
    if line.len() - trimmed.len() > 3 {
        None
    } else {
        Some(trimmed)
    }
}

/// 识别行首围栏代码块（CommonMark 允许 0–3 个前导空格），支持 ``` 与 ~~~。
fn opening_fence(line: &str) -> Option<Fence> {
    let trimmed = strip_fence_indent(line)?;
    let marker = trimmed.chars().next()?;
    if !matches!(marker, '`' | '~') {
        return None;
    }
    let len = trimmed.chars().take_while(|&ch| ch == marker).count();
    if len < 3 {
        return None;
    }
    // CommonMark：反引号围栏的信息串不得再含反引号。
    if marker == '`' && trimmed.chars().skip(len).any(|ch| ch == '`') {
        return None;
    }
    Some(Fence { marker, len })
}

/// 判断当前行是否闭合给定围栏（0–3 个前导空格与行末空白）。
fn closes_fence(line: &str, fence: Fence) -> bool {
    let Some(trimmed) = strip_fence_indent(line) else {
        return false;
    };
    let len = trimmed.chars().take_while(|&ch| ch == fence.marker).count();
    len >= fence.len && trimmed.chars().skip(len).all(char::is_whitespace)
}

/// 将一行中的行内代码跨度替换为等长空白。
///
/// 保守策略：仅当同一行内存在等长的闭合反引号串时才掩蔽；找不到闭合串时
/// 原样保留（宁可多报，也不把普通文本误判为代码而漏报）。
fn mask_inline_code(line: &str) -> String {
    let chars: Vec<char> = line.chars().collect();
    let mut masked = chars.clone();
    let mut i = 0usize;
    while i < chars.len() {
        if chars[i] != '`' {
            i += 1;
            continue;
        }
        let run_start = i;
        let mut open_len = 0usize;
        while i < chars.len() && chars[i] == '`' {
            open_len += 1;
            i += 1;
        }
        let mut j = i;
        while j < chars.len() {
            if chars[j] != '`' {
                j += 1;
                continue;
            }
            let mut close_len = 0usize;
            while j < chars.len() && chars[j] == '`' {
                close_len += 1;
                j += 1;
            }
            if close_len == open_len {
                for slot in &mut masked[run_start..j] {
                    *slot = ' ';
                }
                i = j;
                break;
            }
        }
    }
    masked.into_iter().collect()
}

/// 按行掩蔽围栏代码块与行内代码，返回保持行结构的文本行。
fn mask_code_blocks(text: &str) -> Vec<String> {
    let mut fence: Option<Fence> = None;
    let mut masked = Vec::new();
    for line in text.lines() {
        if let Some(open) = fence {
            masked.push(" ".repeat(line.chars().count()));
            if closes_fence(line, open) {
                fence = None;
            }
            continue;
        }
        if let Some(open) = opening_fence(line) {
            fence = Some(open);
            masked.push(" ".repeat(line.chars().count()));
            continue;
        }
        masked.push(mask_inline_code(line));
    }
    masked
}

/// 登记册装配产物豁免：两册由 `sep termbase render` 自 TBX 生成，非译文正文，
/// 其“依据”列可含照录原文的直引号／撇号（ADR-0135）。禁手改，故不由本检查判体例。
fn is_generated_registry(relpath: &str) -> bool {
    relpath == "zh/shu-yu-biao.md" || relpath == "zh/ren-ming-biao.md"
}

/// 执行引号体例检查（跳过围栏代码块、行内代码与两登记册装配产物）。
pub fn check(root: &Path) -> Result<Outcome, AppError> {
    let zh_dir = root.join("zh");
    if !zh_dir.is_dir() {
        return Err(AppError::Missing("zh/ 目录不存在或不是目录".to_string()));
    }
    let mut files = Vec::new();
    collect_files(&zh_dir, "md", &mut files);
    files.sort();
    let mut outcome = Outcome::new(json!({"files": files.len(), "issues": 0}));
    let mut issues = 0usize;
    let mut checked = 0usize;
    for file in &files {
        let relpath = rel(root, file);
        if is_generated_registry(&relpath) {
            continue;
        }
        checked += 1;
        let text = read_text(file, &relpath)?;
        let masked = mask_code_blocks(&text);
        let scan_text = masked.join("\n");
        for (lineno, line) in masked.iter().enumerate() {
            let chars: Vec<char> = line.chars().collect();
            for (i, &ch) in chars.iter().enumerate() {
                let bad = match ch {
                    '「' | '」' | '『' | '』' | '＂' | '"' => Some("禁止的引号字符"),
                    '\'' => {
                        if is_apostrophe(&chars, i) {
                            None
                        } else {
                            Some("直单引号")
                        }
                    }
                    _ => None,
                };
                if let Some(reason) = bad {
                    issues += 1;
                    outcome.err("E_QUOTE", format!("{}:{}: {reason} “{ch}”", relpath, lineno + 1));
                }
            }
        }
        let d_open = count_quote_marks(&scan_text, '“');
        let d_close = count_quote_marks(&scan_text, '”');
        let mut depth = 0usize;
        let mut inverted = false;
        for ch in scan_text.chars() {
            match ch {
                '“' => depth += 1,
                '”' => {
                    if depth == 0 {
                        inverted = true;
                    } else {
                        depth -= 1;
                    }
                }
                _ => {}
            }
        }
        if d_open != d_close || inverted {
            issues += 1;
            outcome.err(
                "E_QUOTE_PAIR",
                format!("{relpath}: 双引号不成对或顺序颠倒（“={d_open}，”={d_close}，先闭后开={inverted}）"),
            );
        }
        // 单引号保留计数配对：西文所有格后紧跟右双引号（如 Thorndike’s”）在标点归属上存在歧义，
        // 严格栈配对会误报，而双引号无撇号歧义已做顺序检查。
        let s_open = count_quote_marks(&scan_text, '‘');
        let s_close = count_quote_marks(&scan_text, '’');
        if s_open != s_close {
            issues += 1;
            outcome.err(
                "E_QUOTE_PAIR",
                format!("{relpath}: 单引号不成对（‘={s_open}，’={s_close}）"),
            );
        }
    }
    if checked == 0 {
        outcome.err("E_QUOTE_EMPTY", "zh/ 下没有可检查的非豁免 Markdown 文件");
    }
    outcome.data["files"] = json!(files.len());
    outcome.data["checked"] = json!(checked);
    outcome.data["issues"] = json!(issues);
    Ok(outcome)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    fn temp_zh(tag: &str) -> std::path::PathBuf {
        let dir = std::env::temp_dir().join(format!("thorndike-quotes-{tag}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(dir.join("zh")).unwrap();
        dir
    }

    #[test]
    fn accepts_curly_quotes_and_apostrophes() {
        let root = temp_zh("ok");
        fs::write(root.join("zh/a.md"), "他说：“魔法师 Thorndike’s book。”\n").unwrap();
        let outcome = check(&root).unwrap();
        assert!(outcome.is_ok(), "{:?}", outcome.errors);
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn rejects_banned_and_unbalanced_quotes() {
        let root = temp_zh("bad");
        fs::write(root.join("zh/a.md"), "「直角引号」 and \"直引号\" and “未闭合\n").unwrap();
        let outcome = check(&root).unwrap();
        let codes: Vec<_> = outcome.errors.iter().map(|f| f.code.as_str()).collect();
        assert!(codes.iter().filter(|c| **c == "E_QUOTE").count() >= 4);
        assert!(codes.contains(&"E_QUOTE_PAIR"));
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn ignores_fenced_code_blocks() {
        let root = temp_zh("fence");
        fs::write(root.join("zh/a.md"), "```text\n\"直引号\"\n「直角」\n```\n").unwrap();
        let outcome = check(&root).unwrap();
        assert!(outcome.is_ok(), "{:?}", outcome.errors);
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn ignores_unbalanced_quotes_inside_backtick_fence() {
        let root = temp_zh("fenceround");
        fs::write(
            root.join("zh/a.md"),
            "```text\n“围栏内未闭合\n‘围栏内亦未闭合\n\"直引号\"\n```\n",
        )
        .unwrap();
        let outcome = check(&root).unwrap();
        assert!(outcome.is_ok(), "{:?}", outcome.errors);
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn ignores_quotes_inside_indented_tilde_fence() {
        let root = temp_zh("tilde");
        fs::write(root.join("zh/a.md"), "  ~~~markdown\n  “未闭合\n  「直角」\n  ~~~\n").unwrap();
        let outcome = check(&root).unwrap();
        assert!(outcome.is_ok(), "{:?}", outcome.errors);
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn fence_close_requires_matching_marker_and_length() {
        let root = temp_zh("fencelen");
        // 四个反引号开启：三个反引号与波浪线都不得提前闭合，末尾才闭合。
        fs::write(root.join("zh/a.md"), "````text\n```\n~~~\n“围栏内未闭合\n````\n").unwrap();
        let outcome = check(&root).unwrap();
        assert!(outcome.is_ok(), "{:?}", outcome.errors);
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn resumes_quote_checks_after_fence_closes() {
        let root = temp_zh("afterfence");
        fs::write(root.join("zh/a.md"), "```text\n“围栏内未闭合\n```\n“围栏外也未闭合\n").unwrap();
        let outcome = check(&root).unwrap();
        assert!(outcome.errors.iter().any(|f| f.code == "E_QUOTE_PAIR"));
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn ignores_quotes_inside_inline_code() {
        let root = temp_zh("inline");
        fs::write(
            root.join("zh/a.md"),
            "正文用“弯引号”，代码 `“未闭合` 与 `\"直双引号\"`、`'直单引号'` 均豁免。\n",
        )
        .unwrap();
        let outcome = check(&root).unwrap();
        assert!(outcome.is_ok(), "{:?}", outcome.errors);
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn missing_zh_is_missing_input() {
        let root = temp_zh("missing");
        fs::remove_dir_all(root.join("zh")).unwrap();
        let err = check(&root).unwrap_err();
        assert_eq!(err.exit_code(), 2);
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn skips_generated_registries_but_checks_other_zh_files() {
        let root = temp_zh("registry");
        fs::write(root.join("zh/shu-yu-biao.md"), "| a | 'b' | \"c\" |\n").unwrap();
        fs::write(root.join("zh/ren-ming-biao.md"), "| a | O'Connor | 「x」 |\n").unwrap();
        fs::write(root.join("zh/page.md"), "正文“弯引号”。\n").unwrap();
        let outcome = check(&root).unwrap();
        assert!(outcome.is_ok(), "{:?}", outcome.errors);
        assert_eq!(outcome.data["checked"], 1);
        fs::write(root.join("zh/page.md"), "正文\"直引号\"。\n").unwrap();
        let outcome = check(&root).unwrap();
        assert_eq!(outcome.errors.len(), 2);
        assert!(outcome.errors.iter().all(|f| f.code == "E_QUOTE"));
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn empty_or_non_dir_zh_and_all_exempt_are_not_fake_green() {
        let root = temp_zh("empty-zh");
        assert!(check(&root).unwrap().errors.iter().any(|f| f.code == "E_QUOTE_EMPTY"));
        fs::write(root.join("zh/shu-yu-biao.md"), "ok").unwrap();
        assert!(check(&root).unwrap().errors.iter().any(|f| f.code == "E_QUOTE_EMPTY"));

        fs::remove_dir_all(root.join("zh")).unwrap();
        fs::write(root.join("zh"), "not a directory").unwrap();
        assert_eq!(check(&root).unwrap_err().exit_code(), 2);
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn four_space_indented_fence_does_not_mask_following_body() {
        let root = temp_zh("indent4");
        // 4 空格缩进的 ``` 在 CommonMark 中是缩进代码块文本，不能开启围栏掩蔽后续正文的禁引号。
        fs::write(root.join("zh/a.md"), "    ```text\n正文出现直角引号「禁」与“未闭合\n").unwrap();
        let outcome = check(&root).unwrap();
        assert!(
            outcome.errors.iter().any(|f| f.code == "E_QUOTE"),
            "{:?}",
            outcome.errors
        );
        assert!(outcome.errors.iter().any(|f| f.code == "E_QUOTE_PAIR"));

        // 闭合围栏也不得带 4 个前导空格。
        fs::write(
            root.join("zh/a.md"),
            "```text\n代码内 \"直引号\"\n    ```\n正文「直角」\n```\n",
        )
        .unwrap();
        let masked_ok = check(&root).unwrap();
        assert!(masked_ok.is_ok(), "{:?}", masked_ok.errors);
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn detects_reversed_double_quotes_and_invalid_utf8() {
        let root = temp_zh("reversed");
        fs::write(root.join("zh/a.md"), "先闭后开 ”引号“ 测试。\n").unwrap();
        assert!(check(&root).unwrap().errors.iter().any(|f| f.code == "E_QUOTE_PAIR"));

        fs::write(root.join("zh/a.md"), [0xff, 0xfe]).unwrap();
        assert_eq!(check(&root).unwrap_err().exit_code(), 3);
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn fence_opening_rejects_backtick_in_info_and_mismatched_close_suffix() {
        assert!(opening_fence("```rust`code").is_none());
        assert!(opening_fence("  ```rust").is_some());
        assert!(opening_fence("    ```rust").is_none());
        let fence = opening_fence("````").unwrap();
        assert!(closes_fence("````  ", fence));
        assert!(!closes_fence("```", fence));
        assert!(!closes_fence("```` extra", fence));
        assert!(!closes_fence("    ````", fence));
    }
}
