//! `check junk`：根目录白名单核查与 Git 索引卫生检查（ADR-0023、ADR-0127、ADR-0153）。
//!
//! Git 索引卫生（存在 `.git` 时启用，`git ls-files -z` 口径）：拒绝含控制字符／反斜杠／`..`／
//! 段尾空格或点号的异常路径，拒绝 `.py`（R-14 零 Python）与 `.pdf` 入库，拒绝单文件超过 10 MiB。
//!
//! 白名单唯一事实源为 `rules/layout.json` 的 `entries[].path`（根级首段）。
//! 路径须为合法 POSIX 相对路径；`tracked=true` 条目须真实存在，
//! `tracked=false` 的本地运行态条目只按名字放行、不检查存在性。

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::process::Command;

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

/// Git 索引中单个文件体积上限（10 MiB；当前最大的 TBX 机器源约 7.8 MiB）。
pub const MAX_TRACKED_BYTES: u64 = 10 * 1024 * 1024;

/// 校验 Git 索引内相对路径本身是否合规（POSIX 斜杠、无控制字符、无 `..`、段尾无空格或点号）。
fn tracked_path_issue(path: &str) -> Option<String> {
    if path.is_empty() {
        return Some("路径为空".to_string());
    }
    if path.starts_with('/') || path.starts_with('\\') {
        return Some("路径为绝对路径".to_string());
    }
    if path.chars().any(char::is_control) {
        return Some("路径含控制字符（如 CR/LF）".to_string());
    }
    if path.contains('\\') {
        return Some("路径含反斜杠".to_string());
    }
    if path
        .split('/')
        .next()
        .is_some_and(|seg| seg.len() == 2 && seg.ends_with(':'))
    {
        return Some("路径含盘符前缀".to_string());
    }
    for segment in path.split('/') {
        if segment.is_empty() {
            return Some("路径含空段".to_string());
        }
        if segment == "." || segment == ".." {
            return Some(format!("路径含非法段 `{segment}`"));
        }
        if segment.ends_with(' ') || segment.ends_with('.') {
            return Some("路径段以空格或点号结尾".to_string());
        }
    }
    None
}

/// 读取 Git 索引全部路径（NUL 分隔，避免换行/控制字符文件名被按行切开）。
fn git_ls_files(root: &Path) -> Result<Vec<String>, String> {
    let output = Command::new("git")
        .args(["ls-files", "-z", "--"])
        .current_dir(root)
        .env_remove("GIT_DIR")
        .env_remove("GIT_WORK_TREE")
        .env_remove("GIT_INDEX_FILE")
        .env_remove("GIT_CONFIG")
        .env_remove("GIT_CONFIG_PARAMETERS")
        .env_remove("GIT_CONFIG_COUNT")
        .env_remove("GIT_OBJECT_DIRECTORY")
        .env_remove("GIT_ALTERNATE_OBJECT_DIRECTORIES")
        .env_remove("GIT_SSH_COMMAND")
        .env_remove("GIT_PROXY_COMMAND")
        .output()
        .map_err(|e| format!("git 不可用: {e}"))?;
    if !output.status.success() {
        return Err(format!(
            "git ls-files 失败（退出码 {:?}）：{}",
            output.status.code(),
            String::from_utf8_lossy(&output.stderr).trim()
        ));
    }
    let mut out = Vec::new();
    for raw in output.stdout.split(|b| *b == 0) {
        if raw.is_empty() {
            continue;
        }
        let path = std::str::from_utf8(raw).map_err(|_| "git 索引含非 UTF-8 路径".to_string())?;
        out.push(path.to_string());
    }
    Ok(out)
}

