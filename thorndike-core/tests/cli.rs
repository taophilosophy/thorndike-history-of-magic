//! CLI 集成测试：进程退出码、JSON 信封、文本模式与只读仓库门禁。

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use serde_json::{Value, json};
use thorndike_core::util::sha256_file;

fn bin() -> &'static str {
    env!("CARGO_BIN_EXE_thorndike")
}

fn write_hashed(root: &Path, rel: &str, content: &str) -> (String, u64) {
    let full = root.join(rel);
    if let Some(parent) = full.parent() {
        fs::create_dir_all(parent).unwrap();
    }
    fs::write(&full, content).unwrap();
    sha256_file(&full).unwrap()
}

fn populate_sources(root: &Path) {
    let distribution = [9, 13, 4, 4, 4, 6, 6, 4];
    let mut volumes = Vec::new();
    let mut copies = Vec::new();
    for volume in 1..=8u64 {
        let rel = format!("_sources/vol-{volume}.pdf");
        let (sha256, bytes) = write_hashed(root, &rel, &format!("base-{volume}"));
        volumes.push(json!({
            "volume": volume,
            "witness": {"file": rel, "sha256": sha256, "bytes": bytes, "pdf_pages": 1}
        }));
        for index in 0..distribution[(volume - 1) as usize] {
            let alt_rel = format!("alt/vol-{volume}/copy-{index}.pdf");
            let (sha256, bytes) = write_hashed(root, &format!("_sources/{alt_rel}"), &format!("alt-{volume}-{index}"));
            copies.push(json!({
                "volume": volume,
                "file": alt_rel,
                "pages": 1,
                "bytes": bytes,
                "sha256": sha256,
                "printing_year": "1923",
                "image_px_width": 100,
                "text_layer": "yes"
            }));
        }
    }
    fs::write(
        root.join("baseline/sources.json"),
        json!({"book": {"volumes": 8}, "volumes": volumes}).to_string(),
    )
    .unwrap();
    fs::write(
        root.join("baseline/alt-sources.json"),
        json!({"copies_expected": 50, "copies": copies}).to_string(),
    )
    .unwrap();
}

