//! 术语／人名 TBX 跨项目双向同步（ADR-0177；specs/091-termbase-cross-project-sync）。
//!
//! 方向与语义：
//! * `pull`：读 SEP-CN（只读）两 TBX，与本地**按键三路合并**（基准＝清单 `entries` 逐键逻辑哈希），
//!   重渲染 `zh/shu-yu-biao.md`／`zh/ren-ming-biao.md`，并刷新 `baseline/termbase/sync.json`。
//! * `push`：把本地新增／修改的条目写入 SEP-CN 两 TBX 并重渲染其两 MD（默认干跑，`--apply` 才写）。
//! * `status`：报告清单漂移、上游漂移与待合并项。
//! * [`check`]（`thorndike check termbase-sync`）：清单逐件 sha256 与本地一致；上游缺源时跳过并告警。
//!
//! 合并规则（以键 `key` 为单位，`base` 为上次同步记录的上游逐键哈希）：
//! 两侧相同→保留；仅上游变→取上游；仅本地变→留本地；两侧都变且不同→冲突，保留本地并告警待人工裁定；
//! 仅上游有→上游新增（若基准存在且未变＝本地删除，保留上游并告警）；仅本地有→本地新增（基准存在且未变＝上游删除，删）。

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

use serde_json::{Map, Value, json};

use sep_core::termbase::render_text;
use sep_core::termbase::tbx::{self, Kind, Record};
use sha2::{Digest, Sha256};

use crate::outcome::{AppError, Outcome};
use crate::util::{sha256_file, write_atomic};

/// 同步清单相对路径（`baseline/termbase/sync.json`）。
pub const MANIFEST_PATH: &str = "baseline/termbase/sync.json";

const SCHEMA: &str = "thorndike-termbase-sync/1";
const DEFAULT_UPSTREAM: &str = "../SEP-CN";

struct KindSpec {
    name: &'static str,
    kind: Kind,
    tbx: &'static str,
    md: &'static str,
    tpl: &'static str,
}

const KINDS: [KindSpec; 2] = [
    KindSpec {
        name: "terms",
        kind: Kind::Terms,
        tbx: "baseline/termbase/terms.tbx",
        md: "zh/shu-yu-biao.md",
        tpl: "baseline/termbase/terms.tpl.md",
    },
    KindSpec {
        name: "persons",
        kind: Kind::Persons,
        tbx: "baseline/termbase/persons.tbx",
        md: "zh/ren-ming-biao.md",
        tpl: "baseline/termbase/persons.tpl.md",
    },
];

/// 随上游同步的附属件（整件复制，非 TBX／非渲染产物）。
const COPIED_ARTIFACTS: [&str; 8] = [
    "baseline/termbase/quotations.tbx",
    "baseline/termbase/terms.tpl.md",
    "baseline/termbase/persons.tpl.md",
    "baseline/termbase/audit.jsonl",
    "baseline/termbase/schema/terms.rng",
    "baseline/termbase/schema/persons.rng",
    "baseline/termbase/tbx-profile.md",
    "baseline/termbase/tbx-person-profile.md",
];

/// `thorndike termbase sync` 子命令。
#[derive(Debug, Clone, PartialEq, Eq, clap::Subcommand)]
pub enum SyncWhat {
    /// 从 SEP-CN 拉取：按键三路合并 → 写 TBX → 重渲染两 MD → 刷新同步清单
    Pull {
        /// SEP-CN 仓库路径（默认取清单 `upstream_repo`，再退 `../SEP-CN`）
        #[arg(long)]
        from: Option<String>,
        /// 只报告合并计划，不写盘
        #[arg(long)]
        dry_run: bool,
    },
    /// 把本地新增／修改的条目写入 SEP-CN（默认干跑，`--apply` 才写）
    Push {
        /// SEP-CN 仓库路径（默认同 pull）
        #[arg(long)]
        to: Option<String>,
        /// 实际写入 SEP-CN（TBX 与渲染 MD）
        #[arg(long)]
        apply: bool,
    },
    /// 报告清单漂移、上游漂移与待合并／待推送项
    Status {
        /// SEP-CN 仓库路径（默认同 pull）
        #[arg(long)]
        from: Option<String>,
    },
}

#[derive(Debug, Default)]
struct Manifest {
    upstream_repo: String,
    upstream_commit: String,
    synced_at: String,
    files: BTreeMap<String, Value>,
    entries: BTreeMap<String, BTreeMap<String, String>>,
}

struct MergePlan {
    merged: Vec<Record>,
    added: Vec<String>,
    updated: Vec<String>,
    removed: Vec<String>,
    conflicts: Vec<String>,
}

/// `thorndike termbase sync` 入口。
pub fn run(what: &SyncWhat, root: &Path) -> Result<Outcome, AppError> {
    match what {
        SyncWhat::Pull { from, dry_run } => pull(root, from.as_deref(), *dry_run),
        SyncWhat::Push { to, apply } => push(root, to.as_deref(), *apply),
        SyncWhat::Status { from } => status(root, from.as_deref()),
    }
}

/// 逐键逻辑哈希：按固定字段序做长度前缀编码后 SHA-256 取前 16 位十六进制。
///
/// 不含 `id`（由 key 派生）与 `order`（全局行序，合并时会重排），故跨序列化稳定。
fn entry_hash(r: &Record) -> String {
    let fields = [
        &r.quotation,
        &r.former_id,
        &r.source,
        &r.target,
        &r.source_lang,
        &r.field,
        &r.definition,
        &r.relation,
        &r.source_ref,
        &r.context,
        &r.grammar,
        &r.crossref,
        &r.status,
        &r.date,
        &r.owner,
        &r.view,
        &r.section,
        &r.first,
        &r.alias,
        &r.nationality,
        &r.life,
    ];
    let mut h = Sha256::new();
    for f in fields {
        h.update(format!("{}:{}\n", f.len(), f).as_bytes());
    }
    sep_core::hex_lower(h.finalize())[..16].to_string()
}

fn infer_section(key: &str) -> String {
    for ch in key.chars() {
        let up = ch.to_ascii_uppercase();
        if up.is_ascii_uppercase() {
            return up.to_string();
        }
    }
    "#".to_string()
}

/// UTC 时间戳（`YYYY-MM-DDTHH:MM:SSZ`）。
fn utc_now() -> String {
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0) as i64;
    let days = secs.div_euclid(86_400);
    let rem = secs.rem_euclid(86_400);
    let (y, m, d) = civil_from_days(days);
    format!(
        "{y:04}-{m:02}-{d:02}T{:02}:{:02}:{:02}Z",
        rem / 3600,
        (rem % 3600) / 60,
        rem % 60
    )
}

/// 自 1970-01-01 起的天数 → 公历日期（Howard Hinnant 算法）。
fn civil_from_days(z: i64) -> (i64, u32, u32) {
    let z = z + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = if m <= 2 { y + 1 } else { y };
    (y, m as u32, d as u32)
}

fn git_head(repo: &Path) -> Option<String> {
    let out = Command::new("git")
        .arg("-C")
        .arg(repo)
        .args(["rev-parse", "HEAD"])
        .output()
        .ok()?;
    if !out.status.success() {
        return None;
    }
    let text = String::from_utf8_lossy(&out.stdout).trim().to_string();
    if text.is_empty() { None } else { Some(text) }
}

