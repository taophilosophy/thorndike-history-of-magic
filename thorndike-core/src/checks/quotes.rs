//! `check quotes`：检查 `zh/` 中禁止的引号字符与引号配对。

use std::path::Path;

use serde_json::json;

use crate::outcome::{AppError, Outcome};
use crate::util::{collect_files, count_quote_marks, is_apostrophe, rel};

/// 执行引号体例检查（跳过围栏代码块）。
pub fn check(root: &Path) -> Result<Outcome, AppError> {
    let zh_dir = root.join("zh");
    if !zh_dir.exists() {
        return Err(AppError::Missing("zh/ 目录不存在".to_string()));
    }
    let mut files = Vec::new();
    collect_files(&zh_dir, "md", &mut files);
    files.sort();
    let mut outcome = Outcome::new(json!({"files": files.len(), "issues": 0}));
    let mut issues = 0usize;
    for file in &files {
        let Ok(text) = std::fs::read_to_string(file) else {
            outcome.err("E_QUOTE_READ", format!("读取失败: {}", rel(root, file)));
            continue;
        };
        let mut in_fence = false;
        for (lineno, line) in text.lines().enumerate() {
            if line.trim_start().starts_with("```") {
                in_fence = !in_fence;
                continue;
            }
            if in_fence {
                continue;
            }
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
                    outcome.err(
                        "E_QUOTE",
                        format!("{}:{}: {reason} “{ch}”", rel(root, file), lineno + 1),
                    );
                }
            }
        }
        let d_open = count_quote_marks(&text, '“');
        let d_close = count_quote_marks(&text, '”');
        if d_open != d_close {
            issues += 1;
            outcome.err(
                "E_QUOTE_PAIR",
                format!("{}: 双引号不成对（“={d_open}，”={d_close}）", rel(root, file)),
            );
        }
        let s_open = count_quote_marks(&text, '‘');
        let s_close = count_quote_marks(&text, '’');
        if s_open != s_close {
            issues += 1;
            outcome.err(
                "E_QUOTE_PAIR",
                format!("{}: 单引号不成对（‘={s_open}，’={s_close}）", rel(root, file)),
            );
        }
    }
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
    fn missing_zh_is_missing_input() {
        let root = temp_zh("missing");
        fs::remove_dir_all(root.join("zh")).unwrap();
        let err = check(&root).unwrap_err();
        assert_eq!(err.exit_code(), 2);
        let _ = fs::remove_dir_all(&root);
    }
}
