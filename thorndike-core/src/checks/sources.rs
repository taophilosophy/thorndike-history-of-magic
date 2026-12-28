//! `check sources`：核对底本 PDF 的 SHA-256、字节数与登记完整性。
//!
//! 口径为 8 本底本（`baseline/sources.json`）加 50 本对校本（`baseline/alt-sources.json`），
//! 合计 58 本。底本与对校本均须位于 `_sources/` 下；本检查不解析 PDF 页树，
//! 仅校验 `pdf_pages` 字段为正整数，不宣称已核对实际页数。

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::path::Path;

use serde_json::{Value, json};

use crate::outcome::{AppError, Outcome};
use crate::util::{json_str, json_u64, rel, sha256_file};

/// 全书卷数。
const EXPECTED_VOLUMES: usize = 8;
/// 对校本期望册数。
const EXPECTED_COPIES: u64 = 50;
/// 底本加对校本期望总册数。
const EXPECTED_TOTAL: usize = 58;

/// 校验路径为合法 POSIX 相对路径（拒绝绝对路径、反斜杠、空段、`.` 与 `..`）。
fn validate_relative(path: &str) -> Result<(), String> {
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

/// 归档成员名（归档按文件名平铺）。
fn archive_member_name(path: &str) -> String {
    path.rsplit(['/', '\\']).next().unwrap_or(path).to_string()
}

/// 校验底本路径位于 `_sources/` 下。
fn validate_source_path(file: &str) -> Result<(), String> {
    validate_relative(file)?;
    let Some(inner) = file.strip_prefix("_sources/") else {
        return Err("底本路径须以 `_sources/` 开头".to_string());
    };
    if inner.is_empty() {
        return Err("底本路径缺少文件名".to_string());
    }
    Ok(())
}

/// 校验 JSON 数值字段为正整数。
fn positive_integer(value: &Value, key: &str) -> bool {
    value.get(key).and_then(Value::as_u64).is_some_and(|n| n > 0)
}

/// 校验印刷年份为四位数字或已知字符串 `later`。
fn valid_printing_year(value: &Value) -> bool {
    value
        .get("printing_year")
        .and_then(Value::as_str)
        .is_some_and(|year| year == "later" || (year.len() == 4 && year.chars().all(|ch| ch.is_ascii_digit())))
}

/// 校验文本层字段为 `yes`/`no`。
fn valid_text_layer(value: &Value) -> bool {
    value
        .get("text_layer")
        .and_then(Value::as_str)
        .is_some_and(|layer| matches!(layer, "yes" | "no"))
}

/// 校验真实路径未逃逸出 `_sources/`（防符号链接绕过字符串校验；解析失败一律拒绝）。
fn stays_under(base: &Path, full: &Path) -> bool {
    match (base.canonicalize(), full.canonicalize()) {
        (Ok(base), Ok(full)) => full.starts_with(base),
        _ => false,
    }
}

/// 执行底本检查。
pub fn check(root: &Path) -> Result<Outcome, AppError> {
    let path = root.join("baseline/sources.json");
    let text = crate::util::read_text(&path, &rel(root, &path))?;
    let doc: Value =
        serde_json::from_str(&text).map_err(|e| AppError::Data(format!("{} 不是有效 JSON: {e}", rel(root, &path))))?;
    let volumes = doc
        .get("volumes")
        .and_then(Value::as_array)
        .ok_or_else(|| AppError::Data("sources.json 缺少 volumes 数组".to_string()))?;
    // 提前读取 alt-sources 以便一次扫描正本归档包（后续仍按原流程校验其完整性）。
    let alt_early: Option<Value> = {
        let alt_path = root.join("baseline/alt-sources.json");
        if alt_path.exists() {
            let alt_text = crate::util::read_text(&alt_path, &rel(root, &alt_path))?;
            Some(
                serde_json::from_str(&alt_text)
                    .map_err(|e| AppError::Data(format!("{} 不是有效 JSON: {e}", rel(root, &alt_path))))?,
            )
        } else {
            None
        }
    };
    let mut outcome = Outcome::new(json!({
        "checked": 0,
        "verified": 0,
        "volumes": [],
        "pdf_pages_verified": false,
    }));
    let mut archive_verified = 0usize;
    let mut archive_used: Option<String> = None;
    let mut archive_index: Option<HashMap<String, (String, u64)>> = None;
    if let Some(archive_rel) = doc.get("originals_archive").and_then(Value::as_str) {
        if let Err(reason) = validate_source_path(archive_rel) {
            outcome.err(
                "E_SOURCE_ARCHIVE",
                format!("正本归档路径非法（{reason}）: {archive_rel}"),
            );
        } else {
            let full_archive = root.join(archive_rel);
            if !full_archive.is_file() {
                outcome.err("E_SOURCE_ARCHIVE", format!("正本归档包不存在: {archive_rel}"));
            } else {
                let mut wanted = HashSet::new();
                for vol in volumes {
                    if let Some(file) = vol
                        .get("witness")
                        .and_then(|witness| witness.get("file"))
                        .and_then(Value::as_str)
                        && file.starts_with("_sources/")
                        && !root.join(file).exists()
                    {
                        wanted.insert(archive_member_name(file));
                    }
                }
                if let Some(alt_doc) = &alt_early
                    && let Some(copies) = alt_doc.get("copies").and_then(Value::as_array)
                {
                    for copy in copies {
                        if let Some(file) = copy.get("file").and_then(Value::as_str)
                            && !root.join("_sources").join(file).exists()
                        {
                            wanted.insert(archive_member_name(file));
                        }
                    }
                }
                match crate::witness::tar_member_sha256(&full_archive, &wanted) {
                    Ok(index) => {
                        archive_used = Some(archive_rel.to_string());
                        archive_index = Some(index);
                    }
                    Err(err) => outcome.err(
                        "E_SOURCE_ARCHIVE",
                        format!("正本归档包读取失败（{archive_rel}）：{err}"),
                    ),
                }
            }
        }
    }

    let book_volumes = doc
        .get("book")
        .and_then(|book| book.get("volumes"))
        .and_then(Value::as_u64);
    if book_volumes != Some(EXPECTED_VOLUMES as u64) {
        outcome.err(
            "E_SOURCE_COUNT",
            format!(
                "book.volumes 须为 {EXPECTED_VOLUMES}，实际为 {}",
                book_volumes.map_or_else(|| "缺失或非整数".to_string(), |n| n.to_string())
            ),
        );
    }
    if volumes.len() != EXPECTED_VOLUMES {
        outcome.err(
            "E_SOURCE_COUNT",
            format!("volumes 数组须有 {EXPECTED_VOLUMES} 项，实际为 {}", volumes.len()),
        );
    }

    let mut details = Vec::new();
    let mut seen_volumes = BTreeSet::new();
    let mut seen_files: BTreeMap<String, u64> = BTreeMap::new();
    let mut verified = 0usize;
    let sources_base = root.join("_sources");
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
            "pdf_pages_verified": false,
        });
        if volume == 0 {
            outcome.err(
                "E_SOURCE_FIELD",
                format!("卷条目缺少 volume/file/sha256/bytes/pdf_pages 必填字段（volume={volume}）"),
            );
            detail["ok"] = json!(false);
            details.push(detail);
            continue;
        }
        if volume > EXPECTED_VOLUMES as u64 {
            outcome.err("E_SOURCE_VOLUME", format!("卷号 {volume} 超出 1..={EXPECTED_VOLUMES}"));
            detail["ok"] = json!(false);
            details.push(detail);
            continue;
        }
        if file.is_empty() || expected.is_empty() || expected_bytes == 0 || pdf_pages == 0 {
            outcome.err(
                "E_SOURCE_FIELD",
                format!("卷条目缺少 file/sha256/bytes/pdf_pages 必填字段（volume={volume}）"),
            );
            detail["ok"] = json!(false);
            details.push(detail);
            continue;
        }
        if !seen_volumes.insert(volume) {
            outcome.err("E_SOURCE_DUP", format!("卷号重复: {volume}"));
        }
        if let Err(reason) = validate_source_path(&file) {
            outcome.err(
                "E_SOURCE_PATH",
                format!("第 {volume} 卷底本路径非法（{reason}）: {file}"),
            );
            detail["ok"] = json!(false);
            details.push(detail);
            continue;
        }
        let logical = file.strip_prefix("_sources/").unwrap_or(&file);
        if let Some(previous) = seen_files.insert(logical.to_string(), volume)
            && previous != volume
        {
            outcome.err(
                "E_SOURCE_FILE_DUP",
                format!("同一底本文件登记于不同卷: 第 {previous} 卷与第 {volume} 卷共用 {file}"),
            );
        }
        let full = root.join(&file);
        if !full.exists() {
            if let Some(index) = &archive_index {
                let member = archive_member_name(&file);
                match index.get(&member) {
                    Some((actual, bytes)) => {
                        let mut ok = true;
                        if actual != &expected {
                            outcome.err(
                                "E_SOURCE_SHA256",
                                format!(
                                    "第 {volume} 卷归档成员 SHA-256 不符（{member}）: 期望 {expected}，实际 {actual}"
                                ),
                            );
                            ok = false;
                        }
                        if *bytes != expected_bytes {
                            outcome.err(
                                "E_SOURCE_BYTES",
                                format!(
                                    "第 {volume} 卷归档成员字节数不符（{member}）: 期望 {expected_bytes}，实际 {bytes}"
                                ),
                            );
                            ok = false;
                        }
                        if ok {
                            verified += 1;
                            archive_verified += 1;
                        }
                        detail["archived"] = json!(true);
                        detail["actual_sha256"] = json!(actual);
                        detail["actual_bytes"] = json!(bytes);
                        detail["ok"] = json!(ok);
                        details.push(detail);
                        continue;
                    }
                    None => outcome.err(
                        "E_SOURCE_MISSING",
                        format!("第 {volume} 卷底本不在磁盘且正本归档缺成员 {member}: {file}"),
                    ),
                }
            } else {
                outcome.err("E_SOURCE_MISSING", format!("第 {volume} 卷底本缺失: {file}"));
            }
            detail["ok"] = json!(false);
            details.push(detail);
            continue;
        }
        if !stays_under(&sources_base, &full) {
            outcome.err(
                "E_SOURCE_PATH",
                format!("第 {volume} 卷底本实际路径逃逸出 _sources/: {file}"),
            );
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
                if ok {
                    verified += 1;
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
    let missing: Vec<String> = (1..=EXPECTED_VOLUMES as u64)
        .filter(|volume| !seen_volumes.contains(volume))
        .map(|volume| volume.to_string())
        .collect();
    if !missing.is_empty() {
        outcome.err(
            "E_SOURCE_VOLUME",
            format!(
                "底本卷号集合须为 1..={EXPECTED_VOLUMES}，缺少卷号: {}",
                missing.join(", ")
            ),
        );
    }
    outcome.data["checked"] = json!(volumes.len());
    outcome.data["verified"] = json!(verified);
    outcome.data["volumes"] = json!(details);

    // 对校本（alt）登记：baseline/alt-sources.json 必须存在，按 58 本口径核对。
    let alt_path = root.join("baseline/alt-sources.json");
    let mut alt_files = 0usize;
    let mut alt_checked = 0usize;
    let mut alt_expected: Option<u64> = None;
    if !alt_path.exists() {
        let message = format!("缺少对校登记 {}", rel(root, &alt_path));
        outcome.err("E_ALT_MANIFEST", message.clone());
        outcome.fail(AppError::Missing(message));
    } else {
        let alt_text = crate::util::read_text(&alt_path, &rel(root, &alt_path))?;
        let alt_doc: Value = serde_json::from_str(&alt_text)
            .map_err(|e| AppError::Data(format!("{} 不是有效 JSON: {e}", rel(root, &alt_path))))?;
        let copies = alt_doc.get("copies").and_then(Value::as_array);
        let copies: &[Value] = match copies {
            Some(copies) => copies.as_slice(),
            None => {
                outcome.err("E_ALT_FIELD", "alt-sources.json 缺少 copies 数组".to_string());
                &[]
            }
        };
        alt_expected = alt_doc.get("copies_expected").and_then(Value::as_u64);
        match alt_expected {
            Some(expected) if expected == EXPECTED_COPIES => {}
            Some(expected) => outcome.err(
                "E_ALT_COUNT",
                format!("copies_expected 须为 {EXPECTED_COPIES}，实际为 {expected}"),
            ),
            None => outcome.err(
                "E_ALT_FIELD",
                format!("alt-sources.json 缺少 copies_expected 或非正整数（期望 {EXPECTED_COPIES}）"),
            ),
        }
        if copies.len() != EXPECTED_COPIES as usize {
            outcome.err(
                "E_ALT_COUNT",
                format!("copies 数组须有 {EXPECTED_COPIES} 项，实际为 {}", copies.len()),
            );
        }
        alt_files = copies.len();
        let mut seen_alt: BTreeSet<String> = BTreeSet::new();
        let alt_base = root.join("_sources");
        for copy in copies {
            let volume = json_u64(copy, "volume");
            let file = json_str(copy, "file");
            let expected = json_str(copy, "sha256");
            let expected_bytes = json_u64(copy, "bytes");
            if volume == 0 || volume > EXPECTED_VOLUMES as u64 || file.is_empty() {
                outcome.err("E_ALT_FIELD", format!("对校本条目缺少 volume/file（volume={volume}）"));
                continue;
            }
            if !positive_integer(copy, "pages") {
                outcome.err("E_ALT_FIELD", format!("对校本 pages 须为正整数（{file}）"));
            }
            if !valid_printing_year(copy) {
                outcome.err(
                    "E_ALT_FIELD",
                    format!("对校本 printing_year 须为四位数字或 `later`（{file}）"),
                );
            }
            if !positive_integer(copy, "image_px_width") {
                outcome.err("E_ALT_FIELD", format!("对校本 image_px_width 须为正整数（{file}）"));
            }
            if !valid_text_layer(copy) {
                outcome.err("E_ALT_FIELD", format!("对校本 text_layer 须为 `yes`/`no`（{file}）"));
            }
            if expected.is_empty() || expected_bytes == 0 {
                outcome.err("E_ALT_FIELD", format!("对校本条目缺少 sha256/bytes 必填字段（{file}）"));
                continue;
            }
            if let Err(reason) = validate_relative(&file) {
                outcome.err("E_ALT_FIELD", format!("对校本路径非法（{reason}）: {file}"));
                continue;
            }
            if !seen_alt.insert(file.clone()) {
                outcome.err("E_ALT_DUP", format!("对校本文件重复登记: {file}"));
            }
            if let Some(previous) = seen_files.get(&file) {
                outcome.err(
                    "E_ALT_DUP",
                    format!("对校本文件与第 {previous} 卷底本共用: _sources/{file}"),
                );
            }
            let full = root.join("_sources").join(&file);
            let metadata_ok = positive_integer(copy, "pages")
                && valid_printing_year(copy)
                && positive_integer(copy, "image_px_width")
                && valid_text_layer(copy);
            if !full.exists() {
                if let Some(index) = &archive_index {
                    let member = archive_member_name(&file);
                    match index.get(&member) {
                        Some((actual, bytes)) => {
                            let mut ok = true;
                            if actual != &expected {
                                outcome.err(
                                    "E_ALT_SHA256",
                                    format!("对校本归档成员 SHA-256 不符（{member}）: 期望 {expected}，实际 {actual}"),
                                );
                                ok = false;
                            }
                            if *bytes != expected_bytes {
                                outcome.err(
                                    "E_ALT_BYTES",
                                    format!(
                                        "对校本归档成员字节数不符（{member}）: 期望 {expected_bytes}，实际 {bytes}"
                                    ),
                                );
                                ok = false;
                            }
                            if ok {
                                archive_verified += 1;
                                if metadata_ok {
                                    alt_checked += 1;
                                }
                            }
                            continue;
                        }
                        None => outcome.err(
                            "E_ALT_MISSING",
                            format!("对校本不在磁盘且正本归档缺成员 {member}: _sources/{file}"),
                        ),
                    }
                } else {
                    outcome.err("E_ALT_MISSING", format!("对校本缺失: _sources/{file}"));
                }
                continue;
            }
            if !stays_under(&alt_base, &full) {
                outcome.err("E_ALT_PATH", format!("对校本实际路径逃逸出 _sources/: {file}"));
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
                    if ok && metadata_ok {
                        alt_checked += 1;
                    }
                }
                Err(e) => outcome.err("E_ALT_READ", format!("对校本读取失败（{file}）: {e}")),
            }
        }
    }
    outcome.data["alt_files"] = json!(alt_files);
    outcome.data["alt_checked"] = json!(alt_checked);
    outcome.data["alt_expected"] = json!(alt_expected);
    outcome.data["archive"] = json!(archive_used);
    outcome.data["archive_verified"] = json!(archive_verified);
    outcome.data["total"] = json!(EXPECTED_TOTAL);
    Ok(outcome)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::path::PathBuf;

    fn temp_root(tag: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("thorndike-src-{tag}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(dir.join("baseline")).unwrap();
        fs::create_dir_all(dir.join("_sources")).unwrap();
        dir
    }

    fn hashed_file(root: &Path, rel: &str, content: &str) -> (String, u64) {
        let full = root.join(rel);
        if let Some(parent) = full.parent() {
            fs::create_dir_all(parent).unwrap();
        }
        fs::write(&full, content).unwrap();
        sha256_file(&full).unwrap()
    }

    fn volume_entry(root: &Path, volume: u64, rel: &str) -> Value {
        let (sha256, bytes) = hashed_file(root, rel, &format!("base-{volume}"));
        json!({
            "volume": volume,
            "witness": {"file": rel, "sha256": sha256, "bytes": bytes, "pdf_pages": 1}
        })
    }

    fn alt_manifest(root: &Path, copies: usize, expected: u64) -> Value {
        let mut entries = Vec::new();
        for index in 0..copies {
            let volume = (index % EXPECTED_VOLUMES) as u64 + 1;
            let rel = format!("alt/copy-{index}.pdf");
            let (sha256, bytes) = hashed_file(root, &format!("_sources/{rel}"), &format!("alt-{index}"));
            entries.push(json!({
                "volume": volume,
                "file": rel,
                "pages": 1,
                "bytes": bytes,
                "sha256": sha256,
                "printing_year": "1923",
                "image_px_width": 100,
                "text_layer": "yes"
            }));
        }
        json!({"copies_expected": expected, "copies": entries})
    }

    fn write_json(root: &Path, rel: &str, value: &Value) {
        fs::write(root.join(rel), value.to_string()).unwrap();
    }

    fn valid_root(tag: &str) -> PathBuf {
        let root = temp_root(tag);
        let volumes: Vec<Value> = (1..=EXPECTED_VOLUMES as u64)
            .map(|volume| volume_entry(&root, volume, &format!("_sources/vol-{volume}.pdf")))
            .collect();
        write_json(
            &root,
            "baseline/sources.json",
            &json!({"book": {"volumes": EXPECTED_VOLUMES}, "volumes": volumes}),
        );
        write_json(
            &root,
            "baseline/alt-sources.json",
            &alt_manifest(&root, EXPECTED_COPIES as usize, EXPECTED_COPIES),
        );
        root
    }

    fn error_codes(outcome: &Outcome) -> Vec<&str> {
        outcome.errors.iter().map(|finding| finding.code.as_str()).collect()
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
    fn verifies_eight_volumes_and_alt_copies() {
        let root = valid_root("ok");
        let outcome = check(&root).unwrap();
        assert!(outcome.is_ok(), "{:?}", outcome.errors);
        assert_eq!(outcome.data["checked"], EXPECTED_VOLUMES);
        assert_eq!(outcome.data["verified"], EXPECTED_VOLUMES);
        assert_eq!(outcome.data["alt_files"], EXPECTED_COPIES);
        assert_eq!(outcome.data["alt_checked"], EXPECTED_COPIES);
        assert_eq!(outcome.data["alt_expected"], EXPECTED_COPIES);
        assert_eq!(outcome.data["total"], EXPECTED_TOTAL);
        assert_eq!(outcome.data["pdf_pages_verified"], false);
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn flags_volume_count_and_set_mismatch() {
        let root = temp_root("count");
        let volumes: Vec<Value> = (1..7)
            .map(|volume| volume_entry(&root, volume, &format!("_sources/vol-{volume}.pdf")))
            .collect();
        write_json(
            &root,
            "baseline/sources.json",
            &json!({"book": {"volumes": 7}, "volumes": volumes}),
        );
        write_json(
            &root,
            "baseline/alt-sources.json",
            &alt_manifest(&root, EXPECTED_COPIES as usize, EXPECTED_COPIES),
        );
        let outcome = check(&root).unwrap();
        let found = error_codes(&outcome);
        assert!(found.contains(&"E_SOURCE_COUNT"), "{found:?}");
        assert!(found.contains(&"E_SOURCE_VOLUME"), "{found:?}");
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn flags_duplicate_volume_and_shared_file() {
        let root = valid_root("dup");
        let mut duplicate_volume: Vec<Value> = (1..EXPECTED_VOLUMES as u64)
            .map(|volume| volume_entry(&root, volume, &format!("_sources/vol-{volume}.pdf")))
            .collect();
        duplicate_volume.push(volume_entry(&root, 1, "_sources/vol-dup.pdf"));
        write_json(
            &root,
            "baseline/sources.json",
            &json!({"book": {"volumes": EXPECTED_VOLUMES}, "volumes": duplicate_volume}),
        );
        let outcome = check(&root).unwrap();
        let found = error_codes(&outcome);
        assert!(found.contains(&"E_SOURCE_DUP"), "{found:?}");
        assert!(found.contains(&"E_SOURCE_VOLUME"), "{found:?}");

        let mut shared: Vec<Value> = (1..=EXPECTED_VOLUMES as u64)
            .map(|volume| volume_entry(&root, volume, &format!("_sources/vol-{volume}.pdf")))
            .collect();
        shared[7] = volume_entry(&root, EXPECTED_VOLUMES as u64, "_sources/vol-1.pdf");
        write_json(
            &root,
            "baseline/sources.json",
            &json!({"book": {"volumes": EXPECTED_VOLUMES}, "volumes": shared}),
        );
        let outcome = check(&root).unwrap();
        let found = error_codes(&outcome);
        assert!(found.contains(&"E_SOURCE_FILE_DUP"), "{found:?}");
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn rejects_source_paths_outside_sources_or_with_traversal() {
        let root = valid_root("path");
        let mut volumes: Vec<Value> = (1..=EXPECTED_VOLUMES as u64)
            .map(|volume| volume_entry(&root, volume, &format!("_sources/vol-{volume}.pdf")))
            .collect();
        for bad in [
            "/absolute.pdf",
            "C:/windows.pdf",
            "../escape.pdf",
            "plain.pdf",
            "_sources\\x.pdf",
            "_sources/bad\u{0001}.pdf",
        ] {
            volumes[0] = json!({
                "volume": 1,
                "witness": {"file": bad, "sha256": "aa", "bytes": 1, "pdf_pages": 1}
            });
            write_json(
                &root,
                "baseline/sources.json",
                &json!({"book": {"volumes": EXPECTED_VOLUMES}, "volumes": volumes.clone()}),
            );
            let outcome = check(&root).unwrap();
            let found = error_codes(&outcome);
            assert!(found.contains(&"E_SOURCE_PATH"), "{bad}: {found:?}");
        }
        volumes[0] = volume_entry(&root, 1, "_sources/vol-1.pdf");
        write_json(
            &root,
            "baseline/sources.json",
            &json!({"book": {"volumes": EXPECTED_VOLUMES}, "volumes": volumes}),
        );
        let mut alt = alt_manifest(&root, EXPECTED_COPIES as usize, EXPECTED_COPIES);
        alt["copies"][0]["file"] = json!("../escape.pdf");
        write_json(&root, "baseline/alt-sources.json", &alt);
        let outcome = check(&root).unwrap();
        let found = error_codes(&outcome);
        assert!(found.contains(&"E_ALT_FIELD"), "{found:?}");
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn flags_missing_alt_manifest_as_missing_input() {
        let root = temp_root("noalt");
        let volumes: Vec<Value> = (1..=EXPECTED_VOLUMES as u64)
            .map(|volume| volume_entry(&root, volume, &format!("_sources/vol-{volume}.pdf")))
            .collect();
        write_json(
            &root,
            "baseline/sources.json",
            &json!({"book": {"volumes": EXPECTED_VOLUMES}, "volumes": volumes}),
        );
        let outcome = check(&root).unwrap();
        let found = error_codes(&outcome);
        assert!(found.contains(&"E_ALT_MANIFEST"), "{found:?}");
        assert_eq!(outcome.exit_code(), 2);
        assert!(matches!(outcome.failure, Some(AppError::Missing(_))));
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn flags_alt_reusing_baseline_file() {
        let root = valid_root("cross");
        let mut alt = alt_manifest(&root, EXPECTED_COPIES as usize, EXPECTED_COPIES);
        alt["copies"][0]["file"] = json!("vol-1.pdf");
        write_json(&root, "baseline/alt-sources.json", &alt);
        let outcome = check(&root).unwrap();
        let found = error_codes(&outcome);
        assert!(found.contains(&"E_ALT_DUP"), "{found:?}");
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn stays_under_fails_closed_when_canonicalize_fails() {
        let root = temp_root("under");
        assert!(!stays_under(&root.join("_sources"), &root.join("_sources/missing.pdf")));
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn flags_alt_count_and_metadata_violations() {
        let root = valid_root("altcount");
        let mut alt = alt_manifest(&root, EXPECTED_COPIES as usize, EXPECTED_COPIES - 1);
        alt["copies"][0]["pages"] = json!(0);
        alt["copies"][0]["printing_year"] = json!("20xx");
        alt["copies"][0]["image_px_width"] = json!(0);
        alt["copies"][0]["text_layer"] = json!("maybe");
        write_json(&root, "baseline/alt-sources.json", &alt);
        let outcome = check(&root).unwrap();
        let found = error_codes(&outcome);
        assert!(found.contains(&"E_ALT_COUNT"), "{found:?}");
        assert!(found.contains(&"E_ALT_FIELD"), "{found:?}");
        assert_eq!(outcome.data["alt_checked"], EXPECTED_COPIES - 1);
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn flags_alt_hash_and_byte_mismatch() {
        let root = valid_root("alt");
        let mut alt = alt_manifest(&root, EXPECTED_COPIES as usize, EXPECTED_COPIES);
        alt["copies"][0]["sha256"] = json!("00");
        alt["copies"][0]["bytes"] = json!(999);
        write_json(&root, "baseline/alt-sources.json", &alt);
        let bad = check(&root).unwrap();
        let found = error_codes(&bad);
        assert!(found.contains(&"E_ALT_SHA256"), "{found:?}");
        assert!(found.contains(&"E_ALT_BYTES"), "{found:?}");
        assert_eq!(bad.data["alt_checked"], EXPECTED_COPIES - 1);
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn flags_missing_source_file_and_fields() {
        let root = valid_root("fields");
        fs::remove_file(root.join("_sources/vol-3.pdf")).unwrap();
        let outcome = check(&root).unwrap();
        let found = error_codes(&outcome);
        assert!(found.contains(&"E_SOURCE_MISSING"), "{found:?}");

        let mut volumes: Vec<Value> = (1..=EXPECTED_VOLUMES as u64)
            .map(|volume| volume_entry(&root, volume, &format!("_sources/vol-{volume}.pdf")))
            .collect();
        volumes[0] = json!({"volume": 0, "witness": {}});
        write_json(
            &root,
            "baseline/sources.json",
            &json!({"book": {"volumes": EXPECTED_VOLUMES}, "volumes": volumes}),
        );
        let outcome = check(&root).unwrap();
        let found = error_codes(&outcome);
        assert!(found.contains(&"E_SOURCE_FIELD"), "{found:?}");
        assert!(found.contains(&"E_SOURCE_VOLUME"), "{found:?}");
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn non_utf8_manifests_return_data_error_not_missing() {
        let root = valid_root("nonutf8");
        fs::write(root.join("baseline/sources.json"), [0xff, 0xfe]).unwrap();
        assert_eq!(check(&root).unwrap_err().exit_code(), 3);

        let root = valid_root("alt-nonutf8");
        fs::write(root.join("baseline/alt-sources.json"), [0xff, 0xfe]).unwrap();
        assert_eq!(check(&root).unwrap_err().exit_code(), 3);
        let _ = fs::remove_dir_all(&root);
    }

    fn write_flat_tar(path: &Path, entries: &[(String, Vec<u8>)]) {
        let mut bytes = Vec::new();
        for (name, data) in entries {
            let mut header = [0u8; 512];
            let name_bytes = name.as_bytes();
            assert!(name_bytes.len() <= 100);
            header[..name_bytes.len()].copy_from_slice(name_bytes);
            header[100..108].copy_from_slice(b"0000644\0");
            header[108..116].copy_from_slice(b"0000000\0");
            header[116..124].copy_from_slice(b"0000000\0");
            let size_octal = format!("{:011o}\0", data.len());
            header[124..136].copy_from_slice(size_octal.as_bytes());
            header[136..148].copy_from_slice(b"00000000000\0");
            for byte in &mut header[148..156] {
                *byte = b' ';
            }
            header[156] = b'0';
            header[257..263].copy_from_slice(b"ustar\0");
            header[263..265].copy_from_slice(b"00");
            let sum: u32 = header.iter().map(|byte| u32::from(*byte)).sum();
            let checksum = format!("{sum:06o}\0 ");
            header[148..156].copy_from_slice(checksum.as_bytes());
            bytes.extend_from_slice(&header);
            bytes.extend_from_slice(data);
            let pad = (512 - data.len() % 512) % 512;
            bytes.extend(std::iter::repeat_n(0u8, pad));
        }
        bytes.extend_from_slice(&[0u8; 1024]);
        fs::write(path, bytes).unwrap();
    }

    #[test]
    fn verifies_sources_from_originals_archive() {
        let root = valid_root("originals-archive");
        let sources_text = fs::read_to_string(root.join("baseline/sources.json")).unwrap();
        let alt_text = fs::read_to_string(root.join("baseline/alt-sources.json")).unwrap();
        let sources: Value = serde_json::from_str(&sources_text).unwrap();
        let alt: Value = serde_json::from_str(&alt_text).unwrap();
        let mut entries = Vec::new();
        for vol in sources["volumes"].as_array().unwrap() {
            let file = vol["witness"]["file"].as_str().unwrap();
            let full = root.join(file);
            let data = fs::read(&full).unwrap();
            let name = archive_member_name(file);
            entries.push((name, data));
            fs::remove_file(full).unwrap();
        }
        for copy in alt["copies"].as_array().unwrap() {
            let file = copy["file"].as_str().unwrap();
            let full = root.join("_sources").join(file);
            let data = fs::read(&full).unwrap();
            let name = archive_member_name(file);
            entries.push((name, data));
            fs::remove_file(full).unwrap();
        }
        fs::create_dir_all(root.join("_sources/archive")).unwrap();
        write_flat_tar(&root.join("_sources/archive/originals.tar"), &entries);
        let mut doc = sources;
        doc["originals_archive"] = json!("_sources/archive/originals.tar");
        write_json(&root, "baseline/sources.json", &doc);

        let outcome = check(&root).unwrap();
        assert!(outcome.is_ok(), "{:?}", outcome.errors);
        assert_eq!(outcome.data["verified"], EXPECTED_VOLUMES);
        assert_eq!(outcome.data["alt_checked"], EXPECTED_COPIES);
        assert_eq!(outcome.data["archive_verified"], EXPECTED_TOTAL);
        assert_eq!(outcome.data["archive"], "_sources/archive/originals.tar");
        assert_eq!(outcome.data["volumes"][0]["archived"], true);
        let _ = fs::remove_dir_all(&root);
    }
}