/// 核查 Git 索引中的路径卫生、禁止入库扩展名与超大文件（仅当 `root/.git` 存在时执行）。
fn check_tracked_git_entries(root: &Path, outcome: &mut Outcome) {
    if !root.join(".git").exists() {
        return;
    }
    let paths = match git_ls_files(root) {
        Ok(paths) => paths,
        Err(reason) => {
            outcome.err("E_GIT_LSFILES", reason);
            return;
        }
    };
    let mut seen: BTreeSet<&str> = BTreeSet::new();
    for p in &paths {
        if !seen.insert(p.as_str()) {
            outcome.err("E_GIT_DUP", format!("git 索引重复路径：{p}"));
        }
        if let Some(reason) = tracked_path_issue(p) {
            outcome.err("E_GIT_PATH", format!("Git 索引路径违规（{reason}）：{p:?}"));
        }
        let lower = p.to_ascii_lowercase();
        if lower.ends_with(".py") {
            outcome.err("E_GIT_PY", format!("禁止入库 Python 脚本（R-14 / rules/05 R8.4）：{p}"));
        }
        if lower.ends_with(".pdf") {
            outcome.err("E_GIT_PDF", format!("PDF 文件禁止入库（应存本地 `_sources/`）：{p}"));
        }
        let full = root.join(PathBuf::from(p));
        if let Ok(meta) = std::fs::symlink_metadata(&full)
            && meta.is_file()
            && !meta.file_type().is_symlink()
            && meta.len() > MAX_TRACKED_BYTES
        {
            outcome.err(
                "E_GIT_SIZE",
                format!(
                    "入库文件超过 {} 字节上限（{} 字节）：{p}",
                    MAX_TRACKED_BYTES,
                    meta.len()
                ),
            );
        }
    }
    outcome.data["tracked_git_files"] = json!(paths.len());
}

/// 执行根目录白名单与 Git 索引卫生检查。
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
    let errors_before_git = outcome.errors.len();
    check_tracked_git_entries(root, &mut outcome);
    outcome.data["git_issues"] = json!(outcome.errors.len() - errors_before_git);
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

    fn git(root: &Path, args: &[&str]) -> bool {
        Command::new("git")
            .args(args)
            .current_dir(root)
            .env_remove("GIT_DIR")
            .env_remove("GIT_WORK_TREE")
            .env_remove("GIT_INDEX_FILE")
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .status()
            .is_ok_and(|s| s.success())
    }

    #[test]
    fn tracked_path_issues_cover_cr_backslash_traversal_and_trailing_dot() {
        assert!(tracked_path_issue("specs/001/a.md").is_none());
        assert!(tracked_path_issue("specs\r/001/a.md").is_some());
        assert!(tracked_path_issue("dir/file.md\r").is_some());
        assert!(tracked_path_issue("dir\\file.md").is_some());
        assert!(tracked_path_issue("C:/x.md").is_some());
        assert!(tracked_path_issue("/abs.md").is_some());
        assert!(tracked_path_issue("a/../b.md").is_some());
        assert!(tracked_path_issue("a//b.md").is_some());
        assert!(tracked_path_issue("a./b.md").is_some());
        assert!(tracked_path_issue("dir /a.md").is_some());
        assert!(tracked_path_issue("").is_some());
    }

    #[test]
    fn git_index_hygiene_flags_py_pdf_and_oversize_files() {
        let root = temp_root("git-hygiene", r#"{"entries":[{"path":"rules"}]}"#);
        assert!(git(&root, &["init", "-q"]));
        fs::create_dir_all(root.join("rules")).unwrap();
        fs::write(root.join("rules/layout.json"), r#"{"entries":[{"path":"rules"}]}"#).unwrap();
        fs::write(root.join("keep.md"), b"ok").unwrap();
        fs::write(root.join("draft.py"), b"print(1)\n").unwrap();
        fs::write(root.join("sample.pdf"), b"%PDF-1.4").unwrap();
        fs::write(root.join("huge.bin"), vec![0u8; (MAX_TRACKED_BYTES + 1) as usize]).unwrap();
        assert!(git(
            &root,
            &[
                "add",
                "rules/layout.json",
                "keep.md",
                "draft.py",
                "sample.pdf",
                "huge.bin"
            ]
        ));
        let outcome = check(&root).unwrap();
        let codes = codes(&outcome);
        assert!(codes.contains(&"E_GIT_PY"), "{codes:?}");
        assert!(codes.contains(&"E_GIT_PDF"), "{codes:?}");
        assert!(codes.contains(&"E_GIT_SIZE"), "{codes:?}");
        assert_eq!(outcome.data["git_issues"], 3);

        assert!(git(
            &root,
            &["rm", "--cached", "-q", "draft.py", "sample.pdf", "huge.bin"]
        ));
        let clean = check(&root).unwrap();
        assert_eq!(clean.data["git_issues"], 0, "{:?}", clean.errors);
        assert_eq!(clean.data["tracked_git_files"], 2);
        let _ = fs::remove_dir_all(&root);
    }
}
