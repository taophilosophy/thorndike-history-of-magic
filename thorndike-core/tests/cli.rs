//! CLI 集成测试：进程退出码、JSON 信封、文本模式与只读仓库门禁。

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use serde_json::Value;

fn bin() -> &'static str {
    env!("CARGO_BIN_EXE_thorndike")
}

fn temp_root(tag: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("thorndike-cli-{tag}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(dir.join("zh/vol")).unwrap();
    fs::create_dir_all(dir.join("en/vol")).unwrap();
    fs::create_dir_all(dir.join("baseline")).unwrap();
    fs::create_dir_all(dir.join("rules")).unwrap();
    fs::write(
        dir.join("rules/layout.json"),
        r#"{"entries":[{"path":"README.md"},{"path":"zh"},{"path":"en"},{"path":"baseline"},{"path":"rules"}]}"#,
    )
    .unwrap();
    fs::write(dir.join("README.md"), "# 项目\n").unwrap();
    fs::write(
        dir.join("zh/SUMMARY.md"),
        "# Table of contents\n\n* [项目](../README.md)\n",
    )
    .unwrap();
    fs::write(dir.join("zh/vol/a.md"), "# 第一章 导论 Introduction\n").unwrap();
    fs::write(dir.join("en/vol/a.md"), "# Introduction\n\n<!-- p.1 -->\n\nText.\n").unwrap();
    fs::write(dir.join("baseline/sources.json"), r#"{"volumes":[]}"#).unwrap();
    dir
}

fn run(args: &[&str]) -> Output {
    Command::new(bin()).args(args).output().expect("run thorndike")
}

fn parse_json(output: &Output) -> Value {
    serde_json::from_slice(&output.stdout).expect("valid JSON envelope")
}

#[test]
fn all_checks_pass_on_minimal_fixture_in_json_mode() {
    let root = temp_root("ok");
    let out = run(&["--json", "--root", root.to_str().unwrap(), "check", "all"]);
    assert_eq!(out.status.code(), Some(0));
    let value = parse_json(&out);
    assert_eq!(value["ok"], true);
    assert_eq!(value["exit_code"], 0);
    assert_eq!(value["errors"].as_array().unwrap().len(), 0);
    assert!(value["data"]["summary"].is_object());
    assert!(value["data"]["transcription"].is_object());
    assert!(out.stderr.is_empty());
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn text_mode_reports_ok_and_fail() {
    let root = temp_root("text");
    let ok = run(&["--root", root.to_str().unwrap(), "check", "summary"]);
    assert_eq!(ok.status.code(), Some(0));
    assert_eq!(String::from_utf8_lossy(&ok.stdout).trim(), "ok");

    fs::write(
        root.join("zh/SUMMARY.md"),
        "# Table of contents\n\n* [缺失](vol/none.md)\n",
    )
    .unwrap();
    let fail = run(&["--root", root.to_str().unwrap(), "check", "summary"]);
    assert_eq!(fail.status.code(), Some(1));
    let text = String::from_utf8_lossy(&fail.stdout);
    assert!(text.starts_with("fail"));
    assert!(text.contains("error [E_SUMMARY_MISSING]"));
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn missing_input_returns_exit_code_2_with_error_envelope() {
    let root = temp_root("missing");
    fs::remove_file(root.join("zh/SUMMARY.md")).unwrap();
    let out = run(&["--json", "--root", root.to_str().unwrap(), "check", "summary"]);
    assert_eq!(out.status.code(), Some(2));
    let value = parse_json(&out);
    assert_eq!(value["ok"], false);
    assert_eq!(value["exit_code"], 2);
    assert_eq!(value["errors"][0]["code"], "E_INPUT");

    let text = run(&["--root", root.to_str().unwrap(), "check", "summary"]);
    assert_eq!(text.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&text.stderr).starts_with("error: "));
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn invalid_data_returns_exit_code_3() {
    let root = temp_root("data");
    fs::write(root.join("baseline/sources.json"), "{not-json").unwrap();
    let out = run(&["--json", "--root", root.to_str().unwrap(), "check", "sources"]);
    assert_eq!(out.status.code(), Some(3));
    let value = parse_json(&out);
    assert_eq!(value["exit_code"], 3);
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn real_repository_governance_checks_pass() {
    let repo = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    let out = run(&["--json", "--root", repo.to_str().unwrap(), "check", "repo"]);
    assert_eq!(
        out.status.code(),
        Some(0),
        "check repo failed: {}",
        String::from_utf8_lossy(&out.stdout)
    );
    let value = parse_json(&out);
    assert_eq!(value["ok"], true);
    assert_eq!(value["data"]["transcription"]["ledger_entries"], 11);
    assert_eq!(value["data"]["transcription"]["layout_entries"], 11);
    assert_eq!(value["data"]["pages"]["translated_markers"], 0);
}
