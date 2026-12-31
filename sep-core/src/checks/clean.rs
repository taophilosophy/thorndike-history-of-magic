use crate::{Diagnostic, EXIT_OK, EXIT_VIOLATION, Envelope};
use rayon::prelude::*;
use serde::Serialize;
use serde_json::json;
use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::SystemTime;

// 本书适配（ADR-0173）：`_sources` 为只读底本与派生归档，禁止扫描与删除；
// `target` 为 `rules/layout.json` 登记的构建产物目录，交由 `run_cache` 分级核算，
// 不再作为「未登记垃圾」逐项报红（否则 CI 构建后 strict 门必红）。
const SKIP_DIRS: [&str; 14] = [
    ".git",
    "node_modules",
    "en",
    "html",
    "ru",
    "zh",
    "baseline",
    "script",
    ".specify",
    ".zcode",
    ".mimosa",
    ".secrets",
    "_sources",
    "target",
];
// 保护件分两表：REQUIRED_PATHS 为本书必须存在的治理锚点（用于存在性断言）；
// PROTECTED_PATHS 为清理器绝不可触碰的目录／文件前缀（不把 `specs` 整体列入，
// 以免阻断 `specs/**/results/**/__pycache__` 等未跟踪垃圾的检出与清理）。
const REQUIRED_PATHS: [&str; 7] = ["en", "zh", "baseline", "zh/SUMMARY.md", "rules", "specs", "Cargo.toml"];
const PROTECTED_PATHS: [&str; 6] = ["en", "zh", "baseline", "zh/SUMMARY.md", "_sources", ".specify"];
const JUNK_DIRS: [&str; 5] = [
    "__pycache__",
    ".pytest_cache",
    ".mypy_cache",
    ".ruff_cache",
    ".screenshots",
];
const JUNK_FILES: [&str; 3] = [".DS_Store", "Thumbs.db", "desktop.ini"];
const JUNK_SUFFIXES: [&str; 6] = [".pyc", ".pyo", ".tmp", ".bak", ".swp", ".log"];
const NEVER_DELETE: [&str; 2] = [".secrets", ".env"];

fn budget_for(kind: &str) -> u64 {
    crate::clean_policy::budget_bytes(kind)
}

fn retention_days_for(kind: &str) -> u32 {
    crate::clean_policy::retention_days(kind)
}

#[derive(Debug, Serialize, Clone)]
struct Target {
    path: String,
    kind: &'static str,
}

#[derive(Debug, Serialize)]
struct Report {
    targets: Vec<Target>,
    issues: Vec<String>,
    ok: bool,
}

fn posix(path: &Path) -> String {
    path.to_string_lossy().replace('\\', "/")
}

fn tracked_set(root: &Path) -> Result<HashSet<String>, String> {
    let out = Command::new("git")
        .args(["ls-files", "-z"])
        .current_dir(root)
        .env("GIT_TERMINAL_PROMPT", "0")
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
        .map_err(|e| format!("git 不可用：{e}"))?;
    if !out.status.success() {
        return Err("git ls-files 失败".to_string());
    }
    Ok(out
        .stdout
        .split(|b| *b == 0)
        .filter(|p| !p.is_empty())
        .map(|p| String::from_utf8_lossy(p).to_string())
        .collect())
}

fn under(rel: &str, prefixes: &[&str]) -> bool {
    prefixes.iter().any(|p| rel == *p || rel.starts_with(&format!("{p}/")))
}

fn is_junk_dir(_rel: &str, name: &str) -> bool {
    JUNK_DIRS.contains(&name)
}

fn is_junk_file(_rel: &str, name: &str) -> bool {
    JUNK_FILES.contains(&name) || JUNK_SUFFIXES.iter().any(|suffix| name.ends_with(suffix))
}

fn tracked_dirs(tracked: &HashSet<String>) -> HashSet<String> {
    let mut dirs = HashSet::new();
    for item in tracked {
        let mut p = item.as_str();
        while let Some(i) = p.rfind('/') {
            p = &p[..i];
            dirs.insert(p.to_string());
        }
    }
    dirs
}

fn handle_dir(root: &Path, path: &Path, tracked: &HashSet<String>, dirs: &HashSet<String>, out: &mut Vec<Target>) {
    let name = path.file_name().unwrap_or_default().to_string_lossy().to_string();
    if name.contains('\\') || name.chars().any(char::is_control) {
        return;
    }
    let Ok(meta) = fs::symlink_metadata(path) else {
        return;
    };
    if meta.file_type().is_symlink() || !meta.is_dir() {
        return;
    }
    let rel = posix(path.strip_prefix(root).unwrap_or(path));
    if SKIP_DIRS.contains(&name.as_str()) || under(&rel, &PROTECTED_PATHS) || under(&rel, &NEVER_DELETE) {
        return;
    }
    if is_junk_dir(&rel, &name) {
        if !dirs.contains(&rel) {
            out.push(Target { path: rel, kind: "dir" });
        }
        return;
    }
    scan_children(root, path, tracked, dirs, out);
}

