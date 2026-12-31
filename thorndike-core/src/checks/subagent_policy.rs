//! `check subagent-policy`：子代理期间性授权、台账与渲染的门禁（ADR-0176 条 6）。
//!
//! 判据：
//! 1. `lane-phase.json` 结构、lane 集合、history 单调与顶层一致性；
//! 2. 各 lane `batch-log.jsonl` 哈希链（复用 `lane::check_log`）；
//! 3. `subagent`／`violation` 事件字段、`standing` 授权时间窗与 `expires_at`；
//! 4. `violation` 按 id 的最新状态不得为 `open`；
//! 5. `batch-log.md` 须与 `lane log render` 的确定性输出一致（禁手改）。

use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

use serde_json::{Map, Value, json};

use crate::lane;
use crate::lane_guard::{LANE_VOLUMES, is_iso8601};
use crate::outcome::{AppError, Outcome};
use crate::util::{read_text, rel};

const PHASE_PATH: &str = "specs/001-critical-en-base-text/results/lane-phase.json";
const RESULTS_DIR: &str = "specs/001-critical-en-base-text/results";
const PHASE_SCHEMA: &str = "thorndike-lane-phase/v1";

/// 把 ISO 8601（`YYYY-MM-DDTHH:MM:SSZ` 或 `±HH:MM`）换算为 Unix 秒。
pub(crate) fn parse_iso8601_epoch(s: &str) -> Option<i64> {
    if !is_iso8601(s) {
        return None;
    }
    let bytes = s.as_bytes();
    let num = |range: std::ops::Range<usize>| -> Option<i64> { s.get(range)?.parse::<i64>().ok() };
    let year = num(0..4)?;
    let month = num(5..7)?;
    let day = num(8..10)?;
    let hour = num(11..13)?;
    let minute = num(14..16)?;
    let second = num(17..19)?;
    if !(1..=12).contains(&month) || !(1..=31).contains(&day) || hour > 23 || minute > 59 || second > 60 {
        return None;
    }
    let offset = if &s[19..] == "Z" {
        0
    } else {
        let sign = if bytes[19] == b'+' { 1 } else { -1 };
        let oh = num(20..22)?;
        let om = num(23..25)?;
        if oh > 23 || om > 59 {
            return None;
        }
        sign * (oh * 3600 + om * 60)
    };
    let days = days_from_civil(year, month, day);
    Some(days * 86_400 + hour * 3600 + minute * 60 + second - offset)
}

/// Howard Hinnant 的 civil-from-days 逆算法（1970-01-01 为 0）。
fn days_from_civil(year: i64, month: i64, day: i64) -> i64 {
    let y = if month <= 2 { year - 1 } else { year };
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = y - era * 400;
    let mp = (month + 9) % 12;
    let doy = (153 * mp + 2) / 5 + day - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

fn now_epoch() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| i64::try_from(d.as_secs()).unwrap_or(i64::MAX))
        .unwrap_or(0)
}

/// 解析后的并行期状态账本。
struct PhaseLedger {
    current_phase: String,
    expires_at: i64,
    active_intervals: Vec<(i64, i64)>,
}

impl PhaseLedger {
    fn standing_valid(&self, ts: i64) -> bool {
        ts <= self.expires_at
            && self
                .active_intervals
                .iter()
                .any(|&(start, end)| ts >= start && ts < end)
    }
}

fn nonempty_str<'a>(map: &'a Map<String, Value>, key: &str, code: &str) -> Result<&'a str, String> {
    map.get(key)
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .ok_or_else(|| format!("{code}: 缺少或为空字段 {key}"))
}

