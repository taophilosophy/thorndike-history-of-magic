//! `thorndike tei` 二进制级集成测试（001-C0）。

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use serde_json::Value;

fn bin() -> &'static str {
    env!("CARGO_BIN_EXE_thorndike")
}

const SAMPLE: &str = r##"<?xml version="1.0" encoding="UTF-8"?>
<TEI xmlns="http://www.tei-c.org/ns/1.0">
  <teiHeader>
    <encodingDesc><variantEncoding method="parallel-segmentation" location="internal"/></encodingDesc>
  </teiHeader>
  <text><body>
    <listWit>
      <witness xml:id="vol1_1923_a"/>
      <witness xml:id="vol1_1923_b"/>
    </listWit>
    <p>
      <app xml:id="v1-p12-01" loc="v1-12-01" type="wording" verdict="printing_correction" status="decided">
        <lem wit="#vol1_1923_a">magic</lem>
        <rdg wit="#vol1_1923_b">magicke</rdg>
      </app>
    </p>
  </body></text>
</TEI>
"##;

const INVALID: &str = r#"<TEI xmlns="http://www.tei-c.org/ns/1.0"><teiHeader/><text/></TEI>"#;

fn temp_dir(tag: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("thorndike-tei-cli-{tag}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

fn run(args: &[&str]) -> Output {
    Command::new(bin()).args(args).output().expect("run thorndike")
}

fn json_of(out: &Output) -> Value {
    serde_json::from_slice(&out.stdout).expect("valid JSON envelope")
}

fn root(dir: &Path) -> &str {
    dir.to_str().expect("utf8 temp path")
}

#[test]
fn tei_check_json_text_and_error_exit_codes() {
    let dir = temp_dir("check");
    fs::write(dir.join("variants.tei.xml"), SAMPLE).unwrap();

    let ok = run(&["--json", "--root", root(&dir), "tei", "check", "variants.tei.xml"]);
    assert_eq!(ok.status.code(), Some(0), "{}", String::from_utf8_lossy(&ok.stdout));
    let value = json_of(&ok);
    assert_eq!(value["ok"], true);
    assert_eq!(value["exit_code"], 0);
    assert_eq!(value["data"]["apps"], 1);
    assert_eq!(value["data"]["paragraphs"], 1);
    assert_eq!(value["data"]["jsonl_records"], 1);
    assert_eq!(value["data"]["witnesses"].as_array().unwrap().len(), 2);
    assert!(ok.stderr.is_empty());

    let text = run(&["--root", root(&dir), "tei", "check", "variants.tei.xml"]);
    assert_eq!(text.status.code(), Some(0));
    assert_eq!(String::from_utf8_lossy(&text.stdout).trim(), "ok");

    let missing = run(&["--json", "--root", root(&dir), "tei", "check", "nope.xml"]);
    assert_eq!(missing.status.code(), Some(2));
    assert_eq!(json_of(&missing)["errors"][0]["code"], "E_INPUT");

    fs::write(dir.join("bad.xml"), "<TEI>").unwrap();
    let bad = run(&["--json", "--root", root(&dir), "tei", "check", "bad.xml"]);
    assert_eq!(bad.status.code(), Some(3));
    assert_eq!(json_of(&bad)["errors"][0]["code"], "E_DATA");

    fs::write(dir.join("invalid.xml"), INVALID).unwrap();
    let invalid = run(&["--json", "--root", root(&dir), "tei", "check", "invalid.xml"]);
    assert_eq!(invalid.status.code(), Some(1));
    let value = json_of(&invalid);
    assert_eq!(value["ok"], false);
    assert!(!value["errors"].as_array().unwrap().is_empty());

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn tei_project_writes_deterministic_jsonl_and_blocks_invalid() {
    let dir = temp_dir("project");
    fs::write(dir.join("variants.tei.xml"), SAMPLE).unwrap();

    let first = run(&[
        "--json",
        "--root",
        root(&dir),
        "tei",
        "project",
        "variants.tei.xml",
        "--out",
        "out/variants.jsonl",
    ]);
    assert_eq!(
        first.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&first.stdout)
    );
    let value = json_of(&first);
    assert_eq!(value["data"]["written"], true);
    assert_eq!(value["data"]["bytes"], 388);
    let out_path = dir.join("out/variants.jsonl");
    let bytes_first = fs::read(&out_path).unwrap();
    let line = std::str::from_utf8(&bytes_first).unwrap().trim_end();
    assert_eq!(line.lines().count(), 1);
    let record: Value = serde_json::from_str(line).unwrap();
    assert_eq!(record["variant_id"], "v1-p12-01");
    assert_eq!(record["para_id"], "v1-12-01");
    assert_eq!(record["printed_page"], "12");
    assert_eq!(record["kind"], "wording");
    assert_eq!(record["chosen_reading"], "magic");
    assert_eq!(record["verdict"], "printing_correction");
    assert_eq!(record["status"], "decided");
    assert_eq!(record["readings"][0]["witnesses"][0], "vol1_1923_a");

    let second = run(&[
        "--root",
        root(&dir),
        "tei",
        "project",
        "variants.tei.xml",
        "--out",
        "out/variants.jsonl",
    ]);
    assert_eq!(second.status.code(), Some(0));
    assert_eq!(bytes_first, fs::read(&out_path).unwrap());

    fs::write(dir.join("invalid.xml"), INVALID).unwrap();
    let blocked = run(&[
        "--json",
        "--root",
        root(&dir),
        "tei",
        "project",
        "invalid.xml",
        "--out",
        "out/blocked.jsonl",
    ]);
    assert_eq!(blocked.status.code(), Some(1));
    assert_eq!(json_of(&blocked)["data"]["written"], false);
    assert!(!dir.join("out/blocked.jsonl").exists());

    let _ = fs::remove_dir_all(&dir);
}