fn handle_file(root: &Path, path: &Path, tracked: &HashSet<String>, out: &mut Vec<Target>) {
    let name = path.file_name().unwrap_or_default().to_string_lossy().to_string();
    if name.contains('\\') || name.chars().any(char::is_control) {
        return;
    }
    let Ok(meta) = fs::symlink_metadata(path) else {
        return;
    };
    if meta.file_type().is_symlink() || !meta.is_file() {
        return;
    }
    let rel = posix(path.strip_prefix(root).unwrap_or(path));
    if under(&rel, &PROTECTED_PATHS) || under(&rel, &NEVER_DELETE) {
        return;
    }
    if tracked.contains(&rel) {
        return;
    }
    if is_junk_file(&rel, &name) {
        out.push(Target {
            path: rel,
            kind: "file",
        });
    }
}

fn scan_children(root: &Path, dir: &Path, tracked: &HashSet<String>, dirs: &HashSet<String>, out: &mut Vec<Target>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    let mut subdirs: Vec<PathBuf> = Vec::new();
    let mut files: Vec<PathBuf> = Vec::new();
    for entry in entries.flatten() {
        let path = entry.path();
        let Ok(meta) = fs::symlink_metadata(&path) else {
            continue;
        };
        if meta.file_type().is_symlink() {
            continue;
        }
        if meta.is_dir() {
            subdirs.push(path);
        } else if meta.is_file() {
            files.push(path);
        }
    }
    subdirs.sort();
    files.sort();
    for path in subdirs {
        handle_dir(root, &path, tracked, dirs, out);
    }
    for path in files {
        handle_file(root, &path, tracked, out);
    }
}

fn protected_issues(root: &Path, targets: &[Target]) -> Vec<String> {
    let mut issues = Vec::new();
    for p in REQUIRED_PATHS {
        if !root.join(p).exists() {
            issues.push(format!("保护件缺失：{p}"));
        }
    }
    for target in targets {
        if under(&target.path, &PROTECTED_PATHS) || under(&target.path, &NEVER_DELETE) {
            issues.push(format!("越界目标：{}", target.path));
        }
    }
    issues
}

fn delete(root: &Path, target: &Target) -> Result<(), String> {
    let root_canon = fs::canonicalize(root).map_err(|e| format!("解析仓库根失败: {e}"))?;
    let path = root.join(&target.path);
    let meta = fs::symlink_metadata(&path).map_err(|e| format!("{}：{e}", target.path))?;
    if meta.file_type().is_symlink() {
        return Err(format!("{}：拒绝删除符号链接", target.path));
    }
    let canon = fs::canonicalize(&path).map_err(|e| format!("{}：{e}", target.path))?;
    if !canon.starts_with(&root_canon) {
        return Err(format!("{}：目标越出仓库根，拒绝删除", target.path));
    }
    let result = if target.kind == "dir" {
        if !meta.is_dir() {
            return Err(format!("{}：目标不再是目录", target.path));
        }
        fs::remove_dir_all(&path)
    } else {
        if !meta.is_file() {
            return Err(format!("{}：目标不再是普通文件", target.path));
        }
        fs::remove_file(&path)
    };
    result.map_err(|e| format!("{}：{e}", target.path))
}

#[derive(Debug, Serialize)]
struct CacheTarget {
    path: String,
    kind: &'static str,
    files: usize,
    bytes: u64,
    budget_bytes: u64,
    over_budget: bool,
    age_days: u32,
    retention_days: u32,
    eligible: bool,
    reason: &'static str,
    /// 逐文件保留期模式（state／script）：超过保留期的文件数与字节数。
    eligible_files: usize,
    eligible_bytes: u64,
}

#[derive(Debug, Serialize)]
struct ClassBudget {
    kind: &'static str,
    budget_bytes: u64,
    used_bytes: u64,
    over_budget: bool,
}

#[derive(Debug, Serialize)]
struct CacheReport {
    schema: &'static str,
    dry_run: bool,
    targets: Vec<CacheTarget>,
    total_bytes: u64,
    /// 按类别去重后的预算合计（不随同类别子目录数重复计）。
    budget_bytes: u64,
    over_budget: bool,
    over_budget_targets: Vec<String>,
    class_budgets: Vec<ClassBudget>,
    never_deleted: Vec<String>,
    deleted: Vec<String>,
    failures: Vec<String>,
}

fn dir_usage(path: &Path) -> (usize, u64, Option<SystemTime>) {
    let mut files = 0usize;
    let mut bytes = 0u64;
    // “最新活动”以文件 mtime 为准；空目录才回落到目录自身 mtime
    // （目录 mtime 在增删时更新，新建目录即 now，会把回拨过的文件拉回）。
    let mut newest: Option<SystemTime> = None;
    let mut stack = vec![path.to_path_buf()];
    while let Some(dir) = stack.pop() {
        let Ok(entries) = fs::read_dir(&dir) else { continue };
        for entry in entries.flatten() {
            let p = entry.path();
            let Ok(meta) = fs::symlink_metadata(&p) else { continue };
            if meta.file_type().is_symlink() {
                continue;
            }
            if meta.is_dir() {
                stack.push(p);
            } else {
                files += 1;
                bytes += meta.len();
                if let Ok(modified) = meta.modified()
                    && newest.is_none_or(|n| modified > n)
                {
                    newest = Some(modified);
                }
            }
        }
    }
    if newest.is_none() {
        newest = fs::metadata(path).ok().and_then(|m| m.modified().ok());
    }
    (files, bytes, newest)
}

