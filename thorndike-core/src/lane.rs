//! `thorndike lane log`：批次日志 Rust 化（088 T-5；ADR-0159-3 执行手段）。
//!
//! 落点由 lane 推导：`specs/001-critical-en-base-text/results/001-lane-<lane>/batch-log.jsonl`，
//! 不接受任意 `--out`；每行一条规范化 JSON 记录，带 `prev_sha256` → `entry_sha256` 哈希链，
//! 追加写与 `--check` 复算均由 Rust 承担，防手改与 `state/` 证据黑洞。

use std::fs;
use std::path::{Path, PathBuf};

use clap::Subcommand;
use serde_json::{Map, Value, json};

use crate::lane_guard::{canonical_sha256, is_iso8601, lane_scope_error, lane_volumes, registered_copies};
use crate::outcome::{AppError, Outcome};
use crate::util::{read_text, rel, write_atomic};

const BATCH_LOG_DIR: &str = "specs/001-critical-en-base-text/results";

/// `thorndike lane` 子命令。
#[derive(Debug, Clone, PartialEq, Eq, Subcommand)]
pub enum LaneWhat {
    /// 追加一条带哈希链的批次日志
    Log {
        /// 日志子命令
        #[command(subcommand)]
        command: LogCommand,
    },
}

/// `thorndike lane log` 子命令。
#[derive(Debug, Clone, PartialEq, Eq, Subcommand)]
pub enum LogCommand {
    /// 追加一条日志并复算哈希链
    Append {
        /// lane 标识（ADR-0147 平衡八路）
        #[arg(long)]
        lane: String,
        /// 副本标识（须属该 lane 卷域）
        #[arg(long)]
        copy: String,
        /// 批次消息
        #[arg(long)]
        message: String,
        /// 会话标识
        #[arg(long)]
        session_id: String,
        /// 产出模型标识
        #[arg(long)]
        model: String,
        /// ISO 8601 时间戳
        #[arg(long)]
        created_at: String,
    },
    /// 复算既有日志的每行哈希与链式衔接
    Check {
        /// lane 标识
        #[arg(long)]
        lane: String,
    },
}

fn log_path(root: &Path, lane: &str) -> Result<PathBuf, AppError> {
    if lane_volumes(lane).is_none() {
        return Err(AppError::Data(format!("E_LANE_SCOPE: 未登记 lane {lane}")));
    }
    Ok(root
        .join(BATCH_LOG_DIR)
        .join(format!("001-lane-{lane}"))
        .join("batch-log.jsonl"))
}

/// 按子命令分派 `lane`。
pub fn run(what: &LaneWhat, root: &Path) -> Result<Outcome, AppError> {
    match what {
        LaneWhat::Log { command } => match command {
            LogCommand::Append {
                lane,
                copy,
                message,
                session_id,
                model,
                created_at,
            } => append(root, lane, copy, message, session_id, model, created_at),
            LogCommand::Check { lane } => check(root, lane),
        },
    }
}