fn parse_phase(text: &str) -> Result<PhaseLedger, String> {
    let value: Value = serde_json::from_str(text).map_err(|e| format!("E_SUBAGENT_PHASE: 非法 JSON: {e}"))?;
    let obj = value
        .as_object()
        .ok_or_else(|| "E_SUBAGENT_PHASE: 顶层须为对象".to_string())?;
    if obj.get("schema").and_then(Value::as_str) != Some(PHASE_SCHEMA) {
        return Err(format!("E_SUBAGENT_PHASE: schema 须为 {PHASE_SCHEMA}"));
    }
    let phase = nonempty_str(obj, "phase", "E_SUBAGENT_PHASE")?;
    if !matches!(phase, "active" | "suspended" | "closed") {
        return Err(format!("E_SUBAGENT_PHASE: phase 非法：{phase}"));
    }
    let declared_at = nonempty_str(obj, "declared_at", "E_SUBAGENT_PHASE")?;
    let declared_ts =
        parse_iso8601_epoch(declared_at).ok_or_else(|| "E_SUBAGENT_PHASE: declared_at 非 ISO 8601".to_string())?;
    let _ = nonempty_str(obj, "declared_by", "E_SUBAGENT_PHASE")?;
    let approval = nonempty_str(obj, "approval", "E_SUBAGENT_PHASE")?;
    let expires_raw = nonempty_str(obj, "expires_at", "E_SUBAGENT_PHASE")?;
    let expires_at =
        parse_iso8601_epoch(expires_raw).ok_or_else(|| "E_SUBAGENT_PHASE: expires_at 非 ISO 8601".to_string())?;

    let lanes = obj
        .get("lanes")
        .and_then(Value::as_array)
        .ok_or_else(|| "E_SUBAGENT_PHASE: 缺 lanes 数组".to_string())?;
    let listed: Vec<&str> = lanes.iter().filter_map(Value::as_str).collect();
    let expected: Vec<&str> = LANE_VOLUMES.iter().map(|(id, _)| *id).collect();
    if listed.len() != lanes.len() || listed.len() != expected.len() {
        return Err("E_SUBAGENT_PHASE: lanes 须为八路 lane 标识全集".to_string());
    }
    for id in &expected {
        if !listed.contains(id) {
            return Err(format!("E_SUBAGENT_PHASE: lanes 缺 {id}"));
        }
    }

    let history = obj
        .get("history")
        .and_then(Value::as_array)
        .filter(|h| !h.is_empty())
        .ok_or_else(|| "E_SUBAGENT_PHASE: history 须为非空数组".to_string())?;
    let mut entries: Vec<(i64, &str, &str, &str)> = Vec::new();
    for (i, item) in history.iter().enumerate() {
        let h = item
            .as_object()
            .ok_or_else(|| format!("E_SUBAGENT_PHASE: history[{i}] 须为对象"))?;
        let h_phase = nonempty_str(h, "phase", "E_SUBAGENT_PHASE")?;
        if !matches!(h_phase, "active" | "suspended" | "closed") {
            return Err(format!("E_SUBAGENT_PHASE: history[{i}].phase 非法：{h_phase}"));
        }
        let h_at = nonempty_str(h, "declared_at", "E_SUBAGENT_PHASE")?;
        let h_ts = parse_iso8601_epoch(h_at)
            .ok_or_else(|| format!("E_SUBAGENT_PHASE: history[{i}].declared_at 非 ISO 8601"))?;
        let h_approval = nonempty_str(h, "approval", "E_SUBAGENT_PHASE")?;
        if let Some((last_ts, ..)) = entries.last()
            && h_ts <= *last_ts
        {
            return Err(format!("E_SUBAGENT_PHASE: history[{i}].declared_at 须严格递增"));
        }
        entries.push((h_ts, h_phase, h_at, h_approval));
    }
    let Some(&(last_ts, last_phase, last_at, last_approval)) = entries.last() else {
        return Err("E_SUBAGENT_PHASE: history 为空".to_string());
    };
    if last_phase != phase || last_at != declared_at || last_approval != approval || last_ts != declared_ts {
        return Err("E_SUBAGENT_PHASE: 顶层 phase／declared_at／approval 须与 history 末条一致".to_string());
    }
    let mut active_intervals = Vec::new();
    for (i, &(start, h_phase, ..)) in entries.iter().enumerate() {
        if h_phase != "active" {
            continue;
        }
        let end = entries.get(i + 1).map_or(i64::MAX, |&(next, ..)| next);
        active_intervals.push((start, end));
    }
    Ok(PhaseLedger {
        current_phase: phase.to_string(),
        expires_at,
        active_intervals,
    })
}

