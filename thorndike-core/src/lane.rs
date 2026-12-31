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
// `Event` 的 clap 参数多（ADR-0176 条 4）；CLI 只解析一次，不装箱以保持 derivation 简单。
#[allow(clippy::large_enum_variant)]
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
    /// 追加一条结构化事件（`subagent`／`violation`，ADR-0176）
    Event {
        /// 事件字段
        #[command(flatten)]
        args: EventArgs,
    },
    /// 复算既有日志的每行哈希与链式衔接
    Check {
        /// lane 标识
        #[arg(long)]
        lane: String,
    },
    /// 从 `batch-log.jsonl` 确定性生成 `batch-log.md`（禁手改，ADR-0176）
    Render {
        /// lane 标识
        #[arg(long)]
        lane: String,
        /// 只比对不写盘
        #[arg(long)]
        check: bool,
    },
}

/// `lane log event` 参数（ADR-0176 条 4）。
#[derive(Debug, Clone, PartialEq, Eq, clap::Args)]
pub struct EventArgs {
    /// lane 标识
    #[arg(long)]
    pub lane: String,
    /// 副本标识（须属该 lane 卷域）
    #[arg(long)]
    pub copy: String,
    /// 事件消息
    #[arg(long)]
    pub message: String,
    /// 会话标识
    #[arg(long)]
    pub session_id: String,
    /// 产出模型标识
    #[arg(long)]
    pub model: String,
    /// ISO 8601 时间戳
    #[arg(long)]
    pub created_at: String,
    /// 事件类型：`subagent` 或 `violation`
    #[arg(long)]
    pub kind: String,
    /// 子代理角色类型（`subagent` 必填，如 `OCR1–OCR10`／`read1`）
    #[arg(long)]
    pub role_type: Option<String>,
    /// 用途（`subagent` 必填）
    #[arg(long)]
    pub purpose: Option<String>,
    /// 授权依据（`subagent` 必填）
    #[arg(long)]
    pub approval_ref: Option<String>,
    /// 授权口径：`standing` 或 `per_turn`（`subagent` 必填）
    #[arg(long)]
    pub approval_scope: Option<String>,
    /// 派发数（`subagent` 必填，≥1）
    #[arg(long)]
    pub dispatched: Option<u64>,
    /// 完成数
    #[arg(long)]
    pub completed: Option<u64>,
    /// 失败数
    #[arg(long)]
    pub failed: Option<u64>,
    /// 停滞止损数
    #[arg(long)]
    pub stalled_stopped: Option<u64>,
    /// 峰值并发
    #[arg(long)]
    pub concurrency_peak: Option<u64>,
    /// 类型替代说明（如 `general-purpose`）
    #[arg(long)]
    pub type_substitution: Option<String>,
    /// 标记回填重建条目
    #[arg(long)]
    pub reconstructed: bool,
    /// 备注（原样渲染到 md）
    #[arg(long)]
    pub notes: Option<String>,
    /// 违例 id（`violation` 必填）
    #[arg(long)]
    pub violation_id: Option<String>,
    /// 违例路径，逗号分隔（`violation` 必填）
    #[arg(long)]
    pub violation_paths: Option<String>,
    /// 违例状态：`open`（默认）或 `closed`
    #[arg(long)]
    pub violation_state: Option<String>,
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

fn markdown_path(root: &Path, lane: &str) -> Result<PathBuf, AppError> {
    Ok(log_path(root, lane)?.with_file_name("batch-log.md"))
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
            LogCommand::Event { args } => append_event(root, args),
            LogCommand::Check { lane } => check_log(root, lane),
            LogCommand::Render { lane, check } => render_markdown_cmd(root, lane, *check),
        },
    }
}

fn validate_common(
    root: &Path,
    lane: &str,
    copy: &str,
    message: &str,
    session_id: &str,
    model: &str,
    created_at: &str,
) -> Result<(), AppError> {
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
    Ok(())
}

fn required<'a>(value: Option<&'a String>, field: &str, code: &str) -> Result<&'a str, AppError> {
    value
        .map(String::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .ok_or_else(|| AppError::Data(format!("{code}: 缺少必填字段 {field}")))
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
    append_with_extras(root, lane, copy, message, session_id, model, created_at, Map::new())
}

