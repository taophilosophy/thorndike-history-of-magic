//! 全仓 `.json` 合法性机检（全仓审计 D-08，2026-12-30）。
//!
//! 由来：`specs/001-critical-en-base-text/results/001-k3/textfree-check-vol1.json` 曾被
//! 落盘截断到恰好 1,024 字节（末行缺闭合括号），而 `thorndike check repo` 不遍历 JSON，
//! 该文件长期未被发现——任何按目录遍历 `.json` 的审计脚本都会在此中断。
//!
//! 判据：`git ls-files '*.json'` 的每个受跟踪文件都须被 `serde_json` 严格解析通过。
//! 用 `git ls-files` 而非目录遍历：只覆盖入库文件，不受本地 `target/`、`_sources/`、
//! `.workbuddy/` 等未跟踪物影响（与 `check junk` 的“入库面”口径一致）。
//! `.jsonc` 不在覆盖范围（允许注释，非严格 JSON）。

use std::path::{Path, PathBuf};
use std::process::Command;

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("crate 位于仓库根下")
        .to_path_buf()
}

#[test]
fn every_tracked_json_file_parses() {
    let root = repo_root();
    let out = Command::new("git")
        .arg("-C")
        .arg(&root)
        .args(["ls-files", "-z", "--", "*.json"])
        .output()
        .expect("执行 git ls-files（本测试须在 Git 工作树内运行）");
    assert!(out.status.success(), "git ls-files 失败：{:?}", out.status);
    let listing = String::from_utf8_lossy(&out.stdout);
    let files: Vec<&str> = listing.split('\0').filter(|s| !s.is_empty()).collect();
    assert!(
        files.len() > 300,
        "受跟踪 .json 数量异常：{}（仓库结构可能变动）",
        files.len()
    );

    let mut problems = Vec::new();
    for rel in &files {
        let path = root.join(rel.replace('/', std::path::MAIN_SEPARATOR_STR));
        let text = match std::fs::read_to_string(&path) {
            Ok(t) => t,
            Err(e) => {
                problems.push(format!("{rel}: 读取失败 {e}"));
                continue;
            }
        };
        if let Err(e) = serde_json::from_str::<serde_json::Value>(&text) {
            problems.push(format!("{rel}: {e}"));
        }
    }

    assert!(
        problems.is_empty(),
        "受跟踪 .json 解析失败（{} 项）：\n{}",
        problems.len(),
        problems.join("\n")
    );
}
