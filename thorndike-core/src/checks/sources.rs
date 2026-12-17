//! `check sources`：核对底本 PDF 的 SHA-256、字节数与登记完整性。

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use serde_json::{Value, json};

use crate::outcome::{AppError, Outcome};
use crate::util::{json_str, json_u64, rel, sha256_file};

/// 执行底本检查。
pub fn check(root: &Path) -> Result<Outcome, AppError> {
    let path = root.join("baseline/sources.json");
    let text =
        std::fs::read_to_string(&path).map_err(|e| AppError::Missing(format!("无法读取 {}: {e}", rel(root, &path))))?;
    let doc: Value =
        serde_json::from_str(&text).map_err(|e| AppError::Data(format!("{} 不是有效 JSON: {e}", rel(root, &path))))?;
    let volumes = doc
        .get("volumes")
        .and_then(Value::as_array)
        .ok_or_else(|| AppError::Data("sources.json 缺少 volumes 数组".to_string()))?;

    let mut outcome = Outcome::new(json!({"checked": 0, "volumes": []}));
    let mut details = Vec::new();
    let mut seen_volumes = std::collections::BTreeSet::new();
    for vol in volumes {
        let volume = json_u64(vol, "volume");
        let witness = vol.get("witness").cloned().unwrap_or(Value::Null);
        let file = json_str(&witness, "file");
        let expected = json_str(&witness, "sha256");
        let expected_bytes = json_u64(&witness, "bytes");
        let pdf_pages = json_u64(&witness, "pdf_pages");
        let mut detail = json!({
            "volume": volume,
            "file": file,
            "expected_sha256": expected,
            "expected_bytes": expected_bytes,
            "pdf_pages": pdf_pages,
        });
        if volume == 0 || file.is_empty() || expected.is_empty() || expected_bytes == 0 || pdf_pages == 0 {
            outcome.err(
                "E_SOURCE_FIELD",
                format!("卷条目缺少 volume/file/sha256/bytes/pdf_pages 必填字段（volume={volume}）"),
            );
            detail["ok"] = json!(false);
            details.push(detail);
            continue;
        }
        if !seen_volumes.insert(volume) {
            outcome.err("E_SOURCE_DUP", format!("卷号重复: {volume}"));
        }
        let full = if Path::new(&file).is_absolute() {
            PathBuf::from(&file)
        } else {
            root.join(&file)
        };
        if !full.exists() {
            outcome.err("E_SOURCE_MISSING", format!("第 {volume} 卷底本缺失: {file}"));
            detail["ok"] = json!(false);
            details.push(detail);
            continue;
        }
        match sha256_file(&full) {
            Ok((actual, bytes)) => {
                let mut ok = true;
                if actual != expected {
                    outcome.err(
                        "E_SOURCE_SHA256",
                        format!("第 {volume} 卷 SHA-256 不符: 期望 {expected}，实际 {actual}"),
                    );
                    ok = false;
                }
                if bytes != expected_bytes {
                    outcome.err(
                        "E_SOURCE_BYTES",
                        format!("第 {volume} 卷字节数不符: 期望 {expected_bytes}，实际 {bytes}"),
                    );
                    ok = false;
                }
                detail["actual_sha256"] = json!(actual);
                detail["actual_bytes"] = json!(bytes);
                detail["ok"] = json!(ok);
                details.push(detail);
            }
            Err(e) => {
                outcome.err("E_SOURCE_READ", format!("第 {volume} 卷读取失败: {e}"));
                detail["ok"] = json!(false);
                details.push(detail);
            }
        }
    }
    outcome.data["checked"] = json!(volumes.len());
    outcome.data["volumes"] = json!(details);

    // 对校本（alt）登记：baseline/alt-sources.json 存在时一并核对（43 本口径）。
    let alt_path = root.join("baseline/alt-sources.json");
    if alt_path.exists() {
        let alt_text = std::fs::read_to_string(&alt_path)
            .map_err(|e| AppError::Missing(format!("无法读取 {}: {e}", rel(root, &alt_path))))?;
        let alt_doc: Value = serde_json::from_str(&alt_text)
            .map_err(|e| AppError::Data(format!("{} 不是有效 JSON: {e}", rel(root, &alt_path))))?;
        let mut alt_checked = 0usize;
        let mut alt_total = 0usize;
        if let Some(copies) = alt_doc.get("copies").and_then(Value::as_array) {
            let mut seen_alt: BTreeSet<String> = BTreeSet::new();
            for copy in copies {
                alt_total += 1;
                let volume = json_u64(copy, "volume");
                let file = json_str(copy, "file");
                let expected = json_str(copy, "sha256");
                let expected_bytes = json_u64(copy, "bytes");
                if volume == 0 || file.is_empty() || expected.is_empty() || expected_bytes == 0 {
                    outcome.err(
                        "E_ALT_FIELD",
                        format!("对校本条目缺少 volume/file/sha256/bytes 必填字段（volume={volume}）"),
                    );
                    continue;
                }
                if !seen_alt.insert(file.clone()) {
                    outcome.err("E_ALT_DUP", format!("对校本文件重复登记: {file}"));
                }
                let full = root.join("_sources").join(&file);
                if !full.exists() {
                    outcome.err("E_ALT_MISSING", format!("对校本缺失: _sources/{file}"));
                    continue;
                }
                match sha256_file(&full) {
                    Ok((actual, bytes)) => {
                        let mut ok = true;
                        if actual != expected {
                            outcome.err(
                                "E_ALT_SHA256",
                                format!("对校本 SHA-256 不符（{file}）: 期望 {expected}，实际 {actual}"),
                            );
                            ok = false;
                        }
                        if bytes != expected_bytes {
                            outcome.err(
                                "E_ALT_BYTES",
                                format!("对校本字节数不符（{file}）: 期望 {expected_bytes}，实际 {bytes}"),
                            );
                            ok = false;
                        }
                        if ok {
                            alt_checked += 1;
                        }
                    }
                    Err(e) => outcome.err("E_ALT_READ", format!("对校本读取失败（{file}）: {e}")),
                }
            }
        } else {
            outcome.err("E_ALT_FIELD", "alt-sources.json 缺少 copies 数组".to_string());
        }
        outcome.data["alt_files"] = json!(alt_total);
        outcome.data["alt_checked"] = json!(alt_checked);
    }
    Ok(outcome)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    fn temp_root(tag: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("thorndike-src-{tag}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(dir.join("baseline")).unwrap();
        dir
    }

    #[test]
    fn missing_manifest_is_missing_input() {
        let root = temp_root("missing");
        let err = check(&root).unwrap_err();
        assert_eq!(err.exit_code(), 2);
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn invalid_manifest_is_data_error() {
        let root = temp_root("invalid");
        fs::write(root.join("baseline/sources.json"), "{not json").unwrap();
        let err = check(&root).unwrap_err();
        assert_eq!(err.exit_code(), 3);
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn verifies_file_hash_and_flags_mismatch() {
        let root = temp_root("hash");
        fs::write(root.join("sample.pdf"), b"abc").unwrap();
        let (hash, bytes) = sha256_file(&root.join("sample.pdf")).unwrap();
        let manifest = json!({
            "volumes": [{
                "volume": 1,
                "witness": {"file": "sample.pdf", "sha256": hash, "bytes": bytes, "pdf_pages": 1}
            }]
        });
        fs::write(root.join("baseline/sources.json"), manifest.to_string()).unwrap();
        let ok = check(&root).unwrap();
        assert!(ok.is_ok());

        let bad = json!({
            "volumes": [{
                "volume": 1,
                "witness": {"file": "sample.pdf", "sha256": "00", "bytes": 999, "pdf_pages": 1}
            }]
        });
        fs::write(root.join("baseline/sources.json"), bad.to_string()).unwrap();
        let outcome = check(&root).unwrap();
        let codes: Vec<_> = outcome.errors.iter().map(|f| f.code.as_str()).collect();
        assert!(codes.contains(&"E_SOURCE_SHA256"));
        assert!(codes.contains(&"E_SOURCE_BYTES"));
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn rejects_missing_fields_and_missing_file_and_duplicates() {
        let root = temp_root("fields");
        let manifest = json!({
            "volumes": [
                {"volume": 0, "witness": {}},
                {"volume": 1, "witness": {"file": "absent.pdf", "sha256": "aa", "bytes": 1, "pdf_pages": 1}},
                {"volume": 1, "witness": {"file": "absent2.pdf", "sha256": "bb", "bytes": 1, "pdf_pages": 1}}
            ]
        });
        fs::write(root.join("baseline/sources.json"), manifest.to_string()).unwrap();
        let outcome = check(&root).unwrap();
        let codes: Vec<_> = outcome.errors.iter().map(|f| f.code.as_str()).collect();
        assert!(codes.contains(&"E_SOURCE_FIELD"));
        assert!(codes.contains(&"E_SOURCE_MISSING"));
        assert!(codes.contains(&"E_SOURCE_DUP"));
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn verifies_alt_ledger_and_flags_mismatch() {
        let root = temp_root("alt");
        fs::write(root.join("baseline/sources.json"), r#"{"volumes":[]}"#).unwrap();
        fs::create_dir_all(root.join("_sources/alt")).unwrap();
        fs::write(root.join("_sources/alt/x.pdf"), b"abc").unwrap();
        let (hash, bytes) = sha256_file(&root.join("_sources/alt/x.pdf")).unwrap();
        let ok_alt = json!({
            "copies": [{
                "volume": 1,
                "file": "alt/x.pdf",
                "pages": 1,
                "bytes": bytes,
                "sha256": hash
            }]
        });
        fs::write(root.join("baseline/alt-sources.json"), ok_alt.to_string()).unwrap();
        let outcome = check(&root).unwrap();
        assert!(outcome.is_ok(), "{:?}", outcome.errors);
        assert_eq!(outcome.data["alt_checked"], 1);

        let bad_alt = json!({
            "copies": [{
                "volume": 1,
                "file": "alt/x.pdf",
                "pages": 1,
                "bytes": 999,
                "sha256": "00"
            }]
        });
        fs::write(root.join("baseline/alt-sources.json"), bad_alt.to_string()).unwrap();
        let bad = check(&root).unwrap();
        let codes: Vec<_> = bad.errors.iter().map(|f| f.code.as_str()).collect();
        assert!(codes.contains(&"E_ALT_SHA256"));
        assert!(codes.contains(&"E_ALT_BYTES"));
        let _ = fs::remove_dir_all(&root);
    }
}