fn append_event(root: &Path, args: &EventArgs) -> Result<Outcome, AppError> {
    let mut extras = Map::new();
    match args.kind.as_str() {
        "subagent" => {
            let role_type = required(args.role_type.as_ref(), "role_type", "E_SUBAGENT_APPROVAL")?;
            let purpose = required(args.purpose.as_ref(), "purpose", "E_SUBAGENT_APPROVAL")?;
            let approval_ref = required(args.approval_ref.as_ref(), "approval_ref", "E_SUBAGENT_APPROVAL")?;
            let approval_scope = required(args.approval_scope.as_ref(), "approval_scope", "E_SUBAGENT_APPROVAL")?;
            if !matches!(approval_scope, "standing" | "per_turn") {
                return Err(AppError::Data(
                    "E_SUBAGENT_APPROVAL: approval_scope 须为 standing 或 per_turn".to_string(),
                ));
            }
            let dispatched = args
                .dispatched
                .filter(|n| *n >= 1)
                .ok_or_else(|| AppError::Data("E_SUBAGENT_APPROVAL: dispatched 必填且 ≥1".to_string()))?;
            let mut sub = Map::new();
            sub.insert("role_type".to_string(), json!(role_type));
            sub.insert("purpose".to_string(), json!(purpose));
            sub.insert("approval_ref".to_string(), json!(approval_ref));
            sub.insert("approval_scope".to_string(), json!(approval_scope));
            sub.insert("dispatched".to_string(), json!(dispatched));
            for (key, value) in [
                ("completed", args.completed),
                ("failed", args.failed),
                ("stalled_stopped", args.stalled_stopped),
                ("concurrency_peak", args.concurrency_peak),
            ] {
                if let Some(n) = value {
                    sub.insert(key.to_string(), json!(n));
                }
            }
            if let Some(s) = args
                .type_substitution
                .as_deref()
                .map(str::trim)
                .filter(|s| !s.is_empty())
            {
                sub.insert("type_substitution".to_string(), json!(s));
            }
            if args.reconstructed {
                sub.insert("reconstructed".to_string(), json!(true));
            }
            extras.insert("kind".to_string(), json!("subagent"));
            extras.insert("subagent".to_string(), Value::Object(sub));
        }
        "violation" => {
            let id = required(args.violation_id.as_ref(), "violation_id", "E_SUBAGENT_VIOLATION")?;
            let paths_raw = required(args.violation_paths.as_ref(), "violation_paths", "E_SUBAGENT_VIOLATION")?;
            let paths: Vec<&str> = paths_raw.split(',').map(str::trim).filter(|s| !s.is_empty()).collect();
            if paths.is_empty() {
                return Err(AppError::Data(
                    "E_SUBAGENT_VIOLATION: violation_paths 至少一项".to_string(),
                ));
            }
            let state = args.violation_state.as_deref().unwrap_or("open");
            if !matches!(state, "open" | "closed") {
                return Err(AppError::Data(
                    "E_SUBAGENT_VIOLATION: violation_state 须为 open 或 closed".to_string(),
                ));
            }
            extras.insert("kind".to_string(), json!("violation"));
            extras.insert(
                "violation".to_string(),
                json!({"id": id, "paths": paths, "state": state}),
            );
        }
        other => {
            return Err(AppError::Data(format!(
                "E_SUBAGENT_EVENT: 未知事件类型 {other:?}（仅支持 subagent／violation）"
            )));
        }
    }
    if let Some(notes) = args.notes.as_deref().filter(|s| !s.trim().is_empty()) {
        extras.insert("notes".to_string(), json!(notes));
    }
    append_with_extras(
        root,
        &args.lane,
        &args.copy,
        &args.message,
        &args.session_id,
        &args.model,
        &args.created_at,
        extras,
    )
}

fn append_with_extras(
    root: &Path,
    lane: &str,
    copy: &str,
    message: &str,
    session_id: &str,
    model: &str,
    created_at: &str,
    extras: Map<String, Value>,
) -> Result<Outcome, AppError> {
    validate_common(root, lane, copy, message, session_id, model, created_at)?;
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
    for (key, value) in extras {
        entry.insert(key, value);
    }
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
    let md = write_markdown(root, lane)?;
    Ok(Outcome::new(json!({
        "path": rel(root, &path),
        "markdown": rel(root, &md),
        "entries": lines.len(),
        "last_entry_sha256": hash,
        "appended": true,
    })))
}

fn load_entries(root: &Path, lane: &str) -> Result<(PathBuf, Vec<Value>, Option<String>), AppError> {
    let path = log_path(root, lane)?;
    if !path.exists() {
        return Ok((path, Vec::new(), None));
    }
    let text = read_text(&path, &rel(root, &path))?;
    let mut entries = Vec::new();
    let mut last = None;
    for (i, line) in text.lines().enumerate() {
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
        if !value.is_object() {
            return Err(AppError::Data(format!(
                "E_LANE_LOG: {} 第 {} 行非对象",
                rel(root, &path),
                i + 1
            )));
        }
        last = value.get("entry_sha256").and_then(Value::as_str).map(str::to_string);
        entries.push(value);
    }
    Ok((path, entries, last))
}