fn temp_root(tag: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("thorndike-cli-{tag}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(dir.join("zh/vol")).unwrap();
    fs::create_dir_all(dir.join("en/vol")).unwrap();
    fs::create_dir_all(dir.join("baseline")).unwrap();
    fs::create_dir_all(dir.join("rules")).unwrap();
    fs::create_dir_all(dir.join("_sources")).unwrap();
    fs::create_dir_all(dir.join(".cargo")).unwrap();
    fs::create_dir_all(dir.join(".github/workflows")).unwrap();
    fs::write(
        dir.join("rules/layout.json"),
        r#"{"entries":[
            {"path":"README.md","tracked":true},
            {"path":"zh","tracked":true},
            {"path":"en","tracked":true},
            {"path":"baseline","tracked":true},
            {"path":"specs","tracked":true},
            {"path":"rules","tracked":true},
            {"path":"_sources","tracked":false},
            {"path":".cargo","tracked":true},
            {"path":".github","tracked":true},
            {"path":"rust-toolchain.toml","tracked":true}
        ]}"#,
    )
    .unwrap();
    // 工具链铁律夹具（ADR-0156）：LLVM 原生配置，`check toolchain` 须全绿。
    fs::write(
        dir.join(".cargo/config.toml"),
        r#"[target.x86_64-pc-windows-gnullvm]
linker = "x86_64-w64-mingw32-clang"

[target.x86_64-unknown-linux-gnu]
linker = "clang"

[env]
CC_x86_64_pc_windows_gnullvm = "x86_64-w64-mingw32-clang"
AR_x86_64_unknown_linux_gnu = "llvm-ar"
CMAKE_GENERATOR = "Ninja"
"#,
    )
    .unwrap();
    fs::write(
        dir.join("rust-toolchain.toml"),
        "[toolchain]\nchannel = \"stable\"\ncomponents = [\"rustfmt\", \"clippy\", \"llvm-tools\"]\nprofile = \"minimal\"\n",
    )
    .unwrap();
    fs::write(
        dir.join(".github/workflows/ci.yml"),
        "defaults:\n  run:\n    shell: pwsh\njobs:\n  build:\n    runs-on: ubuntu-latest\n    steps:\n      - uses: actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1\n      - run: cargo test --locked\n",
    )
    .unwrap();
    fs::write(dir.join("README.md"), "# 项目\n").unwrap();
    // 根链接文字按语言写死（zh 为“魔法与实验科学史”），须与 `summary build` 生成一致。
    fs::write(
        dir.join("zh/SUMMARY.md"),
        "# Table of contents\n\n* [魔法与实验科学史](../README.md)\n",
    )
    .unwrap();
    fs::write(dir.join("zh/vol/a.md"), "# 第一章 导论 Introduction\n").unwrap();
    fs::write(dir.join("en/vol/a.md"), "# Introduction\n\n<!-- p.1 -->\n\nText.\n").unwrap();
    // ADR-0167：`check all` 含 `summary-build`，需 baseline/toc.json。夹具无卷结构，
    // 生成结果仅剩根链接行，与上面的 zh/SUMMARY.md 一致。
    // ADR-0168：`summary build --check` 并复算 `structure.paths_count`／`section_files_count`；
    // 夹具 `volumes` 为空，故两计数实测均为 0，声明须同值。
    fs::create_dir_all(dir.join("baseline")).unwrap();
    fs::write(
        dir.join("baseline/toc.json"),
        "{\"structure\":{\"paths_count\":0,\"section_files_count\":0},\"volumes\":[]}",
    )
    .unwrap();
    // ADR-0176：`check all` 含 `subagent-policy`，需并行期状态源；夹具无 lane 日志。
    fs::create_dir_all(dir.join("specs/001-critical-en-base-text/results")).unwrap();
    fs::write(
        dir.join("specs/001-critical-en-base-text/results/lane-phase.json"),
        json!({
            "schema": "thorndike-lane-phase/v1",
            "phase": "active",
            "declared_at": "2026-12-31T00:00:00+08:00",
            "declared_by": "fixture",
            "approval": "fixture",
            "expires_at": "2027-03-31T23:59:59+08:00",
            "lanes": ["V1.1", "V1.2", "V2.1", "V2.2", "V3+4", "V5+8", "V6", "V7"],
            "history": [
                {"phase": "active", "declared_at": "2026-12-31T00:00:00+08:00", "approval": "fixture"}
            ]
        })
        .to_string(),
    )
    .unwrap();
    // ADR-0177：`check all` 含 `termbase-sync`，需同步清单；夹具无上游，清单为空表。
    fs::create_dir_all(dir.join("baseline/termbase")).unwrap();
    fs::write(
        dir.join("baseline/termbase/sync.json"),
        json!({
            "schema": "thorndike-termbase-sync/1",
            "upstream_repo": "",
            "upstream_commit": "",
            "synced_at": "",
            "files": {},
            "entries": {}
        })
        .to_string(),
    )
    .unwrap();
    populate_sources(&dir);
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
    assert_eq!(
        out.status.code(),
        Some(0),
        "check all failed: {}",
        String::from_utf8_lossy(&out.stdout)
    );
    let value = parse_json(&out);
    assert_eq!(value["ok"], true);
    assert_eq!(value["exit_code"], 0);
    assert!(value["failure"].is_null());
    assert_eq!(value["errors"].as_array().unwrap().len(), 0);
    assert!(value["data"]["summary"].is_object());
    assert!(value["data"]["transcription"].is_object());
    assert_eq!(value["data"]["sources"]["checked"], 8);
    assert_eq!(value["data"]["sources"]["verified"], 8);
    assert_eq!(value["data"]["sources"]["alt_files"], 50);
    assert_eq!(value["data"]["sources"]["alt_checked"], 50);
    assert_eq!(value["data"]["sources"]["total"], 58);
    assert_eq!(value["data"]["toolchain"]["workflows"], 1);
    assert_eq!(value["data"]["toolchain"]["violations"], 0);
    assert!(out.stderr.is_empty());
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn toolchain_check_flags_retired_channels_in_config_and_workflow() {
    let root = temp_root("toolchain");
    fs::write(
        root.join(".cargo/config.toml"),
        "[target.x86_64-pc-windows-msvc]\nrustflags = [\"/Brepro\"]\n",
    )
    .unwrap();
    fs::write(
        root.join(".github/workflows/ci.yml"),
        "jobs:\n  build:\n    steps:\n      - uses: actions/checkout@v4\n      - run: |\n          gcc -O2 a.c\n          mkdir -p out\n",
    )
    .unwrap();
    let out = run(&["--json", "--root", root.to_str().unwrap(), "check", "toolchain"]);
    assert_eq!(out.status.code(), Some(1));
    let value = parse_json(&out);
    let codes: Vec<&str> = value["errors"]
        .as_array()
        .unwrap()
        .iter()
        .map(|item| item["code"].as_str().unwrap())
        .collect();
    for expected in [
        "E_TOOLCHAIN_MSVC_TARGET",
        "E_TOOLCHAIN_LINKER",
        "E_TOOLCHAIN_CMAKE",
        "E_ACTION_UNPINNED",
        "E_TOOLCHAIN_TOOL",
        "E_TOOLCHAIN_SHELL",
    ] {
        assert!(codes.contains(&expected), "{expected} 未报出：{codes:?}");
    }
    let messages = String::from_utf8_lossy(&out.stdout);
    assert!(messages.contains(".cargo/config.toml:1"), "{messages}");
    assert!(messages.contains("命令 `gcc`"), "{messages}");
    assert!(messages.contains("命令 `mkdir`"), "{messages}");
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn toolchain_check_on_real_repository_only_reflects_host() {
    // 真实仓库的工具链配置须全绿；唯一允许的差异是运行测试的宿主尚未切到 gnullvm。
    let repo = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    let out = run(&["--json", "--root", repo.to_str().unwrap(), "check", "toolchain"]);
    let value = parse_json(&out);
    let codes: Vec<&str> = value["errors"]
        .as_array()
        .unwrap()
        .iter()
        .map(|item| item["code"].as_str().unwrap())
        .collect();
    let non_host: Vec<&&str> = codes.iter().filter(|code| **code != "E_TOOLCHAIN_HOST").collect();
    assert!(non_host.is_empty(), "真实仓库的工具链配置须合规：{non_host:?}");
    let host = value["data"]["host"].as_str().unwrap();
    let retired = host.contains("-windows-msvc") || host.ends_with("-windows-gnu");
    assert_eq!(value["exit_code"], if retired { 1 } else { 0 }, "{value}");
    assert_eq!(codes.contains(&"E_TOOLCHAIN_HOST"), retired);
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
    assert_eq!(value["errors"][0]["code"], "E_DATA");
    assert_eq!(value["failure"]["code"], "E_DATA");
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn aggregate_preserves_missing_input_and_data_exit_codes() {
    let root = temp_root("aggregate");
    fs::remove_file(root.join("baseline/sources.json")).unwrap();
    let missing = run(&["--json", "--root", root.to_str().unwrap(), "check", "all"]);
    assert_eq!(missing.status.code(), Some(2));
    let value = parse_json(&missing);
    assert_eq!(value["ok"], false);
    assert_eq!(value["exit_code"], 2);
    assert_eq!(value["failure"]["code"], "E_INPUT");
    assert!(
        value["errors"]
            .as_array()
            .unwrap()
            .iter()
            .any(|item| item["code"] == "E_INPUT")
    );

    fs::write(root.join("baseline/sources.json"), "{not-json").unwrap();
    let data = run(&["--json", "--root", root.to_str().unwrap(), "check", "all"]);
    assert_eq!(data.status.code(), Some(3));
    let value = parse_json(&data);
    assert_eq!(value["ok"], false);
    assert_eq!(value["exit_code"], 3);
    assert_eq!(value["failure"]["code"], "E_DATA");
    assert!(
        value["errors"]
            .as_array()
            .unwrap()
            .iter()
            .any(|item| item["code"] == "E_DATA")
    );
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn invalid_cli_arguments_yield_json_error_and_exit_three() {
    let json = run(&["--json", "not-a-command"]);
    assert_eq!(json.status.code(), Some(3));
    let value = parse_json(&json);
    assert_eq!(value["exit_code"], 3);
    assert_eq!(value["failure"]["code"], "E_DATA");
    assert_eq!(value["data"], json!({}));

    let text = run(&["not-a-command"]);
    assert_eq!(text.status.code(), Some(3));
    assert!(!text.stderr.is_empty());
    assert!(text.stdout.is_empty());

    let help = run(&["--help"]);
    assert_eq!(help.status.code(), Some(0));
    let version = run(&["--version"]);
    assert_eq!(version.status.code(), Some(0));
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
    // 2026-12-31：卷四 p.261 预转写内容形态台账落地（D-24），23 → 24。
    assert_eq!(value["data"]["transcription"]["ledger_entries"], 24);
    assert_eq!(value["data"]["transcription"]["layout_entries"], 24);
    assert_eq!(value["data"]["pages"]["translated_markers"], 0);
}
