//! C-14 分区治理 Tier B 棘轮（ADR-0174）：`sep-core` 为上游冻结副本，
//! 非测试区 `unwrap`／`expect`／`panic!` 存量冻结，只许下降、不许上升。
//!
//! 口径：逐文件统计首个 `#[cfg(test)]` 之前的行（与 2026-12-31 基线同法）。
//! 基线（再基线至 SEP-CN 当前 HEAD 后重定）：unwrap 951、expect 55、panic! 1
//! （panic! 1 为上游 `clean_policy.rs::require_class` 的配置不变量，其余不得新增）。

use std::fs;
use std::path::{Path, PathBuf};

fn collect_rs(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = fs::read_dir(dir) else { return };
    for entry in entries.flatten() {
        let p = entry.path();
        if p.is_dir() {
            collect_rs(&p, out);
        } else if p.extension().and_then(|e| e.to_str()) == Some("rs") {
            out.push(p);
        }
    }
}

fn count_non_test(source: &str, needle: &str) -> usize {
    let mut count = 0;
    for (i, line) in source.lines().enumerate() {
        if i > 0 && line.trim_start().starts_with("#[cfg(test)]") {
            break;
        }
        if needle == "panic!" {
            if line.contains("panic!(") {
                count += 1;
            }
        } else if line.contains(needle) {
            count += 1;
        }
    }
    count
}

#[test]
fn sep_core_non_test_panics_do_not_grow() {
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut files = Vec::new();
    collect_rs(&src, &mut files);
    assert!(!files.is_empty(), "sep-core/src 下应有 .rs 文件");

    let mut unwrap = 0usize;
    let mut expect = 0usize;
    let mut panic = 0usize;
    for file in &files {
        let text = fs::read_to_string(file).expect("读取源文件");
        unwrap += count_non_test(&text, ".unwrap(");
        expect += count_non_test(&text, ".expect(");
        panic += count_non_test(&text, "panic!");
    }
    assert!(
        unwrap <= 951,
        "非测试区 .unwrap( 由基线 951 增至 {unwrap}（C-14 棘轮：只许下降）"
    );
    assert!(
        expect <= 55,
        "非测试区 .expect( 由基线 55 增至 {expect}（C-14 棘轮：只许下降）"
    );
    // 再基线到 SEP-CN 当前 HEAD 后计入上游 `clean_policy.rs::require_class` 的配置不变量
    // `panic!`（1 处，缺 class 即 fail-fast）；除此之外不得新增。
    assert_eq!(panic, 1, "非测试区 panic! 由基线 1 变为 {panic}（C-14 棘轮：只许下降）");
}