fn append(
    root: &Path,
    lane: &str,
    copy: &str,
    message: &str,
    session_id: &str,
    model: &str,
    created_at: &str,
) -> Result<Outcome, AppError> {
    let copies = registered_copies(root)?;
    if let Some(err) = lane_scope_error(lane, copy, &copies) {
        return Err(AppError::Data(err));
    }
    if !is_iso8601(created_at) {
        return Err(AppError::Data("E_LANE_LOG: created_at 非 ISO 8601".to_string()));
    }
    if message.trim().is_empty() || session_id.trim().is_empty() || model.trim().is_empty() {
        return Err(AppError::Data(
            "E_LANE_LOG: message／session_id／model 不得为空".to_string(),
        ));
    }
    let path = log_path(root, lane)?;
    let existing = if path.exists() {
        read_text(&path, &rel(root, &path))?
    } else {
        String::new()
    };
    let mut prev = None;
    let mut lines = Vec::new();
    for (i, line) in existing.lines().enumerate() {
        if line.trim().is_empty() {
            continue;
        }
        let value: Value = serde_json::from_str(line).map_err(|e| {
            AppError::Data(format!(
                "E_LANE_LOG: {} 第 {} 行非法 JSON: {e}",
                rel(root, &path),
                i + 1
            ))
        })?;
        let obj = value
            .as_object()
            .ok_or_else(|| AppError::Data(format!("E_LANE_LOG: {} 第 {} 行非对象", rel(root, &path), i + 1)))?;
        let mut without = obj.clone();
        let declared_owned = without.remove("entry_sha256");
        let declared = declared_owned.as_ref().and_then(Value::as_str).unwrap_or("");
        if canonical_sha256(&Value::Object(without)) != declared
            || obj.get("prev_sha256").and_then(Value::as_str) != prev.as_deref()
        {
            return Err(AppError::Data(format!(
                "E_LANE_LOG: {} 第 {} 行哈希链断裂（拒绝追加）",
                rel(root, &path),
                i + 1
            )));
        }
        prev = Some(declared.to_string());
        lines.push(line.to_string());
    }
    let mut entry = Map::new();
    entry.insert("created_at".to_string(), json!(created_at));
    entry.insert("lane".to_string(), json!(lane));
    entry.insert("copy".to_string(), json!(copy));
    entry.insert("session_id".to_string(), json!(session_id));
    entry.insert("model".to_string(), json!(model));
    entry.insert("message".to_string(), json!(message));
    entry.insert("prev_sha256".to_string(), json!(prev));
    let hash = canonical_sha256(&Value::Object(entry.clone()));
    entry.insert("entry_sha256".to_string(), json!(hash));
    let line = crate::lane_guard::canonical_json(&Value::Object(entry));
    lines.push(line);

    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| AppError::Data(format!("创建目录失败: {e}")))?;
    }
    let body = format!("{}\n", lines.join("\n"));
    write_atomic(&path, body.as_bytes()).map_err(|e| AppError::Data(format!("写 {} 失败: {e}", rel(root, &path))))?;
    Ok(Outcome::new(json!({
        "path": rel(root, &path),
        "entries": lines.len(),
        "last_entry_sha256": hash,
        "appended": true,
    })))
}