/// 目录最新 mtime 距今的天数（时钟偏差按 0 计）。
fn age_days(newest: Option<SystemTime>) -> u32 {
    let Some(t) = newest else { return 0 };
    match SystemTime::now().duration_since(t) {
        Ok(d) => (d.as_secs() / 86_400).min(u32::MAX as u64) as u32,
        Err(_) => 0,
    }
}

/// 逐文件保留期：返回目录下 mtime 距今 ≥ `retention` 天的普通文件（不跟随符号链接）。
/// 用于 `state/`（运行报告，30 天）与 `script/`（会话草稿，7 天）：按目录整体删除
/// 会被“最近有新文件”无限推迟，故按文件年龄精细清理。
fn expired_files(path: &Path, retention: u32) -> Vec<PathBuf> {
    let cut_secs = retention as u64 * 86_400;
    let now = SystemTime::now();
    let mut out = Vec::new();
    let mut stack = vec![path.to_path_buf()];
    while let Some(dir) = stack.pop() {
        let Ok(entries) = fs::read_dir(&dir) else { continue };
        for entry in entries.flatten() {
            let p = entry.path();
            let Ok(meta) = fs::symlink_metadata(&p) else { continue };
            if meta.file_type().is_symlink() {
                continue;
            }
            if meta.is_dir() {
                stack.push(p);
            } else if let Ok(modified) = meta.modified() {
                let age = now.duration_since(modified).map(|d| d.as_secs()).unwrap_or(0);
                if age >= cut_secs {
                    out.push(p);
                }
            }
        }
    }
    out.sort();
    out
}

/// 删除 `expired_files` 列出的文件并回收空目录（自底向上；不删根目录本身）。
fn prune_expired(root: &Path, rel: &str, retention: u32) -> Result<usize, String> {
    let base = root.join(rel);
    let files = expired_files(&base, retention);
    let count = files.len();
    let mut dirs: HashSet<PathBuf> = HashSet::new();
    for f in &files {
        fs::remove_file(f).map_err(|e| format!("{}：{e}", f.display()))?;
        let mut parent = f.parent();
        while let Some(dir) = parent {
            if dir == base || !dir.starts_with(&base) {
                break;
            }
            dirs.insert(dir.to_path_buf());
            parent = dir.parent();
        }
    }
    // 由深到浅清理空目录；非空目录保留。
    let mut ordered: Vec<PathBuf> = dirs.into_iter().collect();
    ordered.sort_by_key(|p| std::cmp::Reverse(p.components().count()));
    for dir in ordered {
        let _ = fs::remove_dir(&dir);
    }
    Ok(count)
}