fn value_str<'a>(value: &'a Value, key: &str) -> &'a str {
    value.get(key).and_then(Value::as_str).unwrap_or("—")
}

fn value_num(value: &Value, key: &str) -> String {
    value
        .get(key)
        .and_then(Value::as_u64)
        .map(|n| n.to_string())
        .unwrap_or_else(|| "—".to_string())
}

/// 从 `batch-log.jsonl` 的条目确定性生成 `batch-log.md` 文本（ADR-0176 条 4.3）。
#[must_use]
pub fn render_markdown(lane: &str, entries: &[Value]) -> String {
    let last = entries
        .last()
        .and_then(|v| v.get("entry_sha256"))
        .and_then(Value::as_str)
        .unwrap_or("");
    let mut out = String::new();
    out.push_str(&format!("# 001 lane {lane} 批次日志\n\n"));
    out.push_str(&format!(
        "> 本文件由 `thorndike lane log render --lane {lane}` 从同目录 `batch-log.jsonl` 确定性生成，禁手改（ADR-0176）。\n\n"
    ));
    out.push_str(&format!("* 条目数：{}\n", entries.len()));
    out.push_str(&format!("* 链尾 `entry_sha256`：`{last}`\n"));
    out.push_str("* 口径：子代理实例数、并发数、波次数不设上限；按批计数、按周结算（ADR-0176）\n");
    if entries.is_empty() {
        return out;
    }
    out.push_str("\n## 条目\n");
    for (i, entry) in entries.iter().enumerate() {
        out.push_str(&format!(
            "\n### {}. {} — {}\n\n",
            i + 1,
            value_str(entry, "created_at"),
            value_str(entry, "message")
        ));
        out.push_str(&format!(
            "* 副本：`{}`｜会话：`{}`｜模型：`{}`\n",
            value_str(entry, "copy"),
            value_str(entry, "session_id"),
            value_str(entry, "model")
        ));
        match entry.get("kind").and_then(Value::as_str) {
            Some("subagent") => {
                if let Some(sub) = entry.get("subagent") {
                    out.push_str(&format!(
                        "* 事件：`subagent`｜角色类型：{}｜用途：{}\n",
                        value_str(sub, "role_type"),
                        value_str(sub, "purpose")
                    ));
                    out.push_str(&format!(
                        "* 派发／完成／失败／停滞止损：{}／{}／{}／{}\n",
                        value_num(sub, "dispatched"),
                        value_num(sub, "completed"),
                        value_num(sub, "failed"),
                        value_num(sub, "stalled_stopped")
                    ));
                    out.push_str(&format!("* 峰值并发：{}\n", value_num(sub, "concurrency_peak")));
                    out.push_str(&format!(
                        "* 授权：`{}`（{}）\n",
                        value_str(sub, "approval_scope"),
                        value_str(sub, "approval_ref")
                    ));
                    if sub.get("type_substitution").and_then(Value::as_str).is_some() {
                        out.push_str(&format!("* 类型替代：{}\n", value_str(sub, "type_substitution")));
                    }
                    if sub.get("reconstructed").and_then(Value::as_bool) == Some(true) {
                        out.push_str("* 重建标记：`reconstructed=true`\n");
                    }
                }
            }
            Some("violation") => {
                if let Some(v) = entry.get("violation") {
                    let paths = v
                        .get("paths")
                        .and_then(Value::as_array)
                        .map(|arr| {
                            arr.iter()
                                .filter_map(Value::as_str)
                                .map(|s| format!("`{s}`"))
                                .collect::<Vec<_>>()
                                .join("、")
                        })
                        .unwrap_or_else(|| "—".to_string());
                    out.push_str(&format!(
                        "* 事件：`violation`｜id：`{}`｜状态：`{}`｜路径：{}\n",
                        value_str(v, "id"),
                        value_str(v, "state"),
                        paths
                    ));
                }
            }
            _ => {}
        }
        if let Some(notes) = entry.get("notes").and_then(Value::as_str) {
            out.push('\n');
            out.push_str(notes.trim_end());
            out.push('\n');
        }
    }
    out
}

fn write_markdown(root: &Path, lane: &str) -> Result<PathBuf, AppError> {
    let (_json_path, entries, _last) = load_entries(root, lane)?;
    let md = render_markdown(lane, &entries);
    let md_path = markdown_path(root, lane)?;
    if let Some(parent) = md_path.parent() {
        fs::create_dir_all(parent).map_err(|e| AppError::Data(format!("创建目录失败: {e}")))?;
    }
    write_atomic(&md_path, md.as_bytes())
        .map_err(|e| AppError::Data(format!("写 {} 失败: {e}", rel(root, &md_path))))?;
    Ok(md_path)
}