fn parse_tbx(path: &Path) -> Result<tbx::ParsedTbx, AppError> {
    tbx::parse(path).map_err(|e| AppError::Data(format!("解析 TBX 失败 {}：{e}", path.display())))
}

fn load_manifest(root: &Path) -> Result<Option<Manifest>, AppError> {
    let path = root.join(MANIFEST_PATH);
    if !path.is_file() {
        return Ok(None);
    }
    let text =
        fs::read_to_string(&path).map_err(|e| AppError::Data(format!("读同步清单失败 {}：{e}", path.display())))?;
    let v: Value = serde_json::from_str(&text).map_err(|e| AppError::Data(format!("同步清单不是合法 JSON：{e}")))?;
    let schema = v.get("schema").and_then(Value::as_str).unwrap_or("");
    if schema != SCHEMA {
        return Err(AppError::Data(format!(
            "同步清单 schema 不符：期望 {SCHEMA}，实得 {schema}"
        )));
    }
    let mut files = BTreeMap::new();
    if let Some(obj) = v.get("files").and_then(Value::as_object) {
        for (k, val) in obj {
            files.insert(k.clone(), val.clone());
        }
    }
    let mut entries = BTreeMap::new();
    if let Some(obj) = v.get("entries").and_then(Value::as_object) {
        for (kind, val) in obj {
            let mut m = BTreeMap::new();
            if let Some(o) = val.as_object() {
                for (k, h) in o {
                    if let Some(s) = h.as_str() {
                        m.insert(k.clone(), s.to_string());
                    }
                }
            }
            entries.insert(kind.clone(), m);
        }
    }
    Ok(Some(Manifest {
        upstream_repo: v.get("upstream_repo").and_then(Value::as_str).unwrap_or("").to_string(),
        upstream_commit: v
            .get("upstream_commit")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_string(),
        synced_at: v.get("synced_at").and_then(Value::as_str).unwrap_or("").to_string(),
        files,
        entries,
    }))
}

fn save_manifest(root: &Path, m: &Manifest) -> Result<(), AppError> {
    let mut files = Map::new();
    for (k, v) in &m.files {
        files.insert(k.clone(), v.clone());
    }
    let mut entries = Map::new();
    for (kind, map) in &m.entries {
        let mut o = Map::new();
        for (k, h) in map {
            o.insert(k.clone(), json!(h));
        }
        entries.insert(kind.clone(), Value::Object(o));
    }
    let doc = json!({
        "schema": SCHEMA,
        "upstream_repo": m.upstream_repo,
        "upstream_commit": m.upstream_commit,
        "synced_at": m.synced_at,
        "files": Value::Object(files),
        "entries": Value::Object(entries),
    });
    let text = serde_json::to_string_pretty(&doc).map_err(|e| AppError::Data(format!("同步清单序列化失败：{e}")))?;
    write_atomic(&root.join(MANIFEST_PATH), format!("{text}\n").as_bytes())
        .map_err(|e| AppError::Data(format!("写同步清单失败：{e}")))
}

fn resolve_upstream(root: &Path, arg: Option<&str>, manifest: Option<&Manifest>) -> Result<PathBuf, AppError> {
    let candidate = if let Some(a) = arg {
        PathBuf::from(a)
    } else if let Some(m) = manifest.filter(|m| !m.upstream_repo.is_empty()) {
        PathBuf::from(&m.upstream_repo)
    } else {
        root.join(DEFAULT_UPSTREAM)
    };
    if !candidate.is_dir() {
        return Err(AppError::Missing(format!(
            "上游 SEP-CN 仓库不存在：{}（可用 --from／--to 指定）",
            candidate.display()
        )));
    }
    Ok(candidate)
}

fn manifest_files(root: &Path, plans: &[(&KindSpec, MergePlan)]) -> BTreeMap<String, Value> {
    let mut files = BTreeMap::new();
    for (spec, plan) in plans {
        if let Ok((sha, _)) = sha256_file(&root.join(spec.tbx)) {
            files.insert(
                spec.tbx.to_string(),
                json!({"sha256": sha, "entries": plan.merged.len()}),
            );
        }
        if let Ok((sha, _)) = sha256_file(&root.join(spec.md)) {
            files.insert(spec.md.to_string(), json!({"sha256": sha}));
        }
    }
    for rel in COPIED_ARTIFACTS {
        if let Ok((sha, _)) = sha256_file(&root.join(rel)) {
            files.insert(rel.to_string(), json!({"sha256": sha}));
        }
    }
    files
}

fn merge_plan(_kind: Kind, ours: &[Record], theirs: &[Record], base: &BTreeMap<String, String>) -> MergePlan {
    let omap: BTreeMap<&str, &Record> = ours.iter().map(|r| (r.key.as_str(), r)).collect();
    let tmap: BTreeMap<&str, &Record> = theirs.iter().map(|r| (r.key.as_str(), r)).collect();
    let mut keys: BTreeSet<String> = BTreeSet::new();
    keys.extend(omap.keys().map(|s| s.to_string()));
    keys.extend(tmap.keys().map(|s| s.to_string()));
    keys.extend(base.keys().cloned());

    let mut plan = MergePlan {
        merged: Vec::new(),
        added: Vec::new(),
        updated: Vec::new(),
        removed: Vec::new(),
        conflicts: Vec::new(),
    };
    let mut local_only: Vec<Record> = Vec::new();
    for key in keys {
        let o = omap.get(key.as_str()).copied();
        let t = tmap.get(key.as_str()).copied();
        let b = base.get(&key);
        let oh = o.map(entry_hash);
        let th = t.map(entry_hash);
        let unchanged_from_base = |h: &Option<String>| b.is_some_and(|bh| h.as_deref() == Some(bh.as_str()));
        match (o, t) {
            (Some(o), Some(t)) => {
                if oh == th {
                    plan.merged.push(t.clone());
                } else if unchanged_from_base(&oh) {
                    plan.updated.push(key.clone());
                    plan.merged.push(t.clone());
                } else if unchanged_from_base(&th) {
                    plan.merged.push(o.clone());
                } else if b.is_none() {
                    // 无基准（首次同步且未播种）：上游为准
                    plan.updated.push(key.clone());
                    plan.merged.push(t.clone());
                } else {
                    plan.conflicts.push(key.clone());
                    plan.merged.push(o.clone());
                }
            }
            (Some(o), None) => {
                if unchanged_from_base(&oh) {
                    // 上游已删（并键／改键），本地未动 → 删除
                    plan.removed.push(key.clone());
                } else {
                    // 本地新增，或本地改过而上游已删 → 保留本地
                    local_only.push(o.clone());
                }
            }
            (None, Some(t)) => {
                if unchanged_from_base(&th) {
                    // 本地删除而上游未动 → 保留上游并告警
                    plan.conflicts.push(key.clone());
                    plan.merged.push(t.clone());
                } else {
                    plan.added.push(key.clone());
                    plan.merged.push(t.clone());
                }
            }
            (None, None) => {}
        }
    }
    // 本地独有条目：分配不与上游冲突的行序（接在最大 order 之后）
    if !local_only.is_empty() {
        let base_order = plan.merged.iter().map(|r| r.order).max().unwrap_or(0) + 1;
        for (i, mut r) in local_only.into_iter().enumerate() {
            r.order = base_order + i;
            plan.merged.push(r);
        }
    }
    // 与上游序列化同序（section 字节序 → order → id）
    plan.merged.sort_by(|a, b| {
        a.section
            .as_bytes()
            .cmp(b.section.as_bytes())
            .then(a.order.cmp(&b.order))
            .then(a.id.cmp(&b.id))
    });
    plan
}