/// 缓存清理：只处理白名单缓存目录；默认干跑，`--go` 才删除。
/// `include_target` 允许删除 Rust 构建目录与 sccache；
/// `include_mimosa` 允许删除安全扫描插件缓存（约 90 万文件）；
/// `include_state`／`include_script`／`include_site` 分别允许删除运行报告、会话草稿与站点产物。
pub fn run_cache(
    root: &Path,
    go: bool,
    include_target: bool,
    include_mimosa: bool,
    include_state: bool,
    include_script: bool,
    include_site: bool,
) -> Envelope {
    // ADR-0111／ADR-0173：根 `target` 拆解为按 7 天保留期可显式清理的子目录；
    // `target/release` 不入候选（保留两二进制，`check toolchain`／CI 门禁依赖）。
    let candidates: [(&str, &str, bool); 25] = [
        (".mimosa", "tool-cache", include_mimosa),
        ("en/.mimosa", "tool-cache", include_mimosa),
        ("sep-core/.mimosa", "tool-cache", include_mimosa),
        ("sep-core/target", "rust-build", include_target),
        ("target/debug", "rust-build", include_target),
        ("target/incremental", "rust-build", include_target),
        ("target/llvm-cov-target", "rust-build", include_target),
        ("target/llvm-cov", "rust-build", include_target),
        ("target/gnullvm-trial", "rust-build", include_target),
        ("target/audit-work", "rust-build", include_target),
        ("target/audit-report", "rust-build", include_target),
        ("target/doc", "rust-build", include_target),
        (".sccache", "build-accel", include_target),
        (".vitepress/cache", "site-cache", include_site),
        (".vitepress/dist", "site-build", include_site),
        ("public/mathjax", "site-build", include_site),
        ("node_modules/.cache", "node-cache", include_site),
        (".pytest_cache", "python-cache", true),
        (".mypy_cache", "python-cache", true),
        (".ruff_cache", "python-cache", true),
        ("__pycache__", "python-cache", true),
        ("tools/__pycache__", "python-cache", true),
        ("script/__pycache__", "python-cache", true),
        ("state", "run-report", include_state),
        ("script", "session-draft", include_script),
    ];
    let root_canon = fs::canonicalize(root).unwrap_or_else(|_| root.to_path_buf());
    let scanned: Vec<Option<CacheTarget>> = candidates
        .par_iter()
        .map(|(rel, kind, eligible_by_flag)| {
            let path = root.join(rel);
            let Ok(meta) = fs::symlink_metadata(&path) else {
                return None;
            };
            let budget = budget_for(kind);
            let retention = retention_days_for(kind);
            let excluded = |reason: &'static str| {
                Some(CacheTarget {
                    path: (*rel).to_string(),
                    kind,
                    files: 0,
                    bytes: 0,
                    budget_bytes: budget,
                    over_budget: false,
                    age_days: 0,
                    retention_days: retention,
                    eligible: false,
                    reason,
                    eligible_files: 0,
                    eligible_bytes: 0,
                })
            };
            if meta.file_type().is_symlink() {
                return excluded("symlink");
            }
            if !meta.is_dir() {
                return None;
            }
            let canon = fs::canonicalize(&path).unwrap_or_else(|_| path.clone());
            if !canon.starts_with(&root_canon) {
                return excluded("outside-root");
            }
            if under(rel, &NEVER_DELETE) || under(rel, &PROTECTED_PATHS) {
                return excluded("protected");
            }
            let (files, bytes, newest) = dir_usage(&path);
            let age = age_days(newest);
            // 逐文件保留期：state（运行报告）与 script（会话草稿）按文件年龄删旧留新，
            // 避免目录里只要有一个新文件就把整目录永久挡在保留期内。
            let per_file = matches!(*kind, "run-report" | "session-draft");
            let (eligible_files, eligible_bytes) = if per_file {
                let expired = expired_files(&path, retention);
                let eb: u64 = expired
                    .iter()
                    .filter_map(|p| fs::symlink_metadata(p).ok())
                    .map(|m| m.len())
                    .sum();
                (expired.len(), eb)
            } else {
                (0, 0)
            };
            let has_expired = eligible_files > 0;
            let over_retention = age >= retention;
            let eligible = *eligible_by_flag && if per_file { has_expired } else { over_retention };
            let reason = if !*eligible_by_flag {
                "flag-required"
            } else if !(if per_file { has_expired } else { over_retention }) {
                "retention"
            } else {
                "eligible"
            };
            Some(CacheTarget {
                path: (*rel).to_string(),
                kind,
                files,
                bytes,
                budget_bytes: budget,
                over_budget: bytes > budget,
                age_days: age,
                retention_days: retention,
                eligible,
                reason,
                eligible_files,
                eligible_bytes,
            })
        })
        .collect();
    let mut targets: Vec<CacheTarget> = scanned.into_iter().flatten().collect();
    targets.sort_by(|a, b| a.path.cmp(&b.path));
    let total_bytes: u64 = targets.iter().map(|t| t.bytes).sum();
    let mut usage: std::collections::BTreeMap<&'static str, u64> = std::collections::BTreeMap::new();
    for t in &targets {
        *usage.entry(t.kind).or_insert(0) += t.bytes;
    }
    // 预算按类别去重：同一 `rust-build` 类别下的 target/debug 等子目录共享 4 GiB 预算，
    // 不随子目录数量重复累加；类合计超预算时一并登记 `class:<kind>`。
    let mut class_budgets: Vec<ClassBudget> = Vec::new();
    let mut budget_bytes: u64 = 0;
    let mut over_budget_targets: Vec<String> = targets
        .iter()
        .filter(|t| t.over_budget)
        .map(|t| t.path.clone())
        .collect();
    for (kind, used) in usage {
        let budget = budget_for(kind);
        let over = used > budget;
        if over {
            over_budget_targets.push(format!("class:{kind}"));
        }
        budget_bytes += budget;
        class_budgets.push(ClassBudget {
            kind,
            budget_bytes: budget,
            used_bytes: used,
            over_budget: over,
        });
    }
    let never_deleted: Vec<String> = NEVER_DELETE
        .iter()
        .filter(|p| root.join(p).exists())
        .map(|p| (*p).to_string())
        .collect();
    let mut deleted = Vec::new();
    let mut failures = Vec::new();
    if go {
        for target in &targets {
            if !target.eligible || under(&target.path, &NEVER_DELETE) || under(&target.path, &PROTECTED_PATHS) {
                continue;
            }
            let per_file = matches!(target.kind, "run-report" | "session-draft");
            if per_file {
                match prune_expired(root, &target.path, target.retention_days) {
                    Ok(0) => {}
                    Ok(n) => deleted.push(format!("{}（{n} 个过期文件）", target.path)),
                    Err(err) => failures.push(err),
                }
                continue;
            }
            let path = root.join(&target.path);
            if !path.exists() {
                // 已被更早的 per-file 清理回收（如 script 逐文件清空 script/__pycache__），
                // 视为已删除，保持 --go 幂等。
                continue;
            }
            let dir_target = Target {
                path: target.path.clone(),
                kind: "dir",
            };
            match delete(root, &dir_target) {
                Ok(()) => deleted.push(target.path.clone()),
                Err(err) => failures.push(err),
            }
        }
    }
    let report = CacheReport {
        schema: "sep-cn-cache-report/1",
        dry_run: !go,
        targets,
        total_bytes,
        budget_bytes,
        over_budget: !over_budget_targets.is_empty(),
        over_budget_targets,
        class_budgets,
        never_deleted,
        deleted,
        failures: failures.clone(),
    };
    let exit = if failures.is_empty() { EXIT_OK } else { EXIT_VIOLATION };
    let mut envelope = Envelope::new("clean.cache", exit).with_data(serde_json::to_value(&report).unwrap_or(json!({})));
    // ADR-0111 §2／R5.4：超预算只告警并写报告，不自动删除。
    if let Some(warning) = over_budget_warning(&report.over_budget_targets) {
        envelope = envelope.with_warnings(vec![warning]);
    }
    if !failures.is_empty() {
        envelope = envelope.with_errors(vec![Diagnostic::error("E_CACHE", "缓存清理失败")]);
    }
    envelope
}