fn render_markdown_cmd(root: &Path, lane: &str, check_only: bool) -> Result<Outcome, AppError> {
    let (json_path, entries, last) = load_entries(root, lane)?;
    if !json_path.exists() {
        return Ok(Outcome::new(json!({
            "path": rel(root, &json_path),
            "entries": 0,
            "skipped": true,
            "ok": true,
        })));
    }
    let md_path = markdown_path(root, lane)?;
    let rel_md = rel(root, &md_path);
    let expected = render_markdown(lane, &entries);
    if check_only {
        let mut outcome = Outcome::new(json!({
            "path": rel_md,
            "entries": entries.len(),
            "ok": true,
        }));
        let existing = if md_path.exists() {
            Some(read_text(&md_path, &rel_md)?)
        } else {
            None
        };
        if existing.as_deref() != Some(expected.as_str()) {
            outcome.err(
                "E_LANE_RENDER",
                format!("{rel_md} 缺失或与渲染结果不一致（禁手改；请运行 lane log render）"),
            );
            outcome.data["ok"] = json!(false);
        }
        return Ok(outcome);
    }
    if let Some(parent) = md_path.parent() {
        fs::create_dir_all(parent).map_err(|e| AppError::Data(format!("创建目录失败: {e}")))?;
    }
    write_atomic(&md_path, expected.as_bytes()).map_err(|e| AppError::Data(format!("写 {} 失败: {e}", rel_md)))?;
    Ok(Outcome::new(json!({
        "path": rel_md,
        "entries": entries.len(),
        "last_entry_sha256": last,
        "written": true,
    })))
}

/// 复算既有日志的每行哈希与链式衔接（供 `lane log check` 与 `check subagent-policy` 复用）。
pub(crate) fn check_log(root: &Path, lane: &str) -> Result<Outcome, AppError> {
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

    #[test]
    fn event_render_roundtrip_and_check_detects_tamper() {
        let root = fixture_root();
        let args = EventArgs {
            lane: "V1.2".into(),
            copy: "vol1_1929_dli".into(),
            message: "batch A".into(),
            session_id: "s1".into(),
            model: "m1".into(),
            created_at: "2026-12-30T12:00:00+08:00".into(),
            kind: "subagent".into(),
            role_type: Some("OCR1".into()),
            purpose: Some("round".into()),
            approval_ref: Some("ADR-0176".into()),
            approval_scope: Some("standing".into()),
            dispatched: Some(3),
            completed: Some(3),
            failed: Some(0),
            stalled_stopped: Some(0),
            concurrency_peak: Some(2),
            type_substitution: Some("general-purpose".into()),
            reconstructed: true,
            notes: Some("备注".into()),
            violation_id: None,
            violation_paths: None,
            violation_state: None,
        };
        let out = run(
            &LaneWhat::Log {
                command: LogCommand::Event { args },
            },
            &root,
        )
        .unwrap();
        assert!(out.is_ok(), "{:?}", out.errors);
        let md_path = root.join("specs/001-critical-en-base-text/results/001-lane-V1.2/batch-log.md");
        let md = fs::read_to_string(&md_path).unwrap();
        assert!(md.contains("类型替代：general-purpose"));
        assert!(md.contains("重建标记：`reconstructed=true`"));
        assert!(md.contains("备注"));
        let check = run(
            &LaneWhat::Log {
                command: LogCommand::Render {
                    lane: "V1.2".into(),
                    check: true,
                },
            },
            &root,
        )
        .unwrap();
        assert!(check.is_ok(), "{:?}", check.errors);
        fs::write(&md_path, md.replace("batch A", "tampered")).unwrap();
        let bad = run(
            &LaneWhat::Log {
                command: LogCommand::Render {
                    lane: "V1.2".into(),
                    check: true,
                },
            },
            &root,
        )
        .unwrap();
        assert!(bad.errors.iter().any(|e| e.code == "E_LANE_RENDER"));
        let rewrite = run(
            &LaneWhat::Log {
                command: LogCommand::Render {
                    lane: "V1.2".into(),
                    check: false,
                },
            },
            &root,
        )
        .unwrap();
        assert!(rewrite.is_ok(), "{:?}", rewrite.errors);
        assert_eq!(fs::read_to_string(&md_path).unwrap(), md);
        let skipped = run(
            &LaneWhat::Log {
                command: LogCommand::Render {
                    lane: "V6".into(),
                    check: true,
                },
            },
            &root,
        )
        .unwrap();
        assert!(skipped.is_ok());
        assert_eq!(skipped.data["skipped"], true);
        let _ = fs::remove_dir_all(&root);
    }
}