fn pull(root: &Path, from: Option<&str>, dry_run: bool) -> Result<Outcome, AppError> {
    let manifest = load_manifest(root)?;
    let upstream = resolve_upstream(root, from, manifest.as_ref())?;
    let seeded = manifest.is_none();
    let mut outcome = Outcome::new(json!({}));
    let mut plans: Vec<(&KindSpec, MergePlan)> = Vec::new();
    for spec in &KINDS {
        let local = parse_tbx(&root.join(spec.tbx))?;
        let theirs = parse_tbx(&upstream.join(spec.tbx))?;
        let base: BTreeMap<String, String> = if seeded {
            // 首次同步：以本地当前 TBX 为基准（即上次快照），使上游新增／删除可判定
            local.records.iter().map(|r| (r.key.clone(), entry_hash(r))).collect()
        } else {
            manifest
                .as_ref()
                .and_then(|m| m.entries.get(spec.name))
                .cloned()
                .unwrap_or_default()
        };
        let plan = merge_plan(spec.kind, &local.records, &theirs.records, &base);
        let errors = tbx::validate(&plan.merged, spec.kind);
        if !errors.is_empty() {
            return Err(AppError::Data(format!(
                "合并结果校验失败（{}）：{}",
                spec.name,
                errors.join("；")
            )));
        }
        for key in &plan.conflicts {
            outcome.warn(
                "W_TB_SYNC_CONFLICT",
                format!("{}: {key} 两侧均有改动，保留本地，待人工裁定", spec.name),
            );
        }
        plans.push((spec, plan));
    }

    let mut data = Map::new();
    for (spec, plan) in &plans {
        data.insert(
            spec.name.to_string(),
            json!({
                "entries": plan.merged.len(),
                "added": plan.added.len(),
                "updated": plan.updated.len(),
                "removed": plan.removed.len(),
                "conflicts": plan.conflicts.len(),
                "added_keys": plan.added,
                "updated_keys": plan.updated,
                "removed_keys": plan.removed,
                "conflict_keys": plan.conflicts,
            }),
        );
    }
    data.insert("dry_run".to_string(), json!(dry_run));
    data.insert("seeded_base".to_string(), json!(seeded));
    if dry_run {
        outcome.data = Value::Object(data);
        return Ok(outcome);
    }

    // 附属件整件复制（含两模板）
    for rel in COPIED_ARTIFACTS {
        let src = upstream.join(rel);
        match fs::read(&src) {
            Ok(bytes) => {
                write_atomic(&root.join(rel), &bytes).map_err(|e| AppError::Data(format!("写 {rel} 失败：{e}")))?;
            }
            Err(e) => outcome.warn("W_TB_SYNC_ARTIFACT_MISSING", format!("上游缺少 {rel}（{e}），跳过")),
        }
    }
    // 写 TBX 并重渲染两 MD
    for (spec, plan) in &plans {
        let text = tbx::serialize(spec.kind, &plan.merged, &tbx::counts(&plan.merged));
        write_atomic(&root.join(spec.tbx), text.as_bytes())
            .map_err(|e| AppError::Data(format!("写 {} 失败：{e}", spec.tbx)))?;
        let template = fs::read_to_string(root.join(spec.tpl))
            .map_err(|e| AppError::Data(format!("读模板 {} 失败：{e}", spec.tpl)))?;
        let md = render_text(spec.kind, &plan.merged, &template).map_err(AppError::Data)?;
        write_atomic(&root.join(spec.md), md.as_bytes())
            .map_err(|e| AppError::Data(format!("写 {} 失败：{e}", spec.md)))?;
    }
    // 刷新清单
    let mut entries = BTreeMap::new();
    for (spec, plan) in &plans {
        entries.insert(
            spec.name.to_string(),
            plan.merged.iter().map(|r| (r.key.clone(), entry_hash(r))).collect(),
        );
    }
    let m = Manifest {
        upstream_repo: upstream.display().to_string(),
        upstream_commit: git_head(&upstream).unwrap_or_default(),
        synced_at: utc_now(),
        files: manifest_files(root, &plans),
        entries,
    };
    save_manifest(root, &m)?;
    outcome.data = Value::Object(data);
    Ok(outcome)
}

