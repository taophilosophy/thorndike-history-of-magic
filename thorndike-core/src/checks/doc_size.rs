//! `check doc-size`：检查叙事、规则与规格文档的行数/字节预算。

use std::path::Path;

use serde_json::json;

use crate::outcome::{AppError, Outcome};
use crate::util::{collect_files, rel};

/// 规则文件行数上限。
pub const RULE_LINES: usize = 300;
/// 规则文件字节上限。
pub const RULE_BYTES: usize = 30 * 1024;
/// 一般文档行数上限。
pub const DOC_LINES: usize = 1000;
/// 一般文档字节上限。
pub const DOC_BYTES: usize = 100 * 1024;

/// 判断是否需要跳过（ADR 与参考方法论不受单体文件预算约束）。
fn exempt(relpath: &str) -> bool {
    relpath.starts_with("rules/adr/") || relpath.starts_with("rules/reference/")
}

/// 判断是否属于 `rules/0X-*.md` 约束性规则文件。
fn is_rule_file(root: &Path, file: &Path, relpath: &str) -> bool {
    let in_rules = relpath.starts_with("rules/") && relpath.matches('/').count() == 1;
    let numbered = file
        .strip_prefix(root.join("rules"))
        .ok()
        .and_then(|p| p.file_name())
        .and_then(|s| s.to_str())
        .is_some_and(|n| n.chars().next().is_some_and(|c| c.is_ascii_digit()));
    in_rules && numbered
}

/// 返回给定相对路径应采用的预算 `(行, 字节)`。
#[must_use]
pub fn budget(root: &Path, file: &Path, relpath: &str) -> (usize, usize) {
    if is_rule_file(root, file, relpath) {
        (RULE_LINES, RULE_BYTES)
    } else {
        (DOC_LINES, DOC_BYTES)
    }
}

/// 执行体积检查。
pub fn check(root: &Path) -> Result<Outcome, AppError> {
    let mut files = Vec::new();
    for dir in ["rules", "specs"] {
        collect_files(&root.join(dir), "md", &mut files);
    }
    for name in ["README.md", "AGENTS.md", "RIGHTS.md", "CONTRIBUTING.md", "SECURITY.md"] {
        let p = root.join(name);
        if p.exists() {
            files.push(p);
        }
    }
    files.sort();
    let mut outcome = Outcome::new(json!({"files": files.len(), "issues": 0}));
    let mut issues = 0usize;
    for file in &files {
        let relpath = rel(root, file);
        if exempt(&relpath) {
            continue;
        }
        let Ok(text) = std::fs::read_to_string(file) else {
            outcome.err("E_SIZE_READ", format!("读取失败: {relpath}"));
            continue;
        };
        let lines = text.lines().count();
        let bytes = text.len();
        let (line_limit, byte_limit) = budget(root, file, &relpath);
        if lines > line_limit || bytes > byte_limit {
            issues += 1;
            outcome.err(
                "E_DOC_SIZE",
                format!("{relpath}: {lines} 行 / {bytes} 字节，超限（{line_limit} 行 / {byte_limit} 字节）"),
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

    fn temp_root(tag: &str) -> std::path::PathBuf {
        let dir = std::env::temp_dir().join(format!("thorndike-size-{tag}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(dir.join("rules/adr")).unwrap();
        fs::create_dir_all(dir.join("specs/a")).unwrap();
        dir
    }

    #[test]
    fn flags_oversized_rule_and_exempts_adr() {
        let root = temp_root("rule");
        let big = "x".repeat(RULE_BYTES + 1);
        fs::write(root.join("rules/01-big.md"), &big).unwrap();
        fs::write(root.join("rules/adr/0001-huge.md"), &big).unwrap();
        let outcome = check(&root).unwrap();
        assert_eq!(outcome.errors.len(), 1);
        assert!(outcome.errors[0].message.contains("rules/01-big.md"));
        assert_eq!(
            budget(&root, &root.join("rules/01-big.md"), "rules/01-big.md"),
            (RULE_LINES, RULE_BYTES)
        );
        assert_eq!(
            budget(&root, &root.join("specs/a/spec.md"), "specs/a/spec.md"),
            (DOC_LINES, DOC_BYTES)
        );
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn flags_too_many_lines_in_spec() {
        let root = temp_root("spec");
        let text = "line\n".repeat(DOC_LINES + 1);
        fs::write(root.join("specs/a/spec.md"), text).unwrap();
        let outcome = check(&root).unwrap();
        assert!(outcome.errors.iter().any(|f| f.code == "E_DOC_SIZE"));
        let _ = fs::remove_dir_all(&root);
    }
}