fn over_budget_warning(over_budget_targets: &[String]) -> Option<Diagnostic> {
    if over_budget_targets.is_empty() {
        return None;
    }
    Some(Diagnostic::warn(
        "W_CACHE_OVER_BUDGET",
        format!(
            "缓存超预算：{}（只告警、不自动删除，需显式 --go）",
            over_budget_targets.join("、")
        ),
    ))
}

fn collect(root: &Path, tracked: &HashSet<String>) -> Vec<Target> {
    let known_dirs = tracked_dirs(tracked);
    let mut children: Vec<PathBuf> = match fs::read_dir(root) {
        Ok(entries) => entries
            .flatten()
            .map(|e| e.path())
            .filter(|p| fs::symlink_metadata(p).is_ok_and(|m| !m.file_type().is_symlink()))
            .collect(),
        Err(_) => Vec::new(),
    };
    children.sort();
    // 顶层分支互不重叠（每个子项只属一个分支），并行遍历后统一排序。
    let per_branch: Vec<Vec<Target>> = children
        .par_iter()
        .map(|path| {
            let mut out = Vec::new();
            if path.is_dir() {
                handle_dir(root, path, tracked, &known_dirs, &mut out);
            } else {
                handle_file(root, path, tracked, &mut out);
            }
            out
        })
        .collect();
    let mut targets: Vec<Target> = per_branch.into_iter().flatten().collect();
    targets.sort_by(|a, b| a.path.cmp(&b.path));
    targets
}