fn check_violation(
    value: &Value,
    line: usize,
    outcome: &mut Outcome,
    states: &mut std::collections::BTreeMap<String, String>,
) {
    let Some(obj) = value.as_object() else {
        outcome.err("E_SUBAGENT_VIOLATION", format!("第 {line} 行 violation 非对象"));
        return;
    };
    let id = match nonempty_str(obj, "id", "E_SUBAGENT_VIOLATION") {
        Ok(v) => v,
        Err(e) => {
            outcome.err("E_SUBAGENT_VIOLATION", format!("第 {line} 行 {e}"));
            return;
        }
    };
    let state = obj.get("state").and_then(Value::as_str).unwrap_or("");
    if !matches!(state, "open" | "closed") {
        outcome.err(
            "E_SUBAGENT_VIOLATION",
            format!("第 {line} 行 violation[{id}] state 须为 open 或 closed"),
        );
    }
    let paths_ok = obj
        .get("paths")
        .and_then(Value::as_array)
        .is_some_and(|arr| !arr.is_empty() && arr.iter().all(|p| p.as_str().is_some_and(|s| !s.trim().is_empty())));
    if !paths_ok {
        outcome.err(
            "E_SUBAGENT_VIOLATION",
            format!("第 {line} 行 violation[{id}] paths 须为非空字符串数组"),
        );
    }
    states.insert(id.to_string(), state.to_string());
}

fn check_subagent_event(value: &Value, line: usize, ledger: &PhaseLedger, outcome: &mut Outcome) {
    let Some(sub) = value.get("subagent").and_then(Value::as_object) else {
        outcome.err(
            "E_SUBAGENT_APPROVAL",
            format!("第 {line} 行 subagent 事件缺 subagent 对象"),
        );
        return;
    };
    let mut bad = false;
    for key in ["role_type", "purpose", "approval_ref", "approval_scope"] {
        let ok = sub
            .get(key)
            .and_then(Value::as_str)
            .is_some_and(|s| !s.trim().is_empty());
        if !ok {
            outcome.err(
                "E_SUBAGENT_APPROVAL",
                format!("第 {line} 行 subagent.{key} 须为非空字符串"),
            );
            bad = true;
        }
    }
    let scope = sub.get("approval_scope").and_then(Value::as_str).unwrap_or("");
    if !matches!(scope, "standing" | "per_turn") {
        if !bad {
            outcome.err(
                "E_SUBAGENT_APPROVAL",
                format!("第 {line} 行 approval_scope 须为 standing 或 per_turn"),
            );
        }
        bad = true;
    }
    let dispatched_ok = sub.get("dispatched").and_then(Value::as_u64).is_some_and(|n| n >= 1);
    if !dispatched_ok {
        outcome.err(
            "E_SUBAGENT_APPROVAL",
            format!("第 {line} 行 subagent.dispatched 须为 ≥1 整数"),
        );
        bad = true;
    }
    for key in ["completed", "failed", "stalled_stopped", "concurrency_peak"] {
        if sub.contains_key(key) && sub.get(key).and_then(Value::as_u64).is_none() {
            outcome.err(
                "E_SUBAGENT_APPROVAL",
                format!("第 {line} 行 subagent.{key} 须为非负整数"),
            );
            bad = true;
        }
    }
    if bad {
        return;
    }
    let created_at = value.get("created_at").and_then(Value::as_str).unwrap_or("");
    let Some(ts) = parse_iso8601_epoch(created_at) else {
        outcome.err(
            "E_SUBAGENT_APPROVAL",
            format!("第 {line} 行 created_at 非 ISO 8601（无法判定授权时间窗）"),
        );
        return;
    };
    if scope == "standing" && !ledger.standing_valid(ts) {
        outcome.err(
            "E_SUBAGENT_APPROVAL",
            format!("第 {line} 行 standing 授权事件不在 active 区间或已超过 expires_at"),
        );
    }
}

