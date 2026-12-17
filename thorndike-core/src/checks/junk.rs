//! `check junk`：根目录白名单核查（ADR-0023、ADR-0127）。
//!
//! 白名单唯一事实源为 `rules/layout.json` 的 `entries[].path`（根级首段）。

use std::collections::BTreeSet;
use std::path::Path;

use serde_json::{Value, json};

use crate::outcome::{AppError, Outcome};
use crate::util::{json_str, rel};

/// 从 `rules/layout.json` 的 `entries[].path` 生成根级白名单（取路径首段）。
fn load_allowed(root: &Path) -> Result<BTreeSet<String>, AppError> {
    let path = root.join("rules/layout.json");
    let text =
        std::fs::read_to_string(&path).map_err(|e| AppError::Missing(format!("无法读取 {}: {e}", rel(root, &path))))?;
    let doc: Value =
        serde_json::from_str(&text).map_err(|e| AppError::Data(format!("{} 不是有效 JSON: {e}", rel(root, &path))))?;
    let entries = doc
        .get("entries")
        .and_then(Value::as_array)
        .ok_or_else(|| AppError::Data("layout.json 缺少 entries 数组".to_string()))?;
    let mut allowed: BTreeSet<String> = BTreeSet::new();
    for entry in entries {
        let entry_path = json_str(entry, "path");
        if entry_path.is_empty() {
            continue;
        }
        if let Some(top) = entry_path.split('/').next()
            && !top.is_empty()
        {
            allowed.insert(top.to_string());
        }
    }
    Ok(allowed)
}

/// 执行根目录白名单检查。
pub fn check(root: &Path) -> Result<Outcome, AppError> {
    let allowed = load_allowed(root)?;
    let entries = std::fs::read_dir(root).map_err(|e| AppError::Missing(format!("无法读取根目录: {e}")))?;
    let mut outcome = Outcome::new(json!({"entries": 0, "unknown": 0}));
    let mut count = 0usize;
    let mut unknown = 0usize;
    let mut names = Vec::new();
    for entry in entries.flatten() {
        count += 1;
        let name = entry.file_name().to_string_lossy().to_string();
        names.push(name.clone());
        if !allowed.contains(&name) {
            unknown += 1;
            outcome.err(
                "E_JUNK",
                format!("根目录出现未登记条目: {name}（未在 rules/layout.json 登记）"),
            );
        }
    }
    names.sort();
    outcome.data["entries"] = json!(count);
    outcome.data["unknown"] = json!(unknown);
    outcome.data["names"] = json!(names);
    Ok(outcome)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    fn temp_root(tag: &str, layout: &str) -> std::path::PathBuf {
        let root = std::env::temp_dir().join(format!("thorndike-junk-{tag}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(root.join("rules")).unwrap();
        fs::write(root.join("rules/layout.json"), layout).unwrap();
        root
    }

    #[test]
    fn flags_unregistered_root_entry() {
        let root = temp_root(
            "stray",
            r#"{"entries":[{"path":"README.md"},{"path":"zh"},{"path":"rules"}]}"#,
        );
        fs::write(root.join("README.md"), "ok").unwrap();
        fs::create_dir_all(root.join("zh")).unwrap();
        fs::write(root.join("stray.tmp"), "bad").unwrap();
        let outcome = check(&root).unwrap();
        assert_eq!(outcome.errors.len(), 1);
        assert!(outcome.errors[0].message.contains("stray.tmp"));
        assert_eq!(outcome.data["unknown"], 1);
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn accepts_registered_root_entries() {
        let root = temp_root(
            "ok",
            r#"{"entries":[{"path":"README.md"},{"path":"zh/SUMMARY.md"},{"path":"rules"}]}"#,
        );
        fs::write(root.join("README.md"), "ok").unwrap();
        fs::create_dir_all(root.join("zh")).unwrap();
        let outcome = check(&root).unwrap();
        assert!(outcome.is_ok(), "{:?}", outcome.errors);
        assert_eq!(outcome.data["unknown"], 0);
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn missing_layout_is_missing_input() {
        let root = std::env::temp_dir().join(format!("thorndike-junk-nolayout-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(&root).unwrap();
        let err = check(&root).unwrap_err();
        assert_eq!(err.exit_code(), 2);
        let _ = fs::remove_dir_all(&root);
    }
}