fn push(root: &Path, to: Option<&str>, apply: bool) -> Result<Outcome, AppError> {
    let manifest = load_manifest(root)?;
    let upstream = resolve_upstream(root, to, manifest.as_ref())?;
    let mut outcome = Outcome::new(json!({}));
    let mut data = Map::new();
    let mut pushed: BTreeMap<String, Vec<(String, String)>> = BTreeMap::new();

    for spec in &KINDS {
        let local = parse_tbx(&root.join(spec.tbx))?;
        let theirs = parse_tbx(&upstream.join(spec.tbx))?;
        let lmap: BTreeMap<&str, &Record> = local.records.iter().map(|r| (r.key.as_str(), r)).collect();
        let tmap: BTreeMap<&str, &Record> = theirs.records.iter().map(|r| (r.key.as_str(), r)).collect();
        let adds: Vec<&str> = lmap.keys().filter(|k| !tmap.contains_key(*k)).copied().collect();
        let updates: Vec<&str> = lmap
            .iter()
            .filter(|(k, r)| tmap.get(*k).is_some_and(|t| entry_hash(t) != entry_hash(r)))
            .map(|(k, _)| *k)
            .collect();
        let upstream_only: Vec<&str> = tmap.keys().filter(|k| !lmap.contains_key(*k)).copied().collect();
        for k in &upstream_only {
            outcome.warn(
                "W_TB_SYNC_LOCAL_ABSENT",
                format!("{}: 上游有而本地无（{k}），推送不删除", spec.name),
            );
        }

        if apply && (!adds.is_empty() || !updates.is_empty()) {
            let mut records = theirs.records.clone();
            for k in &updates {
                if let Some(idx) = records.iter().position(|r| r.key == *k) {
                    let mut r = lmap[*k].clone();
                    r.order = records[idx].order;
                    r.id = records[idx].id.clone();
                    records[idx] = r;
                }
            }
            let base_order = records.iter().map(|r| r.order).max().unwrap_or(0) + 1;
            for (i, k) in adds.iter().enumerate() {
                let mut r = lmap[*k].clone();
                r.order = base_order + i;
                if r.section.is_empty() {
                    r.section = infer_section(k);
                }
                r.id = tbx::id_for(spec.kind, k);
                records.push(r);
            }
            let errors = tbx::validate(&records, spec.kind);
            if !errors.is_empty() {
                return Err(AppError::Data(format!(
                    "推送结果校验失败（{}）：{}",
                    spec.name,
                    errors.join("；")
                )));
            }
            let text = tbx::serialize(spec.kind, &records, &tbx::counts(&records));
            write_atomic(&upstream.join(spec.tbx), text.as_bytes())
                .map_err(|e| AppError::Data(format!("写上游 {} 失败：{e}", spec.tbx)))?;
            let template = fs::read_to_string(upstream.join(spec.tpl))
                .map_err(|e| AppError::Data(format!("读上游模板 {} 失败：{e}", spec.tpl)))?;
            let md = render_text(spec.kind, &records, &template).map_err(AppError::Data)?;
            write_atomic(&upstream.join(spec.md), md.as_bytes())
                .map_err(|e| AppError::Data(format!("写上游 {} 失败：{e}", spec.md)))?;
        }

        let mut list = Vec::new();
        for k in adds.iter().chain(updates.iter()) {
            list.push(((*k).to_string(), entry_hash(lmap[*k])));
        }
        pushed.insert(spec.name.to_string(), list);
        data.insert(
            spec.name.to_string(),
            json!({
                "add": adds,
                "update": updates,
                "upstream_only": upstream_only,
            }),
        );
    }

    if apply {
        let mut m = manifest.unwrap_or_default();
        if m.upstream_repo.is_empty() {
            m.upstream_repo = upstream.display().to_string();
        }
        m.upstream_commit = git_head(&upstream).unwrap_or_else(|| m.upstream_commit.clone());
        m.synced_at = utc_now();
        for (kind, list) in &pushed {
            let e = m.entries.entry(kind.clone()).or_default();
            for (k, h) in list {
                e.insert(k.clone(), h.clone());
            }
        }
        // 本地文件未变，按当前本地状态刷新逐件 sha256（保持清单与磁盘一致）
        let mut plans: Vec<(&KindSpec, MergePlan)> = Vec::new();
        for spec in &KINDS {
            let local = parse_tbx(&root.join(spec.tbx))?;
            let theirs = parse_tbx(&upstream.join(spec.tbx))?;
            let base = m.entries.get(spec.name).cloned().unwrap_or_default();
            plans.push((spec, merge_plan(spec.kind, &local.records, &theirs.records, &base)));
        }
        m.files = manifest_files(root, &plans);
        save_manifest(root, &m)?;
    }
    data.insert("apply".to_string(), json!(apply));
    outcome.data = Value::Object(data);
    Ok(outcome)
}

fn status(root: &Path, from: Option<&str>) -> Result<Outcome, AppError> {
    let manifest = load_manifest(root)?;
    let mut outcome = Outcome::new(json!({}));
    let mut data = Map::new();
    match &manifest {
        None => {
            data.insert("manifest".to_string(), json!(false));
            outcome.warn(
                "W_TB_SYNC_NO_MANIFEST",
                "尚无 baseline/termbase/sync.json：先跑 thorndike termbase sync pull",
            );
        }
        Some(m) => {
            data.insert("manifest".to_string(), json!(true));
            data.insert("upstream_repo".to_string(), json!(m.upstream_repo));
            data.insert("upstream_commit".to_string(), json!(m.upstream_commit));
            data.insert("synced_at".to_string(), json!(m.synced_at));
            let mut drift = Vec::new();
            for (rel, meta) in &m.files {
                let want = meta.get("sha256").and_then(Value::as_str).unwrap_or("");
                match sha256_file(&root.join(rel)) {
                    Ok((sha, _)) if sha == want => {}
                    Ok((sha, _)) => drift.push(json!({"path": rel, "expected": want, "actual": sha})),
                    Err(e) => drift.push(json!({"path": rel, "error": e.to_string()})),
                }
            }
            data.insert("local_drift".to_string(), json!(drift));
        }
    }

    match resolve_upstream(root, from, manifest.as_ref()) {
        Err(_) => {
            outcome.warn("W_TB_SYNC_UPSTREAM_MISSING", "上游 SEP-CN 仓库不在场，跳过上游比对");
        }
        Ok(upstream) => {
            data.insert(
                "upstream_head".to_string(),
                json!(git_head(&upstream).unwrap_or_default()),
            );
            for spec in &KINDS {
                let local = parse_tbx(&root.join(spec.tbx))?;
                let theirs = parse_tbx(&upstream.join(spec.tbx))?;
                let lmap: BTreeMap<&str, &Record> = local.records.iter().map(|r| (r.key.as_str(), r)).collect();
                let tmap: BTreeMap<&str, &Record> = theirs.records.iter().map(|r| (r.key.as_str(), r)).collect();
                let base = manifest
                    .as_ref()
                    .and_then(|m| m.entries.get(spec.name))
                    .cloned()
                    .unwrap_or_default();
                let plan = merge_plan(spec.kind, &local.records, &theirs.records, &base);
                let push_add = lmap.keys().filter(|k| !tmap.contains_key(*k)).count();
                let push_update = lmap
                    .iter()
                    .filter(|(k, r)| tmap.get(*k).is_some_and(|t| entry_hash(t) != entry_hash(r)))
                    .count();
                data.insert(
                    spec.name.to_string(),
                    json!({
                        "local": local.records.len(),
                        "upstream": theirs.records.len(),
                        "pull": {
                            "added": plan.added.len(),
                            "updated": plan.updated.len(),
                            "removed": plan.removed.len(),
                            "conflicts": plan.conflicts.len(),
                        },
                        "push": {"add": push_add, "update": push_update},
                    }),
                );
            }
        }
    }
    outcome.data = Value::Object(data);
    Ok(outcome)
}