fn check(root: &Path, lane: &str) -> Result<Outcome, AppError> {
    let path = log_path(root, lane)?;
    if !path.exists() {
        return Ok(Outcome::new(json!({
            "path": rel(root, &path),
            "entries": 0,
            "ok": true,
            "skipped": true,
        })));
    }
    let text = read_text(&path, &rel(root, &path))?;
    let mut outcome = Outcome::new(json!({ "path": rel(root, &path), "entries": 0 }));
    let copies = registered_copies(root)?;
    let mut prev: Option<String> = None;
    let mut count = 0usize;
    for (i, line) in text.lines().enumerate() {
        if line.trim().is_empty() {
            continue;
        }
        count += 1;
        let value: Value = match serde_json::from_str(line) {
            Ok(v) => v,
            Err(e) => {
                outcome.err("E_LANE_LOG", format!("第 {} 行非法 JSON: {e}", i + 1));
                continue;
            }
        };
        let Some(obj) = value.as_object() else {
            outcome.err("E_LANE_LOG", format!("第 {} 行非对象", i + 1));
            continue;
        };
        let mut without = obj.clone();
        let declared_owned = without.remove("entry_sha256");
        let declared = declared_owned.as_ref().and_then(Value::as_str).unwrap_or("");
        if canonical_sha256(&Value::Object(without)) != declared {
            outcome.err("E_LANE_LOG", format!("第 {} 行 entry_sha256 不符", i + 1));
        }
        if obj.get("prev_sha256").and_then(Value::as_str) != prev.as_deref() {
            outcome.err("E_LANE_LOG", format!("第 {} 行 prev_sha256 链断裂", i + 1));
        }
        if obj.get("lane").and_then(Value::as_str) != Some(lane) {
            outcome.err("E_LANE_LOG", format!("第 {} 行 lane 不符", i + 1));
        }
        let copy = obj.get("copy").and_then(|v| v.as_str()).unwrap_or("");
        if let Some(err) = lane_scope_error(lane, copy, &copies) {
            outcome.err("E_LANE_LOG", format!("第 {} 行 {err}", i + 1));
        }
        if !obj.get("created_at").and_then(Value::as_str).is_some_and(is_iso8601) {
            outcome.err("E_LANE_LOG", format!("第 {} 行 created_at 非 ISO 8601", i + 1));
        }
        prev = Some(declared.to_string());
    }
    outcome.data["entries"] = json!(count);
    outcome.data["last_entry_sha256"] = json!(prev);
    outcome.data["ok"] = json!(outcome.is_ok());
    Ok(outcome)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicU64, Ordering};

    static SEQ: AtomicU64 = AtomicU64::new(0);

    fn fixture_root() -> PathBuf {
        let n = SEQ.fetch_add(1, Ordering::Relaxed);
        let root = std::env::temp_dir().join(format!("thorndike-lane-{}-{n}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(root.join("baseline")).unwrap();
        fs::write(
            root.join("baseline/sources.json"),
            r#"{"volumes":[{"volume":1,"witness":{"file":"_sources/vol1_1923_umich.pdf"}}]}"#,
        )
        .unwrap();
        fs::write(
            root.join("baseline/alt-sources.json"),
            r#"{"copies":[{"volume":1,"file":"alt/vol1/vol1_1929_dli.pdf"},{"volume":2,"file":"alt/vol2/vol2_1923_dli.pdf"}]}"#,
        )
        .unwrap();
        root
    }

    #[test]
    fn append_and_check_hash_chain() {
        let root = fixture_root();
        let out = run(
            &LaneWhat::Log {
                command: LogCommand::Append {
                    lane: "V1.2".into(),
                    copy: "vol1_1929_dli".into(),
                    message: "batch A redo".into(),
                    session_id: "s1".into(),
                    model: "m1".into(),
                    created_at: "2026-12-31T04:00:00Z".into(),
                },
            },
            &root,
        )
        .unwrap();
        assert!(out.is_ok(), "{:?}", out.errors);
        let checked = run(
            &LaneWhat::Log {
                command: LogCommand::Check { lane: "V1.2".into() },
            },
            &root,
        )
        .unwrap();
        assert!(checked.is_ok(), "{:?}", checked.errors);
        assert_eq!(checked.data["entries"], 1);

        // 篡改日志后 --check 必红
        let path = root.join("specs/001-critical-en-base-text/results/001-lane-V1.2/batch-log.jsonl");
        let text = fs::read_to_string(&path).unwrap();
        fs::write(&path, text.replace("batch A redo", "tampered")).unwrap();
        let bad = run(
            &LaneWhat::Log {
                command: LogCommand::Check { lane: "V1.2".into() },
            },
            &root,
        )
        .unwrap();
        assert!(bad.errors.iter().any(|e| e.code == "E_LANE_LOG"));
        // 篡改后拒绝追加
        let again = run(
            &LaneWhat::Log {
                command: LogCommand::Append {
                    lane: "V1.2".into(),
                    copy: "vol1_1929_dli".into(),
                    message: "more".into(),
                    session_id: "s1".into(),
                    model: "m1".into(),
                    created_at: "2026-12-31T04:00:01Z".into(),
                },
            },
            &root,
        );
        assert!(again.is_err());
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn append_rejects_cross_lane_and_unknown_lane() {
        let root = fixture_root();
        let cross = run(
            &LaneWhat::Log {
                command: LogCommand::Append {
                    lane: "V1.2".into(),
                    copy: "vol2_1923_dli".into(),
                    message: "x".into(),
                    session_id: "s".into(),
                    model: "m".into(),
                    created_at: "2026-12-31T04:00:00Z".into(),
                },
            },
            &root,
        );
        assert!(cross.is_err());
        let unknown = run(
            &LaneWhat::Log {
                command: LogCommand::Check { lane: "V9".into() },
            },
            &root,
        );
        assert!(unknown.is_err());
        let _ = fs::remove_dir_all(&root);
    }
}