pub fn run(root: &Path, _check: bool, strict: bool, go: bool) -> Envelope {
    let tracked = match tracked_set(root) {
        Ok(t) => t,
        Err(err) => {
            return Envelope::new("clean", 3).with_errors(vec![Diagnostic::error("E_GIT", err)]);
        }
    };
    let targets = collect(root, &tracked);
    let mut issues = if strict {
        protected_issues(root, &targets)
    } else {
        Vec::new()
    };
    let mut failures = Vec::new();
    if go {
        for target in &targets {
            if under(&target.path, &PROTECTED_PATHS) || under(&target.path, &NEVER_DELETE) {
                failures.push(format!("{}：受保护路径，拒绝删除", target.path));
                continue;
            }
            if let Err(err) = delete(root, target) {
                failures.push(err);
            }
        }
    }
    if !failures.is_empty() {
        issues.extend(failures);
    }
    let ok = issues.is_empty();
    let report = Report {
        targets,
        issues: issues.clone(),
        ok,
    };
    let exit = if ok { EXIT_OK } else { EXIT_VIOLATION };
    let mut envelope = Envelope::new("clean", exit).with_data(serde_json::to_value(&report).unwrap_or(json!({})));
    if !ok {
        envelope = envelope.with_errors(vec![Diagnostic::error("E_CLEAN", format!("{} 项问题", issues.len()))]);
    }
    envelope
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn constants_match_clean_policy_single_source() {
        // ADR-0174：规则文件 rules/clean-policy.json 是唯一事实源，清理器常量须与之一致。
        let p = crate::clean_policy::policy();
        assert_eq!(
            REQUIRED_PATHS.iter().map(|s| s.to_string()).collect::<Vec<_>>(),
            p.required_paths
        );
        assert_eq!(
            PROTECTED_PATHS.iter().map(|s| s.to_string()).collect::<Vec<_>>(),
            p.protected_paths
        );
        assert_eq!(
            NEVER_DELETE.iter().map(|s| s.to_string()).collect::<Vec<_>>(),
            p.never_delete
        );
        assert_eq!(SKIP_DIRS.iter().map(|s| s.to_string()).collect::<Vec<_>>(), p.skip_dirs);
        assert_eq!(JUNK_DIRS.iter().map(|s| s.to_string()).collect::<Vec<_>>(), p.junk.dirs);
        assert_eq!(
            JUNK_FILES.iter().map(|s| s.to_string()).collect::<Vec<_>>(),
            p.junk.files
        );
        assert_eq!(
            JUNK_SUFFIXES.iter().map(|s| s.to_string()).collect::<Vec<_>>(),
            p.junk.suffixes
        );
    }

    #[test]
    fn junk_paths_are_recognised() {
        // ADR-0173：`target` 是登记构建产物目录，归 run_cache 核算，不作未登记垃圾报红。
        assert!(!is_junk_dir("target", "target"));
        assert!(!is_junk_dir("sep-core/target", "target"));
        assert!(is_junk_dir("tools/__pycache__", "__pycache__"));
        assert!(is_junk_dir(".pytest_cache", ".pytest_cache"));
        assert!(is_junk_dir(".mypy_cache", ".mypy_cache"));
        assert!(is_junk_dir(".ruff_cache", ".ruff_cache"));
        assert!(is_junk_dir(".screenshots", ".screenshots"));
        assert!(!is_junk_dir("src/cache", "cache"));
        assert!(is_junk_file("state/a.tmp", "a.tmp"));
        assert!(is_junk_file("tools/x.pyc", "x.pyc"));
        assert!(!is_junk_file("state/keep.txt", "keep.txt"));
    }

    #[test]
    fn protected_prefixes_are_not_deleted() {
        assert!(under("zh/a.md", &PROTECTED_PATHS));
        assert!(under("baseline/entries.json", &PROTECTED_PATHS));
        assert!(!under("specs/x.md", &PROTECTED_PATHS));
    }

    fn clean_fixture(tag: &str) -> PathBuf {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .expect("system clock")
            .as_nanos();
        let root = std::env::temp_dir().join(format!("sep-clean-test-{}-{tag}-{nanos}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        for dir in [
            "en",
            "html",
            "baseline",
            "state",
            "tools/__pycache__",
            "target",
            "zh",
            "rules",
            "specs",
            "_sources",
        ] {
            fs::create_dir_all(root.join(dir)).expect("建 fixture 目录失败");
        }
        for rel in [
            "en/index.html",
            "html/x.md",
            "baseline/pin.json",
            "zh/SUMMARY.md",
            "rules/layout.json",
            "specs/README.md",
            "Cargo.toml",
            "_sources/1.fb2",
            "keep.txt",
            "state/a.tmp",
            "tools/__pycache__/x.pyc",
            "target/out.o",
        ] {
            fs::write(root.join(rel), "").expect("写 fixture 文件失败");
        }
        root
    }

    fn fixture_tracked() -> HashSet<String> {
        [
            "en/index.html",
            "html/x.md",
            "baseline/pin.json",
            "zh/SUMMARY.md",
            "rules/layout.json",
            "specs/README.md",
            "Cargo.toml",
            "_sources/1.fb2",
            "keep.txt",
        ]
        .iter()
        .map(|s| (*s).to_string())
        .collect()
    }

    #[test]
    fn collect_prunes_junk_dirs_and_keeps_tracked() {
        let root = clean_fixture("collect");
        let targets = collect(&root, &fixture_tracked());
        let rels: HashSet<&str> = targets.iter().map(|t| t.path.as_str()).collect();
        assert!(rels.contains("state/a.tmp"));
        assert!(rels.contains("tools/__pycache__"));
        assert!(!rels.contains("target"), "登记构建产物目录由 run_cache 处理");
        assert!(!rels.contains("_sources/1.fb2"));
        assert!(!rels.contains("keep.txt"));
        assert!(!rels.contains("en/index.html"));
        let kinds: std::collections::HashMap<&str, &str> = targets.iter().map(|t| (t.path.as_str(), t.kind)).collect();
        assert_eq!(kinds["state/a.tmp"], "file");
        fs::remove_dir_all(&root).expect("清理 fixture 失败");
    }

    #[test]
    fn delete_removes_only_targets() {
        let root = clean_fixture("delete");
        let targets = collect(&root, &fixture_tracked());
        let mut failures = Vec::new();
        for target in &targets {
            if let Err(err) = delete(&root, target) {
                failures.push(err);
            }
        }
        assert!(failures.is_empty(), "{failures:?}");
        assert!(root.join("target").exists(), "登记构建产物目录不得被 junk 清理删除");
        assert!(!root.join("state/a.tmp").exists());
        assert!(!root.join("tools/__pycache__").exists());
        assert!(root.join("keep.txt").exists());
        assert!(root.join("en/index.html").exists());
        fs::remove_dir_all(&root).expect("清理 fixture 失败");
    }

    #[test]
    fn protected_issues_detect_missing_summary() {
        let root = clean_fixture("protected");
        assert!(protected_issues(&root, &[]).is_empty());
        fs::remove_file(root.join("zh/SUMMARY.md")).expect("删 SUMMARY 失败");
        assert_eq!(protected_issues(&root, &[]), vec!["保护件缺失：zh/SUMMARY.md"]);
        fs::remove_dir_all(&root).expect("清理 fixture 失败");
    }

    fn backdate(path: &Path, days: u64) {
        let f = fs::OpenOptions::new().write(true).open(path).expect("backdate open");
        let t = SystemTime::now() - std::time::Duration::from_secs(days * 86_400);
        f.set_modified(t).expect("set mtime");
    }

    fn cache_fixture(tag: &str) -> PathBuf {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .expect("system clock")
            .as_nanos();
        let root = std::env::temp_dir().join(format!("sep-cache-test-{}-{tag}-{nanos}", std::process::id()));
        fs::create_dir_all(root.join("tools/__pycache__")).expect("fixture pycache");
        fs::write(root.join("tools/__pycache__/a.pyc"), b"abc").expect("fixture pyc");
        fs::create_dir_all(root.join(".mimosa")).expect("fixture mimosa");
        fs::write(root.join(".mimosa/cache.bin"), b"12345").expect("fixture cache");
        // 保留期 7 天：fixture 默认回拨 40 天，保证既有“可删”用例仍过。
        backdate(&root.join("tools/__pycache__/a.pyc"), 40);
        backdate(&root.join(".mimosa/cache.bin"), 40);
        root
    }

    #[test]
    fn cache_dry_run_reports_without_deleting() {
        let root = cache_fixture("dry");
        let env = run_cache(&root, false, false, false, false, false, false);
        assert_eq!(env.exit_code, EXIT_OK);
        let targets = env.data["targets"].as_array().expect("targets");
        assert_eq!(targets.len(), 2);
        let pyc = targets
            .iter()
            .find(|t| t["path"] == "tools/__pycache__")
            .expect("pycache target");
        assert_eq!(pyc["files"], 1);
        assert_eq!(pyc["bytes"], 3);
        assert_eq!(pyc["eligible"], true);
        let mimosa = targets.iter().find(|t| t["path"] == ".mimosa").expect("mimosa target");
        assert_eq!(mimosa["eligible"], false);
        assert_eq!(mimosa["reason"], "flag-required");
        assert!(root.join("tools/__pycache__/a.pyc").exists());
        assert!(root.join(".mimosa/cache.bin").exists());
        assert_eq!(env.data["dry_run"], true);
        fs::remove_dir_all(root).expect("cleanup");
    }

    #[test]
    fn cache_go_deletes_only_eligible_targets() {
        let root = cache_fixture("go");
        let env = run_cache(&root, true, false, false, false, false, false);
        assert_eq!(env.exit_code, EXIT_OK);
        assert!(!root.join("tools/__pycache__").exists());
        assert!(root.join(".mimosa/cache.bin").exists());
        let deleted = env.data["deleted"].as_array().expect("deleted");
        assert_eq!(deleted.len(), 1);
        assert_eq!(deleted[0], "tools/__pycache__");
        fs::remove_dir_all(root).expect("cleanup");
    }

    #[test]
    fn cache_go_with_flags_deletes_opt_in_targets() {
        let root = cache_fixture("flags");
        let env = run_cache(&root, true, true, true, false, false, false);
        assert_eq!(env.exit_code, EXIT_OK);
        assert!(!root.join("tools/__pycache__").exists());
        assert!(!root.join(".mimosa").exists());
        let deleted = env.data["deleted"].as_array().expect("deleted");
        assert_eq!(deleted.len(), 2);
        fs::remove_dir_all(root).expect("cleanup");
    }

    #[test]
    fn cache_retention_blocks_fresh_targets() {
        let root = cache_fixture("retention");
        // 把 pycache 改回“新鲜”：age < 7 天 → 不得 eligible，--go 也不删。
        backdate(&root.join("tools/__pycache__/a.pyc"), 0);
        let env = run_cache(&root, false, false, false, false, false, false);
        let targets = env.data["targets"].as_array().expect("targets");
        let pyc = targets
            .iter()
            .find(|t| t["path"] == "tools/__pycache__")
            .expect("pycache target");
        assert_eq!(pyc["reason"], "retention");
        assert_eq!(pyc["eligible"], false);
        assert!(pyc["age_days"].as_u64().expect("age") < 7);
        assert_eq!(pyc["retention_days"], 7);
        let gone = run_cache(&root, true, false, false, false, false, false);
        assert!(root.join("tools/__pycache__").exists());
        assert!(gone.data["deleted"].as_array().expect("deleted").is_empty());
        fs::remove_dir_all(root).expect("cleanup");
    }

    #[test]
    fn cache_go_is_idempotent() {
        let root = cache_fixture("idem");
        run_cache(&root, true, false, false, false, false, false);
        let again = run_cache(&root, true, false, false, false, false, false);
        assert_eq!(again.exit_code, EXIT_OK);
        assert!(again.data["deleted"].as_array().expect("deleted").is_empty());
        fs::remove_dir_all(root).expect("cleanup");
    }

    #[test]
    fn cache_state_script_prune_expired_files_only() {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .expect("clock")
            .as_nanos();
        let root = std::env::temp_dir().join(format!("sep-cache-perfile-{}-{nanos}", std::process::id()));
        fs::create_dir_all(root.join("state/sub")).expect("state");
        fs::create_dir_all(root.join("script/old")).expect("script old");
        fs::create_dir_all(root.join("script/new")).expect("script new");
        // state：旧文件 40 天（>30 应删）＋新文件（应留）
        fs::write(root.join("state/old.log"), b"old").expect("old log");
        fs::write(root.join("state/sub/old2.json"), b"old2").expect("old json");
        fs::write(root.join("state/fresh.json"), b"fresh").expect("fresh");
        backdate(&root.join("state/old.log"), 40);
        backdate(&root.join("state/sub/old2.json"), 40);
        // script：旧文件 10 天（>7 应删）＋新文件（应留）
        fs::write(root.join("script/old/draft.md"), b"draft").expect("draft");
        fs::write(root.join("script/new/keep.md"), b"keep").expect("keep");
        backdate(&root.join("script/old/draft.md"), 10);

        let dry = run_cache(&root, false, false, false, true, true, false);
        let targets = dry.data["targets"].as_array().expect("targets");
        let state = targets.iter().find(|t| t["path"] == "state").expect("state target");
        assert_eq!(state["eligible"], true);
        assert_eq!(state["eligible_files"], 2);
        assert_eq!(state["eligible_bytes"], 7); // "old" 3 + "old2" 4
        let script = targets.iter().find(|t| t["path"] == "script").expect("script target");
        assert_eq!(script["eligible"], true);
        assert_eq!(script["eligible_files"], 1);

        let go = run_cache(&root, true, false, false, true, true, false);
        assert_eq!(go.exit_code, EXIT_OK);
        assert!(!root.join("state/old.log").exists());
        assert!(!root.join("state/sub/old2.json").exists());
        assert!(root.join("state/fresh.json").exists(), "新文件不得删除");
        assert!(!root.join("script/old/draft.md").exists());
        assert!(root.join("script/new/keep.md").exists(), "新文件不得删除");
        // 空目录被回收，但根目录保留
        assert!(!root.join("state/sub").exists());
        assert!(!root.join("script/old").exists());
        assert!(root.join("state").exists());
        assert!(root.join("script").exists());
        let gone = go.data["deleted"].as_array().expect("deleted");
        assert!(
            gone.iter()
                .any(|v| v.as_str().is_some_and(|s| s.starts_with("state（2 个过期文件）")))
        );
        fs::remove_dir_all(root).expect("cleanup");
    }

    #[test]
    fn book_adapted_protected_issues_do_not_require_html() {
        let root = clean_fixture("book-protected");
        assert!(
            protected_issues(&root, &[]).is_empty(),
            "本书无 html/，不得要求该保护件"
        );
        assert!(under("_sources/1.fb2", &PROTECTED_PATHS));
        assert!(under(".specify/memory/constitution.md", &PROTECTED_PATHS));
        // `_sources` 中的垃圾文件也不得被 collect 检出
        fs::write(root.join("_sources/stray.log"), b"x").expect("stray log");
        let targets = collect(&root, &fixture_tracked());
        assert!(!targets.iter().any(|t| t.path.starts_with("_sources/")));
        fs::remove_dir_all(root).expect("cleanup");
    }

    #[test]
    fn cache_reports_target_subdir_classes() {
        let root = cache_fixture("target-class");
        fs::create_dir_all(root.join("target/debug")).expect("target/debug");
        fs::write(root.join("target/debug/big.o"), b"1234567890").expect("big.o");
        backdate(&root.join("target/debug/big.o"), 40);
        let dry = run_cache(&root, false, false, false, false, false, false);
        let targets = dry.data["targets"].as_array().expect("targets");
        let dbg = targets
            .iter()
            .find(|t| t["path"] == "target/debug")
            .expect("target/debug");
        assert_eq!(dbg["kind"], "rust-build");
        assert_eq!(dbg["files"], 1);
        assert_eq!(dbg["bytes"], 10);
        // 未给 --include-target 时不得 eligible
        assert_eq!(dbg["eligible"], false);
        let classes = dry.data["class_budgets"].as_array().expect("class_budgets");
        assert!(classes.iter().any(|c| c["kind"] == "rust-build"));
        let go = run_cache(&root, true, true, false, false, false, false);
        assert!(
            go.data["deleted"]
                .as_array()
                .expect("deleted")
                .iter()
                .any(|v| v.as_str() == Some("target/debug"))
        );
        assert!(!root.join("target/debug").exists());
        fs::remove_dir_all(root).expect("cleanup");
    }

    #[test]
    fn cache_include_site_enables_site_candidates_and_over_budget_warns() {
        let root = cache_fixture("site-flag");
        fs::create_dir_all(root.join(".vitepress/cache")).expect("site cache");
        fs::write(root.join(".vitepress/cache/a.bin"), b"12345").expect("site file");
        backdate(&root.join(".vitepress/cache/a.bin"), 40);
        let without = run_cache(&root, false, false, false, false, false, false);
        let cache = without.data["targets"]
            .as_array()
            .expect("targets")
            .iter()
            .find(|t| t["path"] == ".vitepress/cache")
            .expect("site target");
        assert_eq!(cache["eligible"], false);
        assert_eq!(cache["reason"], "flag-required");
        let with = run_cache(&root, false, false, false, false, false, true);
        let cache = with.data["targets"]
            .as_array()
            .expect("targets")
            .iter()
            .find(|t| t["path"] == ".vitepress/cache")
            .expect("site target");
        assert_eq!(cache["eligible"], true);
        // 构造超预算：python-cache 预算 100 MiB，写入 101 MiB 仅用稀疏文件风格的重复写会慢，
        // 改为验证警告机检谓词：budget_for 与 over_budget 判定一致。
        assert_eq!(budget_for("python-cache"), 100 * 1024 * 1024);
        fs::remove_dir_all(root).expect("cleanup");
    }

    #[test]
    fn cache_over_budget_emits_warning() {
        assert!(over_budget_warning(&[]).is_none());
        let w = over_budget_warning(&["class:rust-build".to_string(), "state".to_string()]).expect("超预算须产生警告");
        assert_eq!(w.code, "W_CACHE_OVER_BUDGET");
        assert!(w.message.contains("class:rust-build"));
        assert!(w.message.contains("state"));
        // 真实运行且未超预算时不得误报
        let root = cache_fixture("over-budget");
        let env = run_cache(&root, false, false, false, false, false, false);
        assert_eq!(
            env.warnings.len(),
            usize::from(env.data["over_budget"].as_bool().unwrap_or(false))
        );
        assert!(env.warnings.iter().all(|w| w.code == "W_CACHE_OVER_BUDGET"));
        fs::remove_dir_all(root).expect("cleanup");
    }
}