fn check_lane(root: &Path, lane: &str, ledger: &PhaseLedger, outcome: &mut Outcome) -> Result<Value, AppError> {
    let log_result = lane::check_log(root, lane)?;
    outcome.merge(log_result);
    let path = root
        .join(RESULTS_DIR)
        .join(format!("001-lane-{lane}"))
        .join("batch-log.jsonl");
    if !path.exists() {
        return Ok(json!({ "entries": 0, "subagent_events": 0 }));
    }
    let text = read_text(&path, &rel(root, &path))?;
    let mut entries: Vec<Value> = Vec::new();
    let mut subagent_events = 0usize;
    let mut violation_states: std::collections::BTreeMap<String, String> = std::collections::BTreeMap::new();
    for (i, line) in text.lines().enumerate() {
        if line.trim().is_empty() {
            continue;
        }
        let Ok(value) = serde_json::from_str::<Value>(line) else {
            continue;
        };
        let line_no = i + 1;
        match value.get("kind").and_then(Value::as_str) {
            None | Some("note") | Some("batch") => {}
            Some("subagent") => {
                subagent_events += 1;
                check_subagent_event(&value, line_no, ledger, outcome);
            }
            Some("violation") => {
                if let Some(v) = value.get("violation") {
                    check_violation(v, line_no, outcome, &mut violation_states);
                } else {
                    outcome.err(
                        "E_SUBAGENT_VIOLATION",
                        format!("第 {line_no} 行 violation 事件缺 violation 对象"),
                    );
                }
            }
            Some(other) => {
                outcome.err("E_SUBAGENT_APPROVAL", format!("第 {line_no} 行未知事件类型 {other}"));
            }
        }
        entries.push(value);
    }
    for (id, state) in &violation_states {
        if state != "closed" {
            outcome.err("E_SUBAGENT_VIOLATION", format!("lane {lane} 存在未闭环违例 {id}"));
        }
    }
    let md_path = root
        .join(RESULTS_DIR)
        .join(format!("001-lane-{lane}"))
        .join("batch-log.md");
    let expected = lane::render_markdown(lane, &entries);
    let existing = if md_path.exists() {
        Some(read_text(&md_path, &rel(root, &md_path))?)
    } else {
        None
    };
    if existing.as_deref() != Some(expected.as_str()) {
        outcome.err(
            "E_SUBAGENT_RENDER",
            format!(
                "{} 缺失或与渲染结果不一致（禁手改；请运行 thorndike lane log render --lane {lane}）",
                rel(root, &md_path)
            ),
        );
    }
    Ok(json!({
        "entries": entries.len(),
        "subagent_events": subagent_events,
        "violation_ids": violation_states.len(),
    }))
}