/// `thorndike check termbase-sync` 门禁：同步清单存在、逐件 sha256 与本地一致；
/// 上游缺源时跳过并告警，上游 HEAD 前移时告警（不阻断）。
pub fn check(root: &Path) -> Result<Outcome, AppError> {
    let mut outcome = Outcome::new(json!({}));
    let Some(m) = load_manifest(root)? else {
        outcome.err(
            "E_TB_SYNC_MANIFEST",
            "缺少 baseline/termbase/sync.json：先跑 thorndike termbase sync pull",
        );
        return Ok(outcome);
    };
    let mut files_checked = 0usize;
    for (rel, meta) in &m.files {
        let want = meta.get("sha256").and_then(Value::as_str).unwrap_or("");
        match sha256_file(&root.join(rel)) {
            Ok((sha, _)) if sha == want => files_checked += 1,
            Ok((sha, _)) => outcome.err(
                "E_TB_SYNC_DRIFT",
                format!("{rel} 与同步清单不一致（期望 {want}，实得 {sha}）：先跑 thorndike termbase sync pull"),
            ),
            Err(e) => outcome.err("E_TB_SYNC_DRIFT", format!("{rel} 不可读：{e}")),
        }
    }
    let upstream = PathBuf::from(&m.upstream_repo);
    if upstream.is_dir() {
        if let Some(head) = git_head(&upstream)
            && !m.upstream_commit.is_empty()
            && head != m.upstream_commit
        {
            outcome.warn(
                "W_TB_SYNC_UPSTREAM_AHEAD",
                format!(
                    "上游 SEP-CN HEAD 已前移（{head} ≠ 清单 {}），可跑 thorndike termbase sync pull 合并",
                    m.upstream_commit
                ),
            );
        }
    } else {
        outcome.warn(
            "W_TB_SYNC_UPSTREAM_MISSING",
            format!("上游 SEP-CN 不在场（{}），跳过漂移比对", upstream.display()),
        );
    }
    outcome.data = json!({
        "files_checked": files_checked,
        "files_total": m.files.len(),
        "upstream_commit": m.upstream_commit,
        "synced_at": m.synced_at,
    });
    Ok(outcome)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};

    fn rec(key: &str, target: &str, section: &str, order: usize) -> Record {
        let mut r = Record::base(Kind::Terms, key, "", target);
        r.section = section.to_string();
        r.order = order;
        r.date = "2026-12-31".to_string();
        r.source_ref = "ADR".to_string();
        r
    }

    #[test]
    fn entry_hash_ignores_order_and_id() {
        let a = rec("alpha", "甲", "A", 1);
        let mut b = a.clone();
        b.order = 99;
        b.id = "t-deadbeef".to_string();
        assert_eq!(entry_hash(&a), entry_hash(&b));
        let c = rec("alpha", "乙", "A", 1);
        assert_ne!(entry_hash(&a), entry_hash(&c));
    }

    #[test]
    fn merge_takes_upstream_when_local_unchanged() {
        let base = rec("alpha", "旧", "A", 0);
        let ours = vec![base.clone()];
        let mut theirs = base.clone();
        theirs.target = "新".to_string();
        let base_map: BTreeMap<String, String> = [("alpha".to_string(), entry_hash(&base))].into_iter().collect();
        let plan = merge_plan(Kind::Terms, &ours, &[theirs.clone()], &base_map);
        assert_eq!(plan.updated, vec!["alpha".to_string()]);
        assert_eq!(plan.merged[0].target, "新");
        assert!(plan.conflicts.is_empty());
    }

    #[test]
    fn merge_keeps_local_when_only_local_changed() {
        let base = rec("alpha", "旧", "A", 0);
        let mut ours = base.clone();
        ours.target = "本地新".to_string();
        let base_map: BTreeMap<String, String> = [("alpha".to_string(), entry_hash(&base))].into_iter().collect();
        let plan = merge_plan(Kind::Terms, &[ours], &[base], &base_map);
        assert_eq!(plan.merged[0].target, "本地新");
        assert!(plan.updated.is_empty() && plan.conflicts.is_empty());
    }

    #[test]
    fn merge_conflict_keeps_local_and_reports() {
        let base = rec("alpha", "旧", "A", 0);
        let mut ours = base.clone();
        ours.target = "本地".to_string();
        let mut theirs = base.clone();
        theirs.target = "上游".to_string();
        let base_map: BTreeMap<String, String> = [("alpha".to_string(), entry_hash(&base))].into_iter().collect();
        let plan = merge_plan(Kind::Terms, &[ours], &[theirs], &base_map);
        assert_eq!(plan.conflicts, vec!["alpha".to_string()]);
        assert_eq!(plan.merged[0].target, "本地");
    }

    #[test]
    fn merge_adds_and_removes_by_base() {
        let base = rec("gone", "旧", "G", 0);
        let added = rec("beta", "贝塔", "B", 1);
        let base_map: BTreeMap<String, String> = [("gone".to_string(), entry_hash(&base))].into_iter().collect();
        let plan = merge_plan(
            Kind::Terms,
            std::slice::from_ref(&base),
            std::slice::from_ref(&added),
            &base_map,
        );
        assert_eq!(plan.removed, vec!["gone".to_string()]);
        assert_eq!(plan.added, vec!["beta".to_string()]);
        assert_eq!(plan.merged.len(), 1);
    }

    #[test]
    fn merge_keeps_local_only_addition() {
        let base = rec("alpha", "旧", "A", 0);
        let mut ours = base.clone();
        ours.target = "旧".to_string();
        let local_new = rec("mine", "我的", "M", 5);
        let base_map: BTreeMap<String, String> = [("alpha".to_string(), entry_hash(&base))].into_iter().collect();
        let plan = merge_plan(Kind::Terms, &[ours, local_new], &[base], &base_map);
        assert!(plan.merged.iter().any(|r| r.key == "mine"));
        assert!(plan.conflicts.is_empty());
    }

    #[test]
    fn utc_now_shape_is_iso() {
        let s = utc_now();
        assert_eq!(s.len(), 20, "{s}");
        assert!(s.ends_with('Z'));
        assert_eq!(&s[4..5], "-");
        assert_eq!(&s[10..11], "T");
    }

    #[test]
    fn civil_epoch_and_known_dates() {
        assert_eq!(civil_from_days(0), (1970, 1, 1));
        assert_eq!(civil_from_days(19_000), (2022, 1, 8));
    }

    #[test]
    fn infer_section_picks_first_ascii_letter() {
        assert_eq!(infer_section("Aristotle"), "A");
        assert_eq!(infer_section("caloric theory"), "C");
        assert_eq!(infer_section("阿威罗伊"), "#");
    }

    #[test]
    fn manifest_roundtrip_and_schema_check() {
        let dir = std::env::temp_dir().join(format!("thorndike-tb-sync-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        assert!(load_manifest(&dir).unwrap().is_none());
        let m = Manifest {
            upstream_repo: "C:/sep".to_string(),
            upstream_commit: "abc".to_string(),
            synced_at: "2026-12-31T00:00:00Z".to_string(),
            files: [("a.tbx".to_string(), json!({"sha256": "00", "entries": 1}))]
                .into_iter()
                .collect(),
            entries: [(
                "terms".to_string(),
                [("k".to_string(), "0123456789abcdef".to_string())]
                    .into_iter()
                    .collect(),
            )]
            .into_iter()
            .collect(),
        };
        save_manifest(&dir, &m).unwrap();
        let back = load_manifest(&dir).unwrap().unwrap();
        assert_eq!(back.upstream_commit, "abc");
        assert_eq!(back.entries["terms"]["k"], "0123456789abcdef");
        fs::write(dir.join(MANIFEST_PATH), "{\"schema\":\"other\"}").unwrap();
        assert!(load_manifest(&dir).is_err());
        let _ = fs::remove_dir_all(&dir);
    }

    // ---- 覆盖率补测（2027-01-01）：pull／push／status／check 与清单边界 ----

    fn prec(key: &str, source: &str, target: &str, section: &str, order: usize) -> Record {
        let mut r = Record::base(Kind::Persons, key, source, target);
        r.section = section.to_string();
        r.order = order;
        r.date = "2026-12-31".to_string();
        r.source_ref = "ADR".to_string();
        r.field = "人名".to_string();
        r.definition = "人名条目".to_string();
        r
    }

    struct SyncFixture {
        base: PathBuf,
        root: PathBuf,
        upstream: PathBuf,
    }

    impl SyncFixture {
        fn new(tag: &str) -> Self {
            static SEQ: AtomicUsize = AtomicUsize::new(0);
            let seq = SEQ.fetch_add(1, Ordering::Relaxed);
            let base = std::env::temp_dir().join(format!("thorndike-tb-sync-{tag}-{}-{seq}", std::process::id()));
            let _ = fs::remove_dir_all(&base);
            let root = base.join("root");
            let upstream = base.join("upstream");
            for side in [&root, &upstream] {
                fs::create_dir_all(side.join("baseline/termbase")).unwrap();
                fs::create_dir_all(side.join("zh")).unwrap();
                let tpl = "## A\n\n## B\n\n## G\n\n## I\n";
                fs::write(side.join("baseline/termbase/terms.tpl.md"), tpl).unwrap();
                fs::write(side.join("baseline/termbase/persons.tpl.md"), tpl).unwrap();
            }
            let f = Self { base, root, upstream };
            f.write_side(&f.root, Kind::Terms, &[]);
            f.write_side(&f.root, Kind::Persons, &[]);
            f.write_side(&f.upstream, Kind::Terms, &[]);
            f.write_side(&f.upstream, Kind::Persons, &[]);
            f
        }

        fn write_side(&self, side: &Path, kind: Kind, records: &[Record]) {
            let rel = match kind {
                Kind::Terms => "baseline/termbase/terms.tbx",
                Kind::Persons => "baseline/termbase/persons.tbx",
                Kind::Quotations => unreachable!(),
            };
            let text = tbx::serialize(kind, records, &tbx::counts(records));
            fs::write(side.join(rel), text).unwrap();
        }

        fn write_local(&self, kind: Kind, records: &[Record]) {
            self.write_side(&self.root, kind, records);
        }

        fn write_upstream(&self, kind: Kind, records: &[Record]) {
            self.write_side(&self.upstream, kind, records);
        }

        fn upstream_str(&self) -> String {
            self.upstream.display().to_string()
        }
    }

    impl Drop for SyncFixture {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.base);
        }
    }

    #[test]
    fn merge_covers_remaining_branches() {
        let base = rec("alpha", "旧", "A", 0);
        let base_map: BTreeMap<String, String> = [("alpha".to_string(), entry_hash(&base))].into_iter().collect();

        // 两侧相同 → 原样保留
        let plan = merge_plan(
            Kind::Terms,
            std::slice::from_ref(&base),
            std::slice::from_ref(&base),
            &base_map,
        );
        assert_eq!(plan.merged.len(), 1);
        assert!(
            plan.added.is_empty() && plan.updated.is_empty() && plan.removed.is_empty() && plan.conflicts.is_empty()
        );

        // 本地删、上游未动 → 保留上游并告警冲突
        let plan = merge_plan(Kind::Terms, &[], std::slice::from_ref(&base), &base_map);
        assert_eq!(plan.conflicts, vec!["alpha".to_string()]);
        assert_eq!(plan.merged[0].target, "旧");

        // 上游删、本地改过 → 保留本地并分配尾序
        let mut ours = base.clone();
        ours.target = "本地改".to_string();
        let plan = merge_plan(Kind::Terms, &[ours], &[], &base_map);
        assert!(plan.removed.is_empty());
        assert_eq!(plan.merged.len(), 1);
        assert_eq!(plan.merged[0].order, 1);
        assert_eq!(plan.merged[0].target, "本地改");

        // 仅上游新增（无基准）→ added
        let fresh = rec("fresh", "新", "F", 2);
        let plan = merge_plan(Kind::Terms, &[], std::slice::from_ref(&fresh), &BTreeMap::new());
        assert_eq!(plan.added, vec!["fresh".to_string()]);

        // 两侧都改且无基准 → 上游为准并记 updated
        let mut t = base.clone();
        t.target = "上游新".to_string();
        let mut o = base.clone();
        o.target = "本地新".to_string();
        let plan = merge_plan(Kind::Terms, &[o], &[t], &BTreeMap::new());
        assert_eq!(plan.updated, vec!["alpha".to_string()]);
        assert_eq!(plan.merged[0].target, "上游新");

        // 本地独有新增（无基准）→ 保留并接在最大 order 之后
        let extra = rec("extra", "额外", "A", 0);
        let plan = merge_plan(
            Kind::Terms,
            &[base.clone(), extra],
            std::slice::from_ref(&base),
            &BTreeMap::new(),
        );
        assert!(plan.merged.iter().any(|r| r.key == "extra" && r.order == 1));
    }

    #[test]
    fn pull_dry_run_then_apply_seeds_base_and_renders() {
        let f = SyncFixture::new("pull");
        let alpha = rec("alpha", "旧", "A", 0);
        let local_p = prec("Aristotle", "Aristotle", "亚里士多德", "A", 0);
        f.write_local(Kind::Terms, std::slice::from_ref(&alpha));
        f.write_local(Kind::Persons, std::slice::from_ref(&local_p));
        let mut alpha_new = alpha.clone();
        alpha_new.target = "新".to_string();
        let beta = rec("beta", "贝塔", "B", 1);
        f.write_upstream(Kind::Terms, &[alpha_new.clone(), beta.clone()]);
        f.write_upstream(Kind::Persons, std::slice::from_ref(&local_p));
        fs::write(f.upstream.join("baseline/termbase/audit.jsonl"), "{\"ok\":true}\n").unwrap();

        let out = pull(&f.root, Some(&f.upstream_str()), true).unwrap();
        assert_eq!(out.data["dry_run"], json!(true));
        assert_eq!(out.data["seeded_base"], json!(true));
        assert_eq!(out.data["terms"]["added"], json!(1));
        assert_eq!(out.data["terms"]["updated"], json!(1));
        assert_eq!(out.data["terms"]["removed"], json!(0));
        assert_eq!(out.data["terms"]["conflicts"], json!(0));
        assert_eq!(out.data["persons"]["entries"], json!(1));
        assert!(load_manifest(&f.root).unwrap().is_none());
        let local_after = parse_tbx(&f.root.join("baseline/termbase/terms.tbx")).unwrap();
        assert_eq!(local_after.records.len(), 1);
        assert_eq!(local_after.records[0].target, "旧");

        let out = pull(&f.root, Some(&f.upstream_str()), false).unwrap();
        assert_eq!(out.data["dry_run"], json!(false));
        assert_eq!(out.data["seeded_base"], json!(true));
        assert!(out.warnings.iter().any(|w| w.code == "W_TB_SYNC_ARTIFACT_MISSING"));
        let merged = parse_tbx(&f.root.join("baseline/termbase/terms.tbx")).unwrap();
        let keys: Vec<&str> = merged.records.iter().map(|r| r.key.as_str()).collect();
        assert_eq!(keys, vec!["alpha", "beta"]);
        assert_eq!(merged.records[0].target, "新");
        let md = fs::read_to_string(f.root.join("zh/shu-yu-biao.md")).unwrap();
        assert!(md.contains("| alpha |") && md.contains("| beta |"), "{md}");
        assert!(f.root.join("baseline/termbase/audit.jsonl").is_file());
        let m = load_manifest(&f.root).unwrap().unwrap();
        assert_eq!(m.upstream_repo, f.upstream_str());
        assert_eq!(m.entries["terms"].len(), 2);
        assert!(m.files.contains_key("baseline/termbase/terms.tbx"));
        assert!(m.files.contains_key("zh/shu-yu-biao.md"));
        assert!(m.files.contains_key("baseline/termbase/audit.jsonl"));
        let checked = check(&f.root).unwrap();
        assert_eq!(checked.exit_code(), 0);
        assert_eq!(checked.data["files_total"], json!(m.files.len()));
    }

    #[test]
    fn pull_reports_conflict_with_manifest_base() {
        let f = SyncFixture::new("conflict");
        let base = rec("alpha", "旧", "A", 0);
        let mut ours = base.clone();
        ours.target = "本地".to_string();
        let mut theirs = base.clone();
        theirs.target = "上游".to_string();
        let p = prec("Aristotle", "Aristotle", "亚里士多德", "A", 0);
        f.write_local(Kind::Terms, &[ours]);
        f.write_local(Kind::Persons, std::slice::from_ref(&p));
        f.write_upstream(Kind::Terms, &[theirs]);
        f.write_upstream(Kind::Persons, std::slice::from_ref(&p));
        let m = Manifest {
            upstream_repo: f.upstream_str(),
            upstream_commit: String::new(),
            synced_at: "2026-12-31T00:00:00Z".to_string(),
            files: BTreeMap::new(),
            entries: [(
                "terms".to_string(),
                [("alpha".to_string(), entry_hash(&base))].into_iter().collect(),
            )]
            .into_iter()
            .collect(),
        };
        save_manifest(&f.root, &m).unwrap();
        let out = pull(&f.root, None, true).unwrap();
        assert_eq!(out.data["terms"]["conflicts"], json!(1));
        assert_eq!(out.data["terms"]["conflict_keys"], json!(["alpha"]));
        assert_eq!(out.data["seeded_base"], json!(false));
        assert!(out.warnings.iter().any(|w| w.code == "W_TB_SYNC_CONFLICT"));
    }

    #[test]
    fn pull_rejects_invalid_merge_and_missing_upstream() {
        let f = SyncFixture::new("pull-err");
        let mut bad = rec("alpha", "坏", "A", 0);
        bad.date = "not-a-date".to_string();
        f.write_local(Kind::Terms, &[bad.clone()]);
        f.write_upstream(Kind::Terms, &[bad]);
        let err = pull(&f.root, Some(&f.upstream_str()), true).unwrap_err();
        assert!(
            matches!(err, AppError::Data(ref msg) if msg.contains("合并结果校验失败")),
            "{err:?}"
        );

        let err = pull(&f.root, Some("definitely-not-there"), false).unwrap_err();
        assert!(
            matches!(err, AppError::Missing(ref msg) if msg.contains("上游 SEP-CN 仓库不存在")),
            "{err:?}"
        );

        fs::write(f.root.join("baseline/termbase/terms.tbx"), "not xml").unwrap();
        let err = pull(&f.root, Some(&f.upstream_str()), true).unwrap_err();
        assert!(
            matches!(err, AppError::Data(ref msg) if msg.contains("解析 TBX 失败")),
            "{err:?}"
        );
    }

    #[test]
    fn push_dry_run_then_apply_and_manifest_refresh() {
        let f = SyncFixture::new("push");
        let mut local_alpha = rec("alpha", "本地新", "A", 0);
        local_alpha.source = "alpha".to_string();
        let beta = rec("beta", "贝塔", "B", 1);
        let p = prec("Aristotle", "Aristotle", "亚里士多德", "A", 0);
        f.write_local(Kind::Terms, &[local_alpha.clone(), beta.clone()]);
        f.write_local(Kind::Persons, std::slice::from_ref(&p));
        let mut upstream_alpha = rec("alpha", "旧", "A", 3);
        upstream_alpha.source = "alpha".to_string();
        let incoming = rec("incoming", "上游有", "I", 4);
        f.write_upstream(Kind::Terms, &[upstream_alpha.clone(), incoming.clone()]);
        let incoming_p = prec("plato", "Plato", "柏拉图", "A", 1);
        f.write_upstream(Kind::Persons, &[p.clone(), incoming_p]);

        let out = push(&f.root, Some(&f.upstream_str()), false).unwrap();
        assert_eq!(out.data["apply"], json!(false));
        assert_eq!(out.data["terms"]["add"], json!(["beta"]));
        assert_eq!(out.data["terms"]["update"], json!(["alpha"]));
        assert_eq!(out.data["terms"]["upstream_only"], json!(["incoming"]));
        assert_eq!(out.data["persons"]["upstream_only"], json!(["plato"]));
        assert!(out.warnings.iter().any(|w| w.code == "W_TB_SYNC_LOCAL_ABSENT"));
        let before = parse_tbx(&f.upstream.join("baseline/termbase/terms.tbx")).unwrap();
        assert_eq!(before.records.len(), 2);
        assert!(load_manifest(&f.root).unwrap().is_none());

        let out = push(&f.root, Some(&f.upstream_str()), true).unwrap();
        assert_eq!(out.data["apply"], json!(true));
        let after = parse_tbx(&f.upstream.join("baseline/termbase/terms.tbx")).unwrap();
        let alpha = after.records.iter().find(|r| r.key == "alpha").unwrap();
        assert_eq!(alpha.target, "本地新");
        assert_eq!(alpha.order, 3);
        let beta_out = after.records.iter().find(|r| r.key == "beta").unwrap();
        assert_eq!(beta_out.target, "贝塔");
        assert_eq!(beta_out.order, 5);
        assert!(after.records.iter().any(|r| r.key == "incoming"));
        let md = fs::read_to_string(f.upstream.join("zh/shu-yu-biao.md")).unwrap();
        assert!(md.contains("本地新") && md.contains("贝塔"), "{md}");
        let m = load_manifest(&f.root).unwrap().unwrap();
        assert_eq!(m.upstream_repo, f.upstream_str());
        assert_eq!(m.entries["terms"].len(), 2);
        assert!(m.files.contains_key("baseline/termbase/terms.tbx"));

        // 第二次 apply（无增改）：刷新清单且不重复写上游 TBX／MD
        let upstream_tbx_before = fs::read(f.upstream.join("baseline/termbase/terms.tbx")).unwrap();
        let again = push(&f.root, Some(&f.upstream_str()), true).unwrap();
        assert_eq!(again.data["terms"]["add"], json!([]));
        assert_eq!(again.data["terms"]["update"], json!([]));
        let upstream_tbx_after = fs::read(f.upstream.join("baseline/termbase/terms.tbx")).unwrap();
        assert_eq!(upstream_tbx_before, upstream_tbx_after);
    }

    #[test]
    fn push_rejects_invalid_payload_and_missing_upstream() {
        let f = SyncFixture::new("push-err");
        let mut bad = rec("beta", "坏", "B", 0);
        bad.date = "not-a-date".to_string();
        f.write_local(Kind::Terms, &[bad]);
        f.write_upstream(Kind::Terms, &[]);
        let err = push(&f.root, Some(&f.upstream_str()), true).unwrap_err();
        assert!(
            matches!(err, AppError::Data(ref msg) if msg.contains("推送结果校验失败")),
            "{err:?}"
        );
        let err = push(&f.root, Some("definitely-not-there"), false).unwrap_err();
        assert!(matches!(err, AppError::Missing(_)), "{err:?}");
    }

    #[test]
    fn status_reports_no_manifest_drift_and_counts() {
        let f = SyncFixture::new("status");
        let alpha = rec("alpha", "甲", "A", 0);
        let beta = rec("beta", "乙", "B", 1);
        let p = prec("Aristotle", "Aristotle", "亚里士多德", "A", 0);
        f.write_local(Kind::Terms, &[alpha.clone(), beta]);
        f.write_local(Kind::Persons, std::slice::from_ref(&p));
        let mut t_alpha = alpha.clone();
        t_alpha.target = "甲旧".to_string();
        let gamma = rec("gamma", "伽马", "G", 2);
        f.write_upstream(Kind::Terms, &[t_alpha, gamma]);
        f.write_upstream(Kind::Persons, std::slice::from_ref(&p));

        let out = status(&f.root, None).unwrap();
        assert_eq!(out.data["manifest"], json!(false));
        assert!(out.warnings.iter().any(|w| w.code == "W_TB_SYNC_NO_MANIFEST"));
        assert!(out.warnings.iter().any(|w| w.code == "W_TB_SYNC_UPSTREAM_MISSING"));

        let terms_sha = sha256_file(&f.root.join("baseline/termbase/terms.tbx")).unwrap().0;
        let m = Manifest {
            upstream_repo: f.upstream_str(),
            upstream_commit: "abc".to_string(),
            synced_at: "2026-12-31T00:00:00Z".to_string(),
            files: [
                ("baseline/termbase/terms.tbx".to_string(), json!({"sha256": terms_sha})),
                ("missing.txt".to_string(), json!({"sha256": "00"})),
                ("zh/shu-yu-biao.md".to_string(), json!({"sha256": "00"})),
            ]
            .into_iter()
            .collect(),
            entries: BTreeMap::new(),
        };
        save_manifest(&f.root, &m).unwrap();
        let out = status(&f.root, None).unwrap();
        assert_eq!(out.data["manifest"], json!(true));
        assert_eq!(out.data["upstream_repo"], json!(f.upstream_str()));
        assert_eq!(out.data["upstream_head"], json!(""));
        assert_eq!(out.data["local_drift"].as_array().unwrap().len(), 2);
        assert_eq!(out.data["terms"]["local"], json!(2));
        assert_eq!(out.data["terms"]["upstream"], json!(2));
        assert!(out.data["terms"]["pull"].is_object());
        assert!(out.data["terms"]["push"].is_object());
        assert_eq!(out.data["persons"]["local"], json!(1));
        assert_eq!(
            status(&f.root, Some(&f.upstream_str())).unwrap().data["terms"]["upstream"],
            json!(2)
        );

        fs::remove_dir_all(&f.upstream).unwrap();
        let out = status(&f.root, None).unwrap();
        assert!(out.warnings.iter().any(|w| w.code == "W_TB_SYNC_UPSTREAM_MISSING"));
    }

    #[test]
    fn check_reports_missing_manifest_drift_and_missing_upstream() {
        let f = SyncFixture::new("check");
        let out = check(&f.root).unwrap();
        assert_eq!(out.exit_code(), 1);
        assert_eq!(out.errors[0].code, "E_TB_SYNC_MANIFEST");

        let terms_sha = sha256_file(&f.root.join("baseline/termbase/terms.tbx")).unwrap().0;
        let m = Manifest {
            upstream_repo: f.upstream_str(),
            upstream_commit: "abc".to_string(),
            synced_at: "2026-12-31T00:00:00Z".to_string(),
            files: [
                ("baseline/termbase/terms.tbx".to_string(), json!({"sha256": terms_sha})),
                ("missing.txt".to_string(), json!({"sha256": "00"})),
                ("zh/shu-yu-biao.md".to_string(), json!({"sha256": "00"})),
            ]
            .into_iter()
            .collect(),
            entries: BTreeMap::new(),
        };
        save_manifest(&f.root, &m).unwrap();
        let out = check(&f.root).unwrap();
        assert_eq!(out.exit_code(), 1);
        assert_eq!(out.errors.len(), 2);
        assert!(out.errors.iter().all(|e| e.code == "E_TB_SYNC_DRIFT"));
        assert_eq!(out.data["files_checked"], json!(1));
        assert_eq!(out.data["files_total"], json!(3));

        let m = Manifest {
            upstream_repo: f.upstream_str(),
            upstream_commit: String::new(),
            synced_at: "2026-12-31T00:00:00Z".to_string(),
            files: [("baseline/termbase/terms.tbx".to_string(), json!({"sha256": terms_sha}))]
                .into_iter()
                .collect(),
            entries: BTreeMap::new(),
        };
        save_manifest(&f.root, &m).unwrap();
        let out = check(&f.root).unwrap();
        assert_eq!(out.exit_code(), 0);
        assert_eq!(out.data["files_checked"], json!(1));

        fs::remove_dir_all(&f.upstream).unwrap();
        let out = check(&f.root).unwrap();
        assert_eq!(out.exit_code(), 0);
        assert!(out.warnings.iter().any(|w| w.code == "W_TB_SYNC_UPSTREAM_MISSING"));
    }

    #[test]
    fn manifest_loader_handles_malformed_and_sparse_json() {
        let f = SyncFixture::new("manifest");
        let path = f.root.join(MANIFEST_PATH);
        fs::write(&path, "{not json").unwrap();
        let err = load_manifest(&f.root).unwrap_err();
        assert!(
            matches!(err, AppError::Data(ref msg) if msg.contains("不是合法 JSON")),
            "{err:?}"
        );

        fs::write(
            &path,
            r#"{"schema":"thorndike-termbase-sync/1","files":[],"entries":{"terms":[],"persons":{"k":1,"ok":"h"}}}"#,
        )
        .unwrap();
        let m = load_manifest(&f.root).unwrap().unwrap();
        assert!(m.files.is_empty());
        assert_eq!(m.entries["persons"]["ok"], "h");
        assert_eq!(m.entries["persons"].len(), 1);
        assert_eq!(m.entries["terms"].len(), 0);

        fs::write(&path, [0xffu8, 0xfe]).unwrap();
        assert!(matches!(load_manifest(&f.root), Err(AppError::Data(_))));

        let m = Manifest {
            upstream_repo: f.upstream_str(),
            ..Manifest::default()
        };
        let resolved = resolve_upstream(&f.root, None, Some(&m)).unwrap();
        assert_eq!(resolved, f.upstream);
        let err = resolve_upstream(&f.root, None, None).unwrap_err();
        assert!(matches!(err, AppError::Missing(_)));
        let err = resolve_upstream(&f.root, None, Some(&Manifest::default())).unwrap_err();
        assert!(matches!(err, AppError::Missing(_)));

        let _ = f;
    }

    #[test]
    fn civil_from_days_negative_date() {
        assert_eq!(civil_from_days(-1), (1969, 12, 31));
        assert_eq!(civil_from_days(0), (1970, 1, 1));
    }
}
