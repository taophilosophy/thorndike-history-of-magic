//! `check junk`：根目录白名单核查（ADR-0023、ADR-0127）。
//!
//! 白名单唯一事实源为 `rules/layout.json` 的 `entries[].path`（根级首段）。
//! 路径须为合法 POSIX 相对路径；`tracked=true` 条目须真实存在，
//! `tracked=false` 的本地运行态条目只按名字放行、不检查存在性。

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use serde_json::{Value, json};

use crate::outcome::{AppError, Outcome};
use crate::util::rel;

/// 校验白名单路径为合法 POSIX 相对路径。
///
/// 拒绝空串、反斜杠、绝对路径（含 Windows 盘符）、空段、`.` 与 `..`。
fn validate_path(path: &str) -> Result<(), String> {
    if path.is_empty() {
        return Err("路径为空".to_string());
    }
    if path.contains('\\') {
        return Err("路径含反斜杠".to_string());
    }
    if path.starts_with('/') {
        return Err("路径为绝对路径".to_string());
    }
    if path.contains(':') {
        return Err("路径含盘符或冒号".to_string());
    }
    if path.chars().any(char::is_control) {
        return Err("路径含控制字符".to_string());
    }
    for segment in path.split('/') {
        if segment.is_empty() {
            return Err("路径含空段".to_string());
        }
        if segment == "." || segment == ".." {
            return Err(format!("路径含非法段 `{segment}`"));
        }
    }
    Ok(())
}

/// 从 `rules/layout.json` 的 `entries[].path` 生成根级白名单（取合法路径首段），
/// 并把条目级错误直接记入 `outcome`。
fn load_allowed(root: &Path, outcome: &mut Outcome) -> Result<BTreeSet<String>, AppError> {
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
    let mut seen: BTreeSet<String> = BTreeSet::new();
    let mut folded: BTreeMap<String, String> = BTreeMap::new();
    for (index, entry) in entries.iter().enumerate() {
        let path_value = entry.get("path");
        let Some(path_value) = path_value else {
            outcome.err("E_LAYOUT_FIELD", format!("entries[{index}] 缺少 path 字段"));
            continue;
        };
        let Some(entry_path) = path_value.as_str() else {
            outcome.err(
                "E_LAYOUT_FIELD",
                format!("entries[{index}].path 不是字符串: {path_value}"),
            );
            continue;
        };
        if entry_path.is_empty() {
            outcome.err("E_LAYOUT_FIELD", format!("entries[{index}].path 为空"));
            continue;
        }
        if let Err(reason) = validate_path(entry_path) {
            outcome.err(
                "E_LAYOUT_FIELD",
                format!("entries[{index}].path 非法（{reason}）: {entry_path}"),
            );
            continue;
        }
        let Some(top) = entry_path.split('/').next() else {
            outcome.err(
                "E_LAYOUT_FIELD",
                format!("entries[{index}].path 无法提取首段: {entry_path}"),
            );
            continue;
        };
        allowed.insert(top.to_string());
        if !seen.insert(entry_path.to_string()) {
            outcome.err("E_LAYOUT_DUP", format!("layout.json 重复登记路径: {entry_path}"));
            continue;
        }
        let key = entry_path.to_lowercase();
        if let Some(previous) = folded.get(&key)
            && previous != entry_path
        {
            outcome.err(
                "E_LAYOUT_CASEFOLD",
                format!("layout.json 仅大小写不同的重复路径: {previous} 与 {entry_path}"),
            );
        } else {
            folded.insert(key, entry_path.to_string());
        }
        let tracked = entry.get("tracked").and_then(Value::as_bool).unwrap_or(false);
        if tracked && !root.join(entry_path).exists() {
            outcome.err(
                "E_LAYOUT_MISSING",
                format!("layout.json 登记为 tracked=true 的条目不存在: {entry_path}"),
            );
        }
    }
    outcome.data["layout_entries"] = json!(entries.len());
    Ok(allowed)
}

/// 执行根目录白名单检查。
pub fn check(root: &Path) -> Result<Outcome, AppError> {
    let mut outcome = Outcome::new(json!({"entries": 0, "unknown": 0}));
    let allowed = load_allowed(root, &mut outcome)?;
    let entries = std::fs::read_dir(root).map_err(|e| AppError::Missing(format!("无法读取根目录: {e}")))?;
    let mut count = 0usize;
    let mut unknown = 0usize;
    let mut names = Vec::new();
    for entry in entries {
        let entry = entry.map_err(|e| AppError::Data(format!("读取根目录项失败: {e}")))?;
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

    fn codes(outcome: &Outcome) -> Vec<&str> {
        outcome.errors.iter().map(|finding| finding.code.as_str()).collect()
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
            r#"{"entries":[{"path":"README.md","tracked":true},{"path":"zh/SUMMARY.md"},{"path":"rules","tracked":true}]}"#,
        );
        fs::write(root.join("README.md"), "ok").unwrap();
        fs::create_dir_all(root.join("zh")).unwrap();
        let outcome = check(&root).unwrap();
        assert!(outcome.is_ok(), "{:?}", outcome.errors);
        assert_eq!(outcome.data["unknown"], 0);
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn rejects_invalid_paths_and_does_not_extract_their_first_segment() {
        let root = temp_root(
            "invalid",
            r#"{"entries":[
                {"path":"rules","tracked":true},
                {"path":"README.md","tracked":true},
                {"path":"zh/ok.md"},
                {"path":"../escape"},
                {"path":"./relative"},
                {"path":"zh//empty"},
                {"path":"/absolute"},
                {"path":"C:/windows"},
                {"path":"back\\slash"},
                {"path":""},
                {"path":17},
                {"tracked":true}
            ]}"#,
        );
        fs::write(root.join("README.md"), "ok").unwrap();
        fs::create_dir_all(root.join("zh")).unwrap();
        let outcome = check(&root).unwrap();
        assert!(!outcome.is_ok(), "{:?}", outcome.errors);
        let field_errors = outcome
            .errors
            .iter()
            .filter(|finding| finding.code == "E_LAYOUT_FIELD")
            .count();
        assert_eq!(field_errors, 9, "{:?}", outcome.errors);
        assert_eq!(outcome.data["layout_entries"], 12);
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn flags_duplicate_exact_and_casefold_paths() {
        let root = temp_root(
            "dup",
            r#"{"entries":[
                {"path":"rules","tracked":true},
                {"path":"docs/a.md"},
                {"path":"docs/a.md"},
                {"path":"Docs/B.md"},
                {"path":"docs/b.md"}
            ]}"#,
        );
        let outcome = check(&root).unwrap();
        let codes = codes(&outcome);
        assert!(codes.contains(&"E_LAYOUT_DUP"), "{codes:?}");
        assert!(codes.contains(&"E_LAYOUT_CASEFOLD"), "{codes:?}");
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn checks_tracked_entries_exist_but_ignores_untracked_runtime_entries() {
        let root = temp_root(
            "tracked",
            r#"{"entries":[
                {"path":"rules","tracked":true},
                {"path":"README.md","tracked":true},
                {"path":"_sources","tracked":false},
                {"path":"state","tracked":false}
            ]}"#,
        );
        let outcome = check(&root).unwrap();
        let codes = codes(&outcome);
        assert!(codes.contains(&"E_LAYOUT_MISSING"), "{codes:?}");
        let missing = outcome
            .errors
            .iter()
            .filter(|finding| finding.code == "E_LAYOUT_MISSING")
            .count();
        assert_eq!(missing, 1, "{:?}", outcome.errors);
        assert!(outcome.errors[0].message.contains("README.md"));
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