/// 执行 `check subagent-policy`。
pub fn check(root: &Path) -> Result<Outcome, AppError> {
    let mut outcome = Outcome::new(json!({ "phase": Value::Null, "lanes": {} }));
    let phase_path = root.join(PHASE_PATH);
    let text = match read_text(&phase_path, PHASE_PATH) {
        Ok(t) => t,
        Err(e) => {
            outcome.err("E_SUBAGENT_PHASE", format!("无法读取 {PHASE_PATH}: {}", e.message()));
            return Ok(outcome);
        }
    };
    let ledger = match parse_phase(&text) {
        Ok(l) => l,
        Err(msg) => {
            let (code, detail) = msg.split_once(": ").unwrap_or(("E_SUBAGENT_PHASE", &msg));
            outcome.err(code, detail);
            return Ok(outcome);
        }
    };
    outcome.data["phase"] = json!(ledger.current_phase);
    if ledger.current_phase == "active" && now_epoch() > ledger.expires_at {
        outcome.warn(
            "W_SUBAGENT_PHASE_EXPIRED",
            "lane-phase.json 仍为 active 但已超过 expires_at；新派发应停止并复评",
        );
    }
    let mut lanes_data = Map::new();
    for (lane_id, _) in LANE_VOLUMES {
        let data = check_lane(root, lane_id, &ledger, &mut outcome)?;
        lanes_data.insert((*lane_id).to_string(), data);
    }
    outcome.data["lanes"] = Value::Object(lanes_data);
    Ok(outcome)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::path::PathBuf;
    use std::sync::atomic::{AtomicU64, Ordering};

    use crate::lane::{EventArgs, LaneWhat, LogCommand};
    use crate::lane_guard::sha256_bytes;

    static SEQ: AtomicU64 = AtomicU64::new(0);

    fn fixture() -> PathBuf {
        let n = SEQ.fetch_add(1, Ordering::Relaxed);
        let root = std::env::temp_dir().join(format!("thorndike-subagent-{}-{n}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(root.join("baseline")).unwrap();
        fs::create_dir_all(root.join("specs/001-critical-en-base-text/results")).unwrap();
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
        write_phase(
            &root,
            "active",
            "2026-12-31T17:21:38+08:00",
            "2027-03-31T23:59:59+08:00",
        );
        root
    }

    fn write_phase(root: &Path, phase: &str, at: &str, expires: &str) {
        let body = json!({
            "schema": PHASE_SCHEMA,
            "phase": phase,
            "declared_at": at,
            "declared_by": "main-session",
            "approval": "test",
            "expires_at": expires,
            "lanes": LANE_VOLUMES.iter().map(|(id, _)| *id).collect::<Vec<_>>(),
            "history": [
                {"phase":"active","declared_at":"2026-12-23T00:00:00+08:00","approval":"ADR-0147/0149"},
                {"phase":phase,"declared_at":at,"approval":"test"}
            ]
        });
        fs::write(root.join(PHASE_PATH), serde_json::to_string_pretty(&body).unwrap()).unwrap();
    }

    fn event_args(scope: &str, created_at: &str) -> EventArgs {
        EventArgs {
            lane: "V1.2".into(),
            copy: "vol1_1929_dli".into(),
            message: "batch A".into(),
            session_id: "s1".into(),
            model: "m1".into(),
            created_at: created_at.into(),
            kind: "subagent".into(),
            role_type: Some("OCR1".into()),
            purpose: Some("round".into()),
            approval_ref: Some("ADR-0176".into()),
            approval_scope: Some(scope.into()),
            dispatched: Some(21),
            completed: Some(21),
            failed: Some(0),
            stalled_stopped: Some(0),
            concurrency_peak: Some(3),
            type_substitution: None,
            reconstructed: false,
            notes: Some("备注行".into()),
            violation_id: None,
            violation_paths: None,
            violation_state: None,
        }
    }

    fn append_event(root: &Path, args: EventArgs) -> Outcome {
        crate::lane::run(
            &LaneWhat::Log {
                command: LogCommand::Event { args },
            },
            root,
        )
        .unwrap()
    }

    #[test]
    fn phase_ledger_ok_and_standing_valid() {
        let root = fixture();
        let text = fs::read_to_string(root.join(PHASE_PATH)).unwrap();
        let ledger = parse_phase(&text).unwrap();
        assert_eq!(ledger.current_phase, "active");
        assert!(ledger.standing_valid(parse_iso8601_epoch("2026-12-30T12:00:00+08:00").unwrap()));
        assert!(!ledger.standing_valid(parse_iso8601_epoch("2027-04-01T00:00:00+08:00").unwrap()));
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn iso_epoch_math() {
        assert_eq!(parse_iso8601_epoch("1970-01-01T00:00:00Z"), Some(0));
        assert_eq!(
            parse_iso8601_epoch("2026-01-01T00:00:00+08:00"),
            parse_iso8601_epoch("2025-12-31T16:00:00Z")
        );
        assert_eq!(parse_iso8601_epoch("2026-13-01T00:00:00Z"), None);
        assert_eq!(parse_iso8601_epoch("bad"), None);
    }

    #[test]
    fn happy_path_subagent_event_and_render() {
        let root = fixture();
        let out = append_event(&root, event_args("standing", "2026-12-30T12:00:00+08:00"));
        assert!(out.is_ok(), "{:?}", out.errors);
        let checked = check(&root).unwrap();
        assert!(checked.is_ok(), "{:?}", checked.errors);
        assert_eq!(checked.data["lanes"]["V1.2"]["subagent_events"], 1);

        // render --check 通过
        let rc = crate::lane::run(
            &LaneWhat::Log {
                command: LogCommand::Render {
                    lane: "V1.2".into(),
                    check: true,
                },
            },
            &root,
        )
        .unwrap();
        assert!(rc.is_ok(), "{:?}", rc.errors);
        let md = fs::read_to_string(root.join(RESULTS_DIR).join("001-lane-V1.2").join("batch-log.md")).unwrap();
        assert!(md.contains("事件：`subagent`"));
        assert!(md.contains("备注行"));

        // 手改 md 必红
        fs::write(
            root.join(RESULTS_DIR).join("001-lane-V1.2").join("batch-log.md"),
            md.replace("备注行", "被手改"),
        )
        .unwrap();
        let tampered = check(&root).unwrap();
        assert!(tampered.errors.iter().any(|e| e.code == "E_SUBAGENT_RENDER"));
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn standing_outside_window_rejected_but_per_turn_allowed() {
        let root = fixture();
        append_event(&root, event_args("standing", "2027-04-01T00:00:00+08:00"));
        let checked = check(&root).unwrap();
        assert!(checked.errors.iter().any(|e| e.code == "E_SUBAGENT_APPROVAL"));

        let root2 = fixture();
        append_event(&root2, event_args("per_turn", "2027-04-01T00:00:00+08:00"));
        let checked2 = check(&root2).unwrap();
        assert!(checked2.is_ok(), "{:?}", checked2.errors);
        let _ = fs::remove_dir_all(&root);
        let _ = fs::remove_dir_all(&root2);
    }

    #[test]
    fn violation_open_fails_and_close_clears() {
        let root = fixture();
        let mut open = event_args("standing", "2026-12-30T12:00:00+08:00");
        open.kind = "violation".into();
        open.violation_id = Some("V-1".into());
        open.violation_paths = Some("zh/foo.md, en/bar.md".into());
        open.violation_state = Some("open".into());
        append_event(&root, open);
        let checked = check(&root).unwrap();
        assert!(checked.errors.iter().any(|e| e.code == "E_SUBAGENT_VIOLATION"));

        let mut closed = event_args("standing", "2026-12-31T12:00:00+08:00");
        closed.kind = "violation".into();
        closed.violation_id = Some("V-1".into());
        closed.violation_paths = Some("zh/foo.md".into());
        closed.violation_state = Some("closed".into());
        append_event(&root, closed);
        let checked = check(&root).unwrap();
        assert!(checked.is_ok(), "{:?}", checked.errors);
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn missing_or_bad_phase_fails() {
        let root = fixture();
        fs::remove_file(root.join(PHASE_PATH)).unwrap();
        let checked = check(&root).unwrap();
        assert!(checked.errors.iter().any(|e| e.code == "E_SUBAGENT_PHASE"));

        fs::write(root.join(PHASE_PATH), "{not json").unwrap();
        let checked = check(&root).unwrap();
        assert!(checked.errors.iter().any(|e| e.code == "E_SUBAGENT_PHASE"));

        // 非 active 时 standing 事件应报错（事件在 active 历史区间内但 phase 已 suspended 后？
        // 这里直接验证 phase 状态与 history 末条一致约束）
        write_phase(
            &root,
            "closed",
            "2026-12-31T17:21:38+08:00",
            "2027-03-31T23:59:59+08:00",
        );
        let checked = check(&root).unwrap();
        assert!(checked.is_ok(), "{:?}", checked.errors);
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn append_event_rejects_bad_fields() {
        let root = fixture();
        let mut bad = event_args("standing", "2026-12-30T12:00:00+08:00");
        bad.dispatched = Some(0);
        let err = crate::lane::run(
            &LaneWhat::Log {
                command: LogCommand::Event { args: bad },
            },
            &root,
        )
        .unwrap_err();
        assert!(err.message().contains("E_SUBAGENT_APPROVAL"));

        let mut unknown = event_args("standing", "2026-12-30T12:00:00+08:00");
        unknown.kind = "other".into();
        let err = crate::lane::run(
            &LaneWhat::Log {
                command: LogCommand::Event { args: unknown },
            },
            &root,
        )
        .unwrap_err();
        assert!(err.message().contains("E_SUBAGENT_EVENT"));
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn sha_helper_smoke() {
        assert_eq!(sha256_bytes(b"abc").len(), 64);
    }
}
