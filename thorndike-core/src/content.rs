//! `content`：内容形态台账的只读校验（001-L1）。
//!
//! 校验 `layout.jsonl` 的内容形态增项、`content.jsonl`、`characters.jsonl` 与
//! `en/assets/<Volume_Folder>/manifest.json`，并检查 `en/` 的禁止形态。
//! 只做结构、枚举、引用、计数与码位校验；不辨字、不裁定、不改写。

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Component, Path, PathBuf};
use std::sync::LazyLock;

use clap::Subcommand;
use regex::Regex;
use serde_json::{Map, Value, json};

use crate::outcome::{AppError, Outcome};
use crate::util::{collect_files, read_text, rel, sha256_file};

/// 表格单边尺寸上限（防不可信 JSON 的超大 rows/cols 导致内存放大）。
pub const MAX_TABLE_DIM: u64 = 10_000;
/// 表格总格数上限（rows×cols，格点集合最多容纳此数量）。
pub const MAX_TABLE_CELLS: u64 = 1_000_000;

/// 八卷 `en/` 文件夹名（与 `spec.md` §1.1 一致）。
pub const VOLUME_FOLDERS: [&str; 8] = [
    "Volume_I_The_First_Thirteen_Centuries_of_Our_Era",
    "Volume_II_The_First_Thirteen_Centuries_of_Our_Era",
    "Volume_III_Fourteenth_and_Fifteenth_Centuries",
    "Volume_IV_Fourteenth_and_Fifteenth_Centuries",
    "Volume_V_The_Sixteenth_Century",
    "Volume_VI_The_Sixteenth_Century",
    "Volume_VII_The_Seventeenth_Century",
    "Volume_VIII_The_Seventeenth_Century",
];

const CONTENT_TYPES: &[&str] = &["table", "figure", "formula", "chemical", "symbol_run", "music"];
const CONTENT_STATUSES: &[&str] = &["ok", "pending", "unclear", "unrepresentable", "not_applicable"];
const RECORD_STATUSES: &[&str] = &[
    "ok",
    "pending",
    "unclear",
    "unrepresentable",
    "missing",
    "not_applicable",
];
const RENDER_MODES: &[&str] = &[
    "markdown_grid",
    "markdown_grid_flat",
    "image_link",
    "inline_text",
    "fixed_width",
    "none",
];
const CELL_KINDS: &[&str] = &["text", "blank", "dash", "missing", "diagonal"];
const CHAR_CATEGORIES: &[&str] = &[
    "letter",
    "symbol",
    "ligature",
    "abbreviation",
    "mark",
    "numeral",
    "punctuation",
    "space",
    "other",
];
const CHAR_STATUSES: &[&str] = &["ok", "unclear", "unencoded"];
const FORMULA_LAYOUTS: &[&str] = &[
    "inline",
    "display",
    "stacked",
    "matrix",
    "fraction",
    "radical",
    "sexagesimal",
    "astronomical",
    "mixed",
];
const CHEMICAL_CLASSES: &[&str] = &[
    "empirical",
    "molecular",
    "reaction",
    "alchemical",
    "recipe",
    "abbreviation",
    "mixed",
];
const ROTATIONS: &[u64] = &[0, 90, 180, 270];
const COLORS: &[&str] = &["monochrome", "grayscale", "color"];
const RIGHTS: &[&str] = &["pd-cn", "withheld", "other"];
const ASSET_STATUSES: &[&str] = &["ok", "withheld", "missing"];

static CONTENT_ID_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^v[1-8]-(p[a-z0-9]+|s[0-9]+)-c[0-9]{2,3}$").expect("静态正则合法"));
static REGION_ID_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^c[0-9]+-[0-9]{2,3}$").expect("静态正则合法"));
static CHAR_ID_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^v[1-8]-u[0-9A-F]{4,6}(-v[0-9]{2})?$").expect("静态正则合法"));
static CODEPOINT_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^U\+[0-9A-F]{4,6}$").expect("静态正则合法"));
static ASSET_ID_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^v[1-8]-p[a-z0-9]+-f[0-9]{2}[ab]?$").expect("静态正则合法"));
static SHA256_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^[0-9a-f]{64}$").expect("静态正则合法"));
static SCRIPT_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^[A-Z][a-z]{3}$").expect("静态正则合法"));
static HTML_TAG_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"</?[A-Za-z][^>]*>").expect("静态正则合法"));
static TEX_CMD_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\\(frac|begin|end|sqrt|sum|int)|\\[()]").expect("静态正则合法"));

/// `thorndike content` 子命令。
#[derive(Debug, Clone, PartialEq, Eq, Subcommand)]
pub enum ContentWhat {
    /// 只读校验内容形态台账；`--volume` 缺省时校验存在 content.jsonl 的卷
    Check {
        /// 卷号 1–8
        #[arg(long)]
        volume: Option<u8>,
    },
}

/// 按子命令分派。
pub fn run(what: &ContentWhat, root: &Path) -> Result<Outcome, AppError> {
    match what {
        ContentWhat::Check { volume } => {
            if let Some(volume) = volume {
                return check_volume(root, *volume);
            }
            let mut aggregate = Outcome::new(json!({"volumes": []}));
            let mut checked = Vec::new();
            for volume in 1..=8u8 {
                let path = transcription_dir(root, volume).join("content.jsonl");
                if !path.exists() {
                    continue;
                }
                checked.push(volume);
                let outcome = check_volume(root, volume)?;
                aggregate.merge(outcome);
            }
            if checked.is_empty() {
                return Err(AppError::Missing(
                    "未找到 baseline/transcription/vol*/content.jsonl；请用 --volume 指定".to_string(),
                ));
            }
            let missing: Vec<u8> = (1..=8u8).filter(|volume| !checked.contains(volume)).collect();
            if !missing.is_empty() {
                aggregate.warn(
                    "W_CONTENT_PARTIAL",
                    format!(
                        "仅校验了有 content.jsonl 的卷 {checked:?}；未校验卷 {missing:?}（显式 --volume 可逐卷校验）"
                    ),
                );
            }
            aggregate.data["volumes"] = json!(checked);
            aggregate.data["missing_volumes"] = json!(missing);
            Ok(aggregate)
        }
    }
}

fn transcription_dir(root: &Path, volume: u8) -> PathBuf {
    root.join("baseline").join("transcription").join(format!("vol{volume}"))
}

fn volume_folder(volume: u8) -> &'static str {
    VOLUME_FOLDERS[(volume - 1) as usize]
}

fn check_volume(root: &Path, volume: u8) -> Result<Outcome, AppError> {
    if !(1..=8).contains(&volume) {
        return Err(AppError::Data(format!("卷号 {volume} 不在 1–8")));
    }
    let dir = transcription_dir(root, volume);
    let pages_path = dir.join("pages.jsonl");
    let layout_path = dir.join("layout.jsonl");
    let content_path = dir.join("content.jsonl");
    let characters_path = dir.join("characters.jsonl");
    for path in [&pages_path, &layout_path, &content_path, &characters_path] {
        if !path.exists() {
            return Err(AppError::Missing(format!("缺少输入 {}", rel(root, path))));
        }
    }

    let mut outcome = Outcome::new(json!({
        "volume": volume,
        "pages": 0,
        "regions": 0,
        "content_records": 0,
        "characters": 0,
        "assets": 0,
        "tables": 0,
    }));

    let pages = read_jsonl(&pages_path, root, &mut outcome)?;
    let layout = read_jsonl(&layout_path, root, &mut outcome)?;
    let content = read_jsonl(&content_path, root, &mut outcome)?;
    let characters = read_jsonl(&characters_path, root, &mut outcome)?;

    let mut page_map: BTreeMap<u64, String> = BTreeMap::new();
    for page in &pages {
        let Some(obj) = page.as_object() else {
            outcome.err("E_CONTENT_FIELD", "pages.jsonl 行须为对象");
            continue;
        };
        let scan_page = match obj.get("scan_page").and_then(Value::as_u64) {
            Some(value) if value >= 1 => value,
            _ => {
                outcome.err("E_CONTENT_FIELD", "pages.jsonl 缺少合法的 scan_page");
                continue;
            }
        };
        let printed = obj
            .get("printed_page")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_string();
        if printed.is_empty() {
            outcome.err(
                "E_CONTENT_FIELD",
                format!("pages.jsonl scan_page={scan_page} 缺少 printed_page"),
            );
        }
        if page_map.insert(scan_page, printed).is_some() {
            outcome.err("E_CONTENT_PAGE", format!("pages.jsonl 重复 scan_page={scan_page}"));
        }
    }
    outcome.data["pages"] = json!(page_map.len());

    let mut regions: BTreeMap<(u64, String), Region> = BTreeMap::new();
    let mut layout_pages = BTreeSet::new();
    for page in &layout {
        let Some(obj) = page.as_object() else {
            outcome.err("E_CONTENT_FIELD", "layout.jsonl 行须为对象");
            continue;
        };
        let scan_page = match obj.get("scan_page").and_then(Value::as_u64) {
            Some(value) if page_map.contains_key(&value) => value,
            Some(value) => {
                outcome.err("E_CONTENT_PAGE", format!("layout.jsonl 引用不存在的 scan_page={value}"));
                continue;
            }
            None => {
                outcome.err("E_CONTENT_FIELD", "layout.jsonl 缺少 scan_page");
                continue;
            }
        };
        if !layout_pages.insert(scan_page) {
            outcome.err("E_CONTENT_PAGE", format!("layout.jsonl 重复 scan_page={scan_page}"));
        }
        let content_status = obj.get("content_status").and_then(Value::as_str).unwrap_or_default();
        if !CONTENT_STATUSES.contains(&content_status) {
            outcome.err(
                "E_CONTENT_FIELD",
                format!("scan_page={scan_page} content_status 非法：{content_status}"),
            );
        }
        let types = match obj.get("content_types").and_then(Value::as_array) {
            Some(types) => types,
            None => {
                outcome.err(
                    "E_CONTENT_FIELD",
                    format!("scan_page={scan_page} 缺少 content_types 数组"),
                );
                continue;
            }
        };
        let mut type_set = BTreeSet::new();
        for value in types {
            let Some(name) = value.as_str() else {
                outcome.err(
                    "E_CONTENT_FIELD",
                    format!("scan_page={scan_page} content_types 含非字符串"),
                );
                continue;
            };
            if !CONTENT_TYPES.contains(&name) {
                outcome.err("E_CONTENT_FIELD", format!("scan_page={scan_page} 未知内容类型：{name}"));
            } else if !type_set.insert(name.to_string()) {
                outcome.err(
                    "E_CONTENT_FIELD",
                    format!("scan_page={scan_page} content_types 重复：{name}"),
                );
            }
        }
        let region_values = match obj.get("content_regions").and_then(Value::as_array) {
            Some(values) => values,
            None => {
                outcome.err(
                    "E_CONTENT_FIELD",
                    format!("scan_page={scan_page} 缺少 content_regions 数组"),
                );
                continue;
            }
        };
        let mut region_types = BTreeSet::new();
        let mut orders = BTreeSet::new();
        for (index, value) in region_values.iter().enumerate() {
            let Some(region) = value.as_object() else {
                outcome.err(
                    "E_CONTENT_FIELD",
                    format!("scan_page={scan_page} region[{index}] 须为对象"),
                );
                continue;
            };
            let region_id = region.get("region_id").and_then(Value::as_str).unwrap_or_default();
            if !REGION_ID_RE.is_match(region_id) || !region_id.starts_with(&format!("c{scan_page}-")) {
                outcome.err(
                    "E_CONTENT_FIELD",
                    format!("scan_page={scan_page} region_id 非法：{region_id}"),
                );
            }
            if regions.contains_key(&(scan_page, region_id.to_string())) {
                outcome.err(
                    "E_CONTENT_REF",
                    format!("scan_page={scan_page} region_id 重复：{region_id}"),
                );
            }
            let kind = region.get("type").and_then(Value::as_str).unwrap_or_default();
            if !CONTENT_TYPES.contains(&kind) {
                outcome.err("E_CONTENT_FIELD", format!("region {region_id} type 非法：{kind}"));
            } else {
                region_types.insert(kind.to_string());
            }
            let subtype = region.get("subtype").and_then(Value::as_str).unwrap_or_default();
            let status = region.get("status").and_then(Value::as_str).unwrap_or_default();
            if !CONTENT_STATUSES.contains(&status) {
                outcome.err("E_CONTENT_FIELD", format!("region {region_id} status 非法：{status}"));
            }
            let bbox = region.get("bbox_px").and_then(Value::as_array);
            if !valid_bbox(bbox) {
                outcome.err("E_CONTENT_FIELD", format!("region {region_id} bbox_px 非法"));
            }
            let rotation = region.get("rotation").and_then(Value::as_u64).unwrap_or(u64::MAX);
            if !ROTATIONS.contains(&rotation) {
                outcome.err("E_CONTENT_FIELD", format!("region {region_id} rotation 非法"));
            }
            let order = region.get("reading_order").and_then(Value::as_u64).unwrap_or(u64::MAX);
            if order == u64::MAX || !orders.insert(order) {
                outcome.err(
                    "E_CONTENT_FIELD",
                    format!("region {region_id} reading_order 缺失或重复"),
                );
            }
            let content_ref = region.get("content_ref").and_then(Value::as_str).unwrap_or_default();
            let asset_ref = region.get("asset_ref").and_then(Value::as_str).unwrap_or_default();
            if content_ref.is_empty() {
                outcome.err(
                    "E_CONTENT_REF",
                    format!("scan_page={scan_page} region {region_id} 缺少 content_ref"),
                );
            }
            regions.insert(
                (scan_page, region_id.to_string()),
                Region {
                    kind: kind.to_string(),
                    subtype: subtype.to_string(),
                    status: status.to_string(),
                    content_ref: content_ref.to_string(),
                    asset_ref: asset_ref.to_string(),
                },
            );
        }
        if type_set != region_types {
            outcome.err(
                "E_CONTENT_REF",
                format!("scan_page={scan_page} content_types 与 regions 类型集合不一致"),
            );
        }
        if content_status == "not_applicable" && !region_values.is_empty() {
            outcome.err(
                "E_CONTENT_REF",
                format!("scan_page={scan_page} not_applicable 但有区域"),
            );
        }
        if content_status == "ok" {
            for value in region_values {
                let status = value.get("status").and_then(Value::as_str).unwrap_or_default();
                if status != "ok" {
                    outcome.err(
                        "E_CONTENT_REF",
                        format!("scan_page={scan_page} content_status=ok 但区域 status={status}"),
                    );
                }
            }
        }
    }
    outcome.data["regions"] = json!(regions.len());
    for page in page_map.keys() {
        if !layout_pages.contains(page) {
            outcome.err("E_CONTENT_PAGE", format!("scan_page={page} 缺少 layout 记录"));
        }
    }

    let mut records: BTreeMap<String, ContentRecord> = BTreeMap::new();
    for value in &content {
        let Some(obj) = value.as_object() else {
            outcome.err("E_CONTENT_FIELD", "content.jsonl 行须为对象");
            continue;
        };
        let record = match parse_content_record(obj, volume, &page_map, &regions, &mut outcome) {
            Some(record) => record,
            None => continue,
        };
        let record_id = record.id.clone();
        if records.insert(record_id.clone(), record).is_some() {
            outcome.err("E_CONTENT_REF", format!("content.jsonl content_id 重复：{record_id}"));
        }
    }
    outcome.data["content_records"] = json!(records.len());

    for ((scan_page, region_id), region) in &regions {
        match records.get(&region.content_ref) {
            Some(record) => {
                if record.region_id != *region_id || record.scan_page != *scan_page {
                    outcome.err(
                        "E_CONTENT_REF",
                        format!("region {region_id} 与记录 {} 的页／区域不一致", record.id),
                    );
                }
                if record.kind != region.kind || record.subtype != region.subtype {
                    outcome.err(
                        "E_CONTENT_REF",
                        format!("region {region_id} 与记录 {} 的 type/subtype 不一致", record.id),
                    );
                }
                if record.status != region.status {
                    outcome.err(
                        "E_CONTENT_REF",
                        format!(
                            "region {region_id} status={} 与记录 {} status={} 不一致",
                            region.status, record.id, record.status
                        ),
                    );
                }
                match record.asset_id.as_deref() {
                    Some(asset) if region.asset_ref != asset => outcome.err(
                        "E_CONTENT_REF",
                        format!("region {region_id} asset_ref 与记录 {} 的 asset_id 不一致", record.id),
                    ),
                    None if !region.asset_ref.is_empty() => {
                        outcome.err("E_CONTENT_REF", format!("region {region_id} 无资产记录却含 asset_ref"))
                    }
                    _ => {}
                }
            }
            None => outcome.err(
                "E_CONTENT_REF",
                format!("region {region_id} 引用不存在的 content_id：{}", region.content_ref),
            ),
        }
    }

    let en_dir = root.join("en").join(volume_folder(volume));
    if !en_dir.is_dir() {
        return Err(AppError::Missing(format!("缺少 en/ 卷目录 {}", rel(root, &en_dir))));
    }

    let mut tables = 0usize;
    for record in records.values() {
        if record.kind == "table" {
            tables += 1;
            validate_table(record, &en_dir, volume, &mut outcome);
        }
        if (record.kind == "figure" || record.kind == "music") && record.status == "ok" {
            let asset = record.asset_id.as_deref().unwrap_or_default();
            if asset.is_empty() {
                outcome.err(
                    "E_CONTENT_ASSET",
                    format!("内容 {} status=ok 但缺少 asset_id", record.id),
                );
            }
        }
        if record.kind == "symbol_run" {
            for codepoint in &record.symbol_codepoints {
                if !valid_codepoint_str(codepoint) {
                    outcome.err("E_CONTENT_CHAR", format!("内容 {} 码位非法：{codepoint}", record.id));
                }
            }
        }
    }
    outcome.data["tables"] = json!(tables);

    let mut char_map: BTreeMap<String, ()> = BTreeMap::new();
    for value in &characters {
        let Some(obj) = value.as_object() else {
            outcome.err("E_CONTENT_FIELD", "characters.jsonl 行须为对象");
            continue;
        };
        if let Some(codepoints) = validate_character(obj, volume, &mut outcome) {
            for codepoint in codepoints {
                char_map.insert(codepoint, ());
            }
        }
    }
    outcome.data["characters"] = json!(char_map.len());
    for record in records.values() {
        for codepoint in &record.symbol_codepoints {
            if !char_map.contains_key(codepoint) {
                outcome.err(
                    "E_CONTENT_CHAR",
                    format!("符号串 {} 的码位 {codepoint} 未在 characters.jsonl 登记", record.id),
                );
            }
        }
    }

    let manifest_path = root
        .join("en")
        .join("assets")
        .join(volume_folder(volume))
        .join("manifest.json");
    let mut assets = 0usize;
    if manifest_path.exists() {
        let assets_value = read_json(&manifest_path, root, &mut outcome)?;
        assets = validate_manifest(&assets_value, volume, &page_map, root, &manifest_path, &mut outcome);
    } else if records.values().any(|record| record.asset_id.is_some()) {
        outcome.err(
            "E_CONTENT_ASSET",
            format!("缺少资产 manifest：{}", rel(root, &manifest_path)),
        );
    }
    outcome.data["assets"] = json!(assets);

    validate_en_forbidden(&en_dir, volume, &mut outcome);
    Ok(outcome)
}

fn read_json(path: &Path, root: &Path, outcome: &mut Outcome) -> Result<Value, AppError> {
    let text = read_text(path, &rel(root, path))?;
    match serde_json::from_str(&text) {
        Ok(value) => Ok(value),
        Err(err) => {
            outcome.err("E_CONTENT_JSON", format!("{} JSON 解析失败：{err}", rel(root, path)));
            Ok(Value::Null)
        }
    }
}

fn read_jsonl(path: &Path, root: &Path, outcome: &mut Outcome) -> Result<Vec<Value>, AppError> {
    let text = read_text(path, &rel(root, path))?;
    let mut values = Vec::new();
    for (index, line) in text.lines().enumerate() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        match serde_json::from_str::<Value>(line) {
            Ok(value) if value.is_object() => values.push(value),
            Ok(_) => outcome.err(
                "E_CONTENT_JSON",
                format!("{}:{} 不是 JSON 对象", rel(root, path), index + 1),
            ),
            Err(err) => outcome.err(
                "E_CONTENT_JSON",
                format!("{}:{} JSON 解析失败：{err}", rel(root, path), index + 1),
            ),
        }
    }
    Ok(values)
}

struct Region {
    kind: String,
    subtype: String,
    status: String,
    content_ref: String,
    asset_ref: String,
}

struct ContentRecord {
    id: String,
    scan_page: u64,
    region_id: String,
    kind: String,
    subtype: String,
    status: String,
    asset_id: Option<String>,
    symbol_codepoints: Vec<String>,
    model: Value,
    locator_file: String,
    locator_index: usize,
}

fn parse_content_record(
    obj: &Map<String, Value>,
    volume: u8,
    pages: &BTreeMap<u64, String>,
    regions: &BTreeMap<(u64, String), Region>,
    outcome: &mut Outcome,
) -> Option<ContentRecord> {
    let id = obj.get("content_id").and_then(Value::as_str).unwrap_or_default();
    if !CONTENT_ID_RE.is_match(id) || !id.starts_with(&format!("v{volume}-")) {
        outcome.err("E_CONTENT_FIELD", format!("content_id 非法：{id}"));
    }
    let scan_page = obj.get("scan_page").and_then(Value::as_u64).unwrap_or_default();
    let printed_page = obj.get("printed_page").and_then(Value::as_str).unwrap_or_default();
    if scan_page == 0 || !pages.contains_key(&scan_page) {
        outcome.err("E_CONTENT_PAGE", format!("内容 {id} 的 scan_page 不存在：{scan_page}"));
    } else if pages.get(&scan_page).map(String::as_str) != Some(printed_page) {
        outcome.err(
            "E_CONTENT_PAGE",
            format!("内容 {id} 的 printed_page 与 pages.jsonl 不一致"),
        );
    }
    let region_id = obj.get("region_id").and_then(Value::as_str).unwrap_or_default();
    if !regions.contains_key(&(scan_page, region_id.to_string())) {
        outcome.err("E_CONTENT_REF", format!("内容 {id} 的 region_id 不存在：{region_id}"));
    }
    let kind = obj.get("type").and_then(Value::as_str).unwrap_or_default();
    if !CONTENT_TYPES.contains(&kind) {
        outcome.err("E_CONTENT_FIELD", format!("内容 {id} type 非法：{kind}"));
    }
    let subtype = obj.get("subtype").and_then(Value::as_str).unwrap_or_default();
    let render_mode = obj.get("render_mode").and_then(Value::as_str).unwrap_or_default();
    if !RENDER_MODES.contains(&render_mode) {
        outcome.err("E_CONTENT_FIELD", format!("内容 {id} render_mode 非法：{render_mode}"));
    }
    let status = obj.get("status").and_then(Value::as_str).unwrap_or_default();
    if !RECORD_STATUSES.contains(&status) {
        outcome.err("E_CONTENT_FIELD", format!("内容 {id} status 非法：{status}"));
    }
    let languages = obj.get("languages").and_then(Value::as_array);
    if languages.is_none_or(|values| values.is_empty() || values.iter().any(|v| v.as_str().is_none_or(str::is_empty))) {
        outcome.err("E_CONTENT_FIELD", format!("内容 {id} languages 非法"));
    }
    let scripts = obj.get("scripts").and_then(Value::as_array);
    if scripts.is_none_or(|values| {
        values.is_empty() || values.iter().any(|v| v.as_str().is_none_or(|s| !SCRIPT_RE.is_match(s)))
    }) {
        outcome.err("E_CONTENT_FIELD", format!("内容 {id} scripts 非法"));
    }
    let evidence = obj.get("evidence").and_then(Value::as_array);
    if evidence.is_none_or(|values| values.is_empty() || values.iter().any(|v| v.as_str().is_none_or(str::is_empty))) {
        outcome.err("E_CONTENT_FIELD", format!("内容 {id} evidence 非法"));
    }
    let Some(model) = obj.get("model").and_then(Value::as_object) else {
        outcome.err("E_CONTENT_FIELD", format!("内容 {id} 缺少 model 对象"));
        return None;
    };
    let mut symbol_codepoints = Vec::new();
    let mut locator_file = String::new();
    let mut locator_index = 0usize;
    if kind == "table"
        && let Some(locator) = obj.get("render_locator").and_then(Value::as_object)
    {
        locator_file = locator
            .get("file")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_string();
        locator_index = locator.get("table_index").and_then(Value::as_u64).unwrap_or_default() as usize;
    }
    match kind {
        "table" => {
            validate_table_model(id, model, outcome);
            // `pending` 表格尚未渲染（lane 未开工或留待后续批次），此时不要求 `render_locator`：
            // 契约要求的是「已渲染表格可回溯到章文件」，尚未渲染时强行要求会迫使造假落点。
            // `status=ok` 的表格仍必须给出真实存在的章文件与 table_index（见 validate_table）。
            let status = obj.get("status").and_then(Value::as_str).unwrap_or_default();
            if obj.get("render_locator").and_then(Value::as_object).is_none() && status != "pending" {
                outcome.err(
                    "E_CONTENT_FIELD",
                    format!("表格 {id} 缺少 render_locator（status={status}；仅 pending 可缺省）"),
                );
            }
        }
        "figure" | "music" => validate_figure_model(id, model, outcome),
        "formula" => validate_formula_model(id, model, outcome),
        "chemical" => validate_chemical_model(id, model, outcome),
        "symbol_run" => {
            symbol_codepoints = validate_symbol_model(id, model, outcome);
        }
        _ => {}
    }
    let asset_id = model
        .get("figure_model")
        .and_then(Value::as_object)
        .and_then(|figure| figure.get("asset_id"))
        .and_then(Value::as_str)
        .map(str::to_string);
    Some(ContentRecord {
        id: id.to_string(),
        scan_page,
        region_id: region_id.to_string(),
        kind: kind.to_string(),
        subtype: subtype.to_string(),
        status: status.to_string(),
        asset_id,
        symbol_codepoints,
        model: Value::Object(model.clone()),
        locator_file,
        locator_index,
    })
}

fn validate_table_model(id: &str, model: &Map<String, Value>, outcome: &mut Outcome) {
    let Some(table) = model.get("table_model").and_then(Value::as_object) else {
        outcome.err("E_CONTENT_FIELD", format!("表格 {id} 缺少 table_model"));
        return;
    };
    let rows = table.get("rows").and_then(Value::as_u64).unwrap_or_default();
    let cols = table.get("cols").and_then(Value::as_u64).unwrap_or_default();
    let header_rows = table.get("header_rows").and_then(Value::as_u64).unwrap_or_default();
    if rows == 0 || cols == 0 {
        outcome.err("E_CONTENT_FIELD", format!("表格 {id} rows/cols 必须 ≥1"));
    }
    if header_rows > rows {
        outcome.err("E_CONTENT_FIELD", format!("表格 {id} header_rows 超过 rows"));
    }
    let Some(cells) = table.get("cells").and_then(Value::as_array) else {
        outcome.err("E_CONTENT_FIELD", format!("表格 {id} 缺少 cells"));
        return;
    };
    if rows > MAX_TABLE_DIM || cols > MAX_TABLE_DIM || rows.saturating_mul(cols) > MAX_TABLE_CELLS {
        outcome.err(
            "E_CONTENT_TABLE",
            format!("表格 {id} 尺寸 {rows}×{cols} 超出上限（单边 ≤{MAX_TABLE_DIM} 且总格数 ≤{MAX_TABLE_CELLS}）"),
        );
        return;
    }
    if cells.is_empty() {
        outcome.err("E_CONTENT_FIELD", format!("表格 {id} cells 不得为空"));
    }
    let mut occupied: BTreeSet<(u64, u64)> = BTreeSet::new();
    for (index, cell) in cells.iter().enumerate() {
        let Some(cell) = cell.as_object() else {
            outcome.err("E_CONTENT_FIELD", format!("表格 {id} cell[{index}] 须为对象"));
            continue;
        };
        let r = cell.get("r").and_then(Value::as_u64).unwrap_or(u64::MAX);
        let c = cell.get("c").and_then(Value::as_u64).unwrap_or(u64::MAX);
        let rowspan = cell.get("rowspan").and_then(Value::as_u64).unwrap_or(1);
        let colspan = cell.get("colspan").and_then(Value::as_u64).unwrap_or(1);
        if r == u64::MAX || c == u64::MAX || rowspan == 0 || colspan == 0 {
            outcome.err("E_CONTENT_TABLE", format!("表格 {id} cell[{index}] 坐标或跨度非法"));
            continue;
        }
        let (Some(r_end), Some(c_end)) = (r.checked_add(rowspan), c.checked_add(colspan)) else {
            outcome.err("E_CONTENT_TABLE", format!("表格 {id} cell[{index}] 跨度溢出"));
            continue;
        };
        if r_end > rows || c_end > cols {
            outcome.err("E_CONTENT_TABLE", format!("表格 {id} cell[{index}] 超出 rows/cols"));
            continue;
        }
        let mut overlapped = false;
        for rr in r..r_end {
            for cc in c..c_end {
                if !occupied.insert((rr, cc)) {
                    overlapped = true;
                }
            }
        }
        if overlapped {
            outcome.err("E_CONTENT_TABLE", format!("表格 {id} cell[{index}] 与其它单元格重叠"));
        }
        if cell.get("text").and_then(Value::as_str).is_none() {
            outcome.err("E_CONTENT_TABLE", format!("表格 {id} cell[{index}] 缺少 text"));
        }
        let kind = cell.get("cell_kind").and_then(Value::as_str).unwrap_or_default();
        if !CELL_KINDS.contains(&kind) {
            outcome.err(
                "E_CONTENT_TABLE",
                format!("表格 {id} cell[{index}] cell_kind 非法：{kind}"),
            );
        }
        if let Some(lines) = cell.get("cell_lines")
            && !lines
                .as_array()
                .is_some_and(|values| values.iter().all(Value::is_string))
        {
            outcome.err("E_CONTENT_FIELD", format!("表格 {id} cell[{index}] cell_lines 非法"));
        }
    }
}

fn validate_figure_model(id: &str, model: &Map<String, Value>, outcome: &mut Outcome) {
    let Some(figure) = model.get("figure_model").and_then(Value::as_object) else {
        outcome.err("E_CONTENT_FIELD", format!("图版 {id} 缺少 figure_model"));
        return;
    };
    if let Some(parts) = figure.get("parts")
        && !parts
            .as_array()
            .is_some_and(|values| values.iter().all(Value::is_string))
    {
        outcome.err("E_CONTENT_FIELD", format!("图版 {id} parts 非法"));
    }
    if let Some(labels) = figure.get("labels")
        && !labels
            .as_array()
            .is_some_and(|values| values.iter().all(Value::is_string))
    {
        outcome.err("E_CONTENT_FIELD", format!("图版 {id} labels 非法"));
    }
    if let Some(foldout) = figure.get("foldout")
        && !foldout.is_boolean()
    {
        outcome.err("E_CONTENT_FIELD", format!("图版 {id} foldout 非法"));
    }
}

fn validate_formula_model(id: &str, model: &Map<String, Value>, outcome: &mut Outcome) {
    let Some(formula) = model.get("formula_model").and_then(Value::as_object) else {
        outcome.err("E_CONTENT_FIELD", format!("公式 {id} 缺少 formula_model"));
        return;
    };
    let printed = formula.get("printed_form").and_then(Value::as_str).unwrap_or_default();
    if printed.is_empty() {
        outcome.err("E_CONTENT_FIELD", format!("公式 {id} printed_form 不得为空"));
    }
    let layout = formula.get("layout").and_then(Value::as_str).unwrap_or_default();
    if !FORMULA_LAYOUTS.contains(&layout) {
        outcome.err("E_CONTENT_FIELD", format!("公式 {id} layout 非法：{layout}"));
    }
    validate_positions(id, formula, outcome);
    if let Some(tex) = formula.get("tex").and_then(Value::as_str)
        && !tex.is_empty()
        && formula.get("auxiliary").and_then(Value::as_bool) != Some(true)
    {
        outcome.err("E_CONTENT_FIELD", format!("公式 {id} tex 非空但 auxiliary 不为 true"));
    }
}

fn validate_chemical_model(id: &str, model: &Map<String, Value>, outcome: &mut Outcome) {
    let Some(chemical) = model.get("chemical_model").and_then(Value::as_object) else {
        outcome.err("E_CONTENT_FIELD", format!("化学式 {id} 缺少 chemical_model"));
        return;
    };
    let printed = chemical.get("printed_form").and_then(Value::as_str).unwrap_or_default();
    if printed.is_empty() {
        outcome.err("E_CONTENT_FIELD", format!("化学式 {id} printed_form 不得为空"));
    }
    let class = chemical
        .get("formula_class")
        .and_then(Value::as_str)
        .unwrap_or_default();
    if !CHEMICAL_CLASSES.contains(&class) {
        outcome.err("E_CONTENT_FIELD", format!("化学式 {id} formula_class 非法：{class}"));
    }
    validate_positions(id, chemical, outcome);
}

fn validate_positions(id: &str, model: &Map<String, Value>, outcome: &mut Outcome) {
    let Some(values) = model.get("figure_positions") else {
        return;
    };
    let Some(values) = values.as_array() else {
        outcome.err("E_CONTENT_FIELD", format!("{id} figure_positions 须为数组"));
        return;
    };
    for value in values {
        let Some(obj) = value.as_object() else {
            outcome.err("E_CONTENT_FIELD", format!("{id} figure_positions 项须为对象"));
            continue;
        };
        if obj.get("text").and_then(Value::as_str).is_none_or(str::is_empty) {
            outcome.err("E_CONTENT_FIELD", format!("{id} figure_positions 缺少 text"));
        }
        let position = obj.get("position").and_then(Value::as_str).unwrap_or_default();
        if !["superior", "inferior", "baseline"].contains(&position) {
            outcome.err(
                "E_CONTENT_FIELD",
                format!("{id} figure_positions position 非法：{position}"),
            );
        }
    }
}

fn validate_symbol_model(id: &str, model: &Map<String, Value>, outcome: &mut Outcome) -> Vec<String> {
    let Some(symbol) = model.get("symbol_model").and_then(Value::as_object) else {
        outcome.err("E_CONTENT_FIELD", format!("符号串 {id} 缺少 symbol_model"));
        return Vec::new();
    };
    let Some(values) = symbol.get("codepoints").and_then(Value::as_array) else {
        outcome.err("E_CONTENT_FIELD", format!("符号串 {id} 缺少 codepoints"));
        return Vec::new();
    };
    if values.is_empty() {
        outcome.err("E_CONTENT_FIELD", format!("符号串 {id} codepoints 不得为空"));
    }
    let mut codepoints = Vec::new();
    for value in values {
        let Some(codepoint) = value.as_str() else {
            outcome.err("E_CONTENT_FIELD", format!("符号串 {id} codepoints 含非字符串"));
            continue;
        };
        if !valid_codepoint_str(codepoint) {
            outcome.err("E_CONTENT_CHAR", format!("符号串 {id} 码位非法：{codepoint}"));
        } else {
            codepoints.push(codepoint.to_string());
        }
    }
    if symbol.get("reading").and_then(Value::as_str).is_none_or(str::is_empty) {
        outcome.err("E_CONTENT_FIELD", format!("符号串 {id} 缺少 reading"));
    }
    codepoints
}

fn validate_character(obj: &Map<String, Value>, volume: u8, outcome: &mut Outcome) -> Option<Vec<String>> {
    let id = obj.get("char_id").and_then(Value::as_str).unwrap_or_default();
    if !CHAR_ID_RE.is_match(id) || !id.starts_with(&format!("v{volume}-")) {
        outcome.err("E_CONTENT_FIELD", format!("char_id 非法：{id}"));
    }
    let codepoints = match obj.get("codepoint") {
        Some(Value::String(value)) => vec![value.clone()],
        Some(Value::Array(values)) => values
            .iter()
            .filter_map(Value::as_str)
            .map(str::to_string)
            .collect::<Vec<_>>(),
        _ => {
            outcome.err("E_CONTENT_FIELD", format!("字符 {id} 缺少 codepoint"));
            return None;
        }
    };
    if codepoints.is_empty() {
        outcome.err("E_CONTENT_FIELD", format!("字符 {id} codepoint 不得为空"));
    }
    for codepoint in &codepoints {
        if !valid_codepoint_str(codepoint) {
            outcome.err("E_CONTENT_CHAR", format!("字符 {id} 码位非法：{codepoint}"));
        }
    }
    if obj.get("name").and_then(Value::as_str).is_none_or(str::is_empty) {
        outcome.err("E_CONTENT_FIELD", format!("字符 {id} 缺少 name"));
    }
    if obj.get("block").and_then(Value::as_str).is_none_or(str::is_empty) {
        outcome.err("E_CONTENT_FIELD", format!("字符 {id} 缺少 block"));
    }
    let category = obj.get("category").and_then(Value::as_str).unwrap_or_default();
    if !CHAR_CATEGORIES.contains(&category) {
        outcome.err("E_CONTENT_FIELD", format!("字符 {id} category 非法：{category}"));
    }
    let status = obj.get("status").and_then(Value::as_str).unwrap_or_default();
    if !CHAR_STATUSES.contains(&status) {
        outcome.err("E_CONTENT_FIELD", format!("字符 {id} status 非法：{status}"));
    }
    let occurrences = obj.get("occurrences").and_then(Value::as_object);
    let count = occurrences
        .and_then(|value| value.get("count"))
        .and_then(Value::as_u64)
        .unwrap_or_default();
    let refs = occurrences
        .and_then(|value| value.get("refs"))
        .and_then(Value::as_array);
    if count == 0
        || refs.is_none_or(|values| values.is_empty() || values.iter().any(|v| v.as_str().is_none_or(str::is_empty)))
    {
        outcome.err("E_CONTENT_FIELD", format!("字符 {id} occurrences 非法"));
    }
    let encoded = obj.get("encoded").and_then(Value::as_bool);
    if encoded.is_none() {
        outcome.err("E_CONTENT_FIELD", format!("字符 {id} 缺少 encoded"));
    }
    if encoded == Some(false) && obj.get("tei_id").and_then(Value::as_str).is_none_or(str::is_empty) {
        outcome.err("E_CONTENT_FIELD", format!("字符 {id} encoded=false 但缺少 tei_id"));
    }
    if status == "unencoded" && encoded != Some(false) {
        outcome.err(
            "E_CONTENT_FIELD",
            format!("字符 {id} status=unencoded 但 encoded 不为 false"),
        );
    }
    Some(codepoints)
}

fn valid_bbox(value: Option<&Vec<Value>>) -> bool {
    let Some(values) = value else {
        return false;
    };
    if values.len() != 4 {
        return false;
    }
    let mut nums = [0i64; 4];
    for (index, value) in values.iter().enumerate() {
        let Some(num) = value.as_i64() else {
            return false;
        };
        if num < 0 {
            return false;
        }
        nums[index] = num;
    }
    nums[0] < nums[2] && nums[1] < nums[3]
}

fn valid_codepoint_str(value: &str) -> bool {
    if !CODEPOINT_RE.is_match(value) {
        return false;
    }
    let Ok(scalar) = u32::from_str_radix(&value[2..], 16) else {
        return false;
    };
    valid_scalar(scalar)
}

fn valid_scalar(value: u32) -> bool {
    if value > 0x10FFFF {
        return false;
    }
    let is_surrogate = (0xD800..=0xDFFF).contains(&value);
    let is_noncharacter = (0xFDD0..=0xFDEF).contains(&value) || (value & 0xFFFE) == 0xFFFE;
    let is_pua = (0xE000..=0xF8FF).contains(&value)
        || (0xF0000..=0xFFFFD).contains(&value)
        || (0x100000..=0x10FFFD).contains(&value);
    let is_control = (0x00..=0x1F).contains(&value) || (0x7F..=0x9F).contains(&value);
    !(is_surrogate || is_noncharacter || is_pua || is_control) && value != 0xFFFD
}

fn validate_manifest(
    value: &Value,
    volume: u8,
    pages: &BTreeMap<u64, String>,
    root: &Path,
    path: &Path,
    outcome: &mut Outcome,
) -> usize {
    let Some(root_obj) = value.as_object() else {
        outcome.err("E_CONTENT_ASSET", format!("{} 根须为对象", rel(root, path)));
        return 0;
    };
    if root_obj.get("schema").and_then(Value::as_str) != Some("content-forms/assets-manifest/1") {
        outcome.err("E_CONTENT_FIELD", format!("{} schema 非法", rel(root, path)));
    }
    if root_obj.get("volume").and_then(Value::as_u64) != Some(u64::from(volume)) {
        outcome.err("E_CONTENT_FIELD", format!("{} volume 与卷号不一致", rel(root, path)));
    }
    let Some(assets) = root_obj.get("assets").and_then(Value::as_array) else {
        outcome.err("E_CONTENT_FIELD", format!("{} 缺少 assets 数组", rel(root, path)));
        return 0;
    };
    let asset_dir = path.parent().unwrap_or(root);
    let mut ids = BTreeSet::new();
    for (index, asset) in assets.iter().enumerate() {
        let Some(obj) = asset.as_object() else {
            outcome.err("E_CONTENT_FIELD", format!("assets[{index}] 须为对象"));
            continue;
        };
        let id = obj.get("asset_id").and_then(Value::as_str).unwrap_or_default();
        if !ASSET_ID_RE.is_match(id) || !id.starts_with(&format!("v{volume}-")) {
            outcome.err("E_CONTENT_FIELD", format!("asset_id 非法：{id}"));
        }
        if !ids.insert(id.to_string()) {
            outcome.err("E_CONTENT_ASSET", format!("asset_id 重复：{id}"));
        }
        let status = obj.get("status").and_then(Value::as_str).unwrap_or_default();
        if !ASSET_STATUSES.contains(&status) {
            outcome.err("E_CONTENT_FIELD", format!("资产 {id} status 非法：{status}"));
        }
        let rights = obj.get("rights").and_then(Value::as_str).unwrap_or_default();
        if !RIGHTS.contains(&rights) {
            outcome.err("E_CONTENT_FIELD", format!("资产 {id} rights 非法：{rights}"));
        }
        if status == "ok" && rights == "withheld" {
            outcome.err("E_CONTENT_ASSET", format!("资产 {id} status=ok 但 rights=withheld"));
        }
        if status == "withheld" && rights != "withheld" {
            outcome.err(
                "E_CONTENT_ASSET",
                format!("资产 {id} status=withheld 但 rights 不为 withheld"),
            );
        }
        let width = obj.get("pixel_width").and_then(Value::as_u64).unwrap_or_default();
        let height = obj.get("pixel_height").and_then(Value::as_u64).unwrap_or_default();
        if width == 0 || height == 0 {
            outcome.err("E_CONTENT_FIELD", format!("资产 {id} 像素尺寸非法"));
        }
        let (crop, page_size) = match (
            obj.get("crop_box_px").and_then(Value::as_array),
            obj.get("source_page_px").and_then(Value::as_array),
        ) {
            (Some(crop), Some(page_size)) => (crop, page_size),
            _ => {
                outcome.err("E_CONTENT_ASSET", format!("资产 {id} 缺少裁切框或页尺寸"));
                continue;
            }
        };
        if crop.len() != 4 || page_size.len() != 2 {
            outcome.err("E_CONTENT_ASSET", format!("资产 {id} 裁切框／页尺寸长度非法"));
            continue;
        }
        let Some(crop_values) = int_array::<4>(crop) else {
            outcome.err("E_CONTENT_ASSET", format!("资产 {id} crop_box_px 非法"));
            continue;
        };
        let Some(page_values) = int_array::<2>(page_size) else {
            outcome.err("E_CONTENT_ASSET", format!("资产 {id} source_page_px 非法"));
            continue;
        };
        if crop_values[0] >= crop_values[2] || crop_values[1] >= crop_values[3] {
            outcome.err("E_CONTENT_ASSET", format!("资产 {id} 裁切框宽高须为正"));
        }
        if crop_values[2] > page_values[0] || crop_values[3] > page_values[1] {
            outcome.err("E_CONTENT_ASSET", format!("资产 {id} 裁切框越出页尺寸"));
        }
        let rotation = obj.get("rotation").and_then(Value::as_u64).unwrap_or(u64::MAX);
        if !ROTATIONS.contains(&rotation) {
            outcome.err("E_CONTENT_FIELD", format!("资产 {id} rotation 非法"));
        }
        let (crop_w, crop_h) = (crop_values[2] - crop_values[0], crop_values[3] - crop_values[1]);
        let expected = if rotation == 90 || rotation == 270 {
            (crop_h as u64, crop_w as u64)
        } else {
            (crop_w as u64, crop_h as u64)
        };
        if width != expected.0 || height != expected.1 {
            outcome.err(
                "E_CONTENT_ASSET",
                format!("资产 {id} 像素尺寸与裁切框不一致（不得缩放）"),
            );
        }
        let color = obj.get("color").and_then(Value::as_str).unwrap_or_default();
        if !COLORS.contains(&color) {
            outcome.err("E_CONTENT_FIELD", format!("资产 {id} color 非法：{color}"));
        }
        let source_scan = obj.get("source_scan_page").and_then(Value::as_u64).unwrap_or_default();
        if !pages.contains_key(&source_scan) {
            outcome.err(
                "E_CONTENT_PAGE",
                format!("资产 {id} source_scan_page 不存在：{source_scan}"),
            );
        }
        if obj
            .get("source_copy_id")
            .and_then(Value::as_str)
            .is_none_or(str::is_empty)
        {
            outcome.err("E_CONTENT_FIELD", format!("资产 {id} 缺少 source_copy_id"));
        }
        if let Some(file) = obj.get("file").and_then(Value::as_str) {
            if file.is_empty() {
                outcome.err("E_CONTENT_FIELD", format!("资产 {id} file 为空"));
            } else if !safe_relative(file) {
                outcome.err("E_CONTENT_ASSET", format!("资产 {id} file 路径不安全：{file}"));
            }
        }
        if status == "ok" {
            let Some(file) = obj.get("file").and_then(Value::as_str) else {
                outcome.err("E_CONTENT_ASSET", format!("资产 {id} status=ok 但缺少 file"));
                continue;
            };
            let expected_sha = obj.get("sha256").and_then(Value::as_str).unwrap_or_default();
            if !SHA256_RE.is_match(expected_sha) {
                outcome.err("E_CONTENT_FIELD", format!("资产 {id} sha256 非法"));
            }
            let expected_bytes = obj.get("bytes").and_then(Value::as_u64).unwrap_or_default();
            if expected_bytes == 0 {
                outcome.err("E_CONTENT_ASSET", format!("资产 {id} status=ok 但 bytes 为 0"));
            }
            let file_path = asset_dir.join(file);
            match sha256_file(&file_path) {
                Ok((sha, bytes)) => {
                    if sha != expected_sha {
                        outcome.err("E_CONTENT_ASSET", format!("资产 {id} 哈希不一致"));
                    }
                    if bytes != expected_bytes {
                        outcome.err("E_CONTENT_ASSET", format!("资产 {id} 字节数不一致"));
                    }
                }
                Err(err) => outcome.err(
                    "E_CONTENT_ASSET",
                    format!("资产 {id} 文件读取失败：{}（{err}）", rel(root, &file_path)),
                ),
            }
        }
    }
    assets.len()
}

fn int_array<const N: usize>(values: &[Value]) -> Option<[i64; N]> {
    if values.len() != N {
        return None;
    }
    let mut out = [0i64; N];
    for (index, value) in values.iter().enumerate() {
        let num = value.as_i64()?;
        if num < 0 {
            return None;
        }
        out[index] = num;
    }
    Some(out)
}

fn safe_relative(file: &str) -> bool {
    if file.starts_with('/') || file.starts_with('\\') {
        return false;
    }
    Path::new(file)
        .components()
        .all(|component| matches!(component, Component::Normal(_)))
}

fn validate_table(record: &ContentRecord, en_dir: &Path, volume: u8, outcome: &mut Outcome) {
    let Some(locator) = record_locator(record) else {
        return;
    };
    let file_rel = locator.0;
    let table_index = locator.1;
    let expected_prefix = format!("{}/", volume_folder(volume));
    if !safe_relative(&file_rel) || !file_rel.starts_with(&expected_prefix) {
        outcome.err(
            "E_CONTENT_TABLE",
            format!(
                "表格 {} render_locator 不在本卷 en/ 目录或路径不安全：{file_rel}",
                record.id
            ),
        );
        return;
    }
    let en_root = en_dir.parent().unwrap_or(en_dir);
    let path = en_root.join(&file_rel);
    let (Ok(canonical_file), Ok(canonical_base)) = (fs::canonicalize(&path), fs::canonicalize(en_root)) else {
        outcome.err(
            "E_CONTENT_TABLE",
            format!("表格 {} 章文件不存在或无法解析路径：{file_rel}", record.id),
        );
        return;
    };
    if !canonical_file.starts_with(&canonical_base) {
        outcome.err(
            "E_CONTENT_TABLE",
            format!("表格 {} render_locator 实际路径逃逸 en/ 目录：{file_rel}", record.id),
        );
        return;
    }
    let Ok(text) = fs::read_to_string(&canonical_file) else {
        outcome.err(
            "E_CONTENT_TABLE",
            format!("表格 {} 章文件读取失败：{file_rel}", record.id),
        );
        return;
    };
    let tables = find_markdown_tables(&text);
    let Some(table) = tables.get(table_index) else {
        outcome.err(
            "E_CONTENT_TABLE",
            format!(
                "表格 {} table_index={table_index} 超出文件表格数 {}",
                record.id,
                tables.len()
            ),
        );
        return;
    };
    let Some(table_model) = record
        .model
        .as_object()
        .and_then(|model| model.get("table_model"))
        .and_then(Value::as_object)
    else {
        return;
    };
    let rows_u64 = table_model.get("rows").and_then(Value::as_u64).unwrap_or_default();
    let cols_u64 = table_model.get("cols").and_then(Value::as_u64).unwrap_or_default();
    if rows_u64 > MAX_TABLE_DIM || cols_u64 > MAX_TABLE_DIM || rows_u64.saturating_mul(cols_u64) > MAX_TABLE_CELLS {
        outcome.err(
            "E_CONTENT_TABLE",
            format!(
                "表格 {} 尺寸 {rows_u64}×{cols_u64} 超出上限（单边 ≤{MAX_TABLE_DIM} 且总格数 ≤{MAX_TABLE_CELLS}）",
                record.id
            ),
        );
        return;
    }
    let rows = rows_u64 as usize;
    let cols = cols_u64 as usize;
    let header_rows = table_model
        .get("header_rows")
        .and_then(Value::as_u64)
        .unwrap_or_default() as usize;
    let data_rows = table.rows.len() + usize::from(header_rows == 1);
    if rows != data_rows {
        outcome.err(
            "E_CONTENT_TABLE",
            format!("表格 {} rows={rows} 与 Markdown 数据行数 {data_rows} 不一致", record.id),
        );
    }
    let markdown_cols = table
        .rows
        .iter()
        .map(Vec::len)
        .chain(std::iter::once(if header_rows == 1 { table.header.len() } else { 0 }))
        .max()
        .unwrap_or_default();
    if cols != markdown_cols {
        outcome.err(
            "E_CONTENT_TABLE",
            format!(
                "表格 {} cols={cols} 与 Markdown 最大列数 {markdown_cols} 不一致",
                record.id
            ),
        );
    }
    if header_rows == 0 || header_rows > 1 {
        if !table.header.iter().all(|cell| cell.is_empty()) {
            outcome.err(
                "E_CONTENT_TABLE",
                format!("表格 {} header_rows={header_rows} 但 Markdown 表头非空", record.id),
            );
        }
    } else {
        let mut header = table.header.clone();
        header.resize(cols, String::new());
        let model_header = model_row_texts(table_model, 0, cols);
        if model_header != header {
            outcome.err("E_CONTENT_TABLE", format!("表格 {} 表头文本与台账不一致", record.id));
        }
    }
    let model_grid = model_cell_grid(table_model);
    let markdown_grid = markdown_cell_grid(table, header_rows == 1);
    if model_grid != markdown_grid {
        let mut diffs = Vec::new();
        for (key, text) in &model_grid {
            if markdown_grid.get(key) != Some(text) {
                diffs.push(format!("台账 ({}, {}) = {text:?}", key.0, key.1));
            }
        }
        for (key, text) in &markdown_grid {
            if model_grid.get(key) != Some(text) {
                diffs.push(format!("Markdown ({}, {}) = {text:?}", key.0, key.1));
            }
        }
        let shown: Vec<&String> = diffs.iter().take(3).collect();
        outcome.err(
            "E_CONTENT_TABLE",
            format!(
                "表格 {} 非空单元格文本与台账不一致（按网格位置比较，差异 {} 处：{shown:?}）",
                record.id,
                diffs.len()
            ),
        );
    }
}

fn record_locator(record: &ContentRecord) -> Option<(String, usize)> {
    if record.locator_file.is_empty() {
        None
    } else {
        Some((record.locator_file.clone(), record.locator_index))
    }
}

fn find_markdown_tables(text: &str) -> Vec<MarkdownTable> {
    let lines: Vec<&str> = text.lines().collect();
    let mut tables = Vec::new();
    let mut index = 0usize;
    while index + 1 < lines.len() {
        if !lines[index].trim_start().starts_with('|') || !is_delimiter(lines[index + 1]) {
            index += 1;
            continue;
        }
        let header = split_table_cells(lines[index]);
        let mut rows = Vec::new();
        let mut cursor = index + 2;
        while cursor < lines.len() && lines[cursor].trim_start().starts_with('|') {
            rows.push(split_table_cells(lines[cursor]));
            cursor += 1;
        }
        tables.push(MarkdownTable { header, rows });
        index = cursor;
    }
    tables
}

fn is_delimiter(line: &str) -> bool {
    let trimmed = line.trim();
    trimmed.starts_with('|')
        && trimmed.chars().all(|ch| matches!(ch, '|' | '-' | ':' | ' ' | '\t'))
        && trimmed.contains('-')
}

fn split_table_cells(line: &str) -> Vec<String> {
    let mut text = line.trim().to_string();
    if text.starts_with('|') {
        text.remove(0);
    }
    if text.ends_with('|') {
        text.pop();
    }
    let mut cells = Vec::new();
    let mut current = String::new();
    let mut chars = text.chars().peekable();
    while let Some(ch) = chars.next() {
        if ch == '\\' && chars.peek() == Some(&'|') {
            let _ = chars.next();
            current.push('|');
        } else if ch == '|' {
            cells.push(clean_cell(&current));
            current.clear();
        } else {
            current.push(ch);
        }
    }
    cells.push(clean_cell(&current));
    cells
}

fn clean_cell(value: &str) -> String {
    let without_comments = Regex::new(r"<!--.*?-->")
        .map(|re| re.replace_all(value, "").to_string())
        .unwrap_or_else(|_| value.to_string());
    without_comments.trim().to_string()
}

struct MarkdownTable {
    header: Vec<String>,
    rows: Vec<Vec<String>>,
}

fn model_row_texts(table: &Map<String, Value>, row: u64, cols: usize) -> Vec<String> {
    let mut cells = vec![String::new(); cols];
    if let Some(values) = table.get("cells").and_then(Value::as_array) {
        for value in values {
            let Some(cell) = value.as_object() else {
                continue;
            };
            if cell.get("r").and_then(Value::as_u64) != Some(row) {
                continue;
            }
            let Some(col) = cell.get("c").and_then(Value::as_u64) else {
                continue;
            };
            let text = cell.get("text").and_then(Value::as_str).unwrap_or_default();
            if (col as usize) < cols {
                cells[col as usize] = text.to_string();
            }
        }
    }
    cells
}

/// 台账中非空单元格按网格坐标 `(r, c)` 建映射，保证列位置互换不会被当作一致。
fn model_cell_grid(table: &Map<String, Value>) -> BTreeMap<(u64, u64), String> {
    let mut grid = BTreeMap::new();
    if let Some(values) = table.get("cells").and_then(Value::as_array) {
        for value in values {
            let Some(cell) = value.as_object() else {
                continue;
            };
            let (Some(r), Some(c)) = (
                cell.get("r").and_then(Value::as_u64),
                cell.get("c").and_then(Value::as_u64),
            ) else {
                continue;
            };
            let text = cell.get("text").and_then(Value::as_str).unwrap_or_default();
            if !text.is_empty() {
                grid.insert((r, c), text.to_string());
            }
        }
    }
    grid
}

/// Markdown 表格非空单元格按网格坐标建映射；`include_header` 时表头占第 0 行。
fn markdown_cell_grid(table: &MarkdownTable, include_header: bool) -> BTreeMap<(u64, u64), String> {
    let mut grid = BTreeMap::new();
    if include_header {
        for (c, cell) in table.header.iter().enumerate() {
            if !cell.is_empty() {
                grid.insert((0, c as u64), cell.clone());
            }
        }
    }
    for (r, row) in table.rows.iter().enumerate() {
        let row_index = (r as u64) + u64::from(include_header);
        for (c, cell) in row.iter().enumerate() {
            if !cell.is_empty() {
                grid.insert((row_index, c as u64), cell.clone());
            }
        }
    }
    grid
}

fn validate_en_forbidden(en_dir: &Path, volume: u8, outcome: &mut Outcome) {
    let mut files = Vec::new();
    collect_files(en_dir, "md", &mut files);
    for file in files {
        let Ok(text) = fs::read_to_string(&file) else {
            outcome.err("E_CONTENT_EN", format!("读取 {} 失败", file.display()));
            continue;
        };
        if let Some(ch) = text.chars().find(|ch| {
            let value = *ch as u32;
            !valid_scalar(value) && !matches!(ch, '\n' | '\r' | '\t')
        }) {
            outcome.err(
                "E_CONTENT_EN",
                format!("vol{volume} {} 含禁止码位 U+{:04X}", file.display(), ch as u32),
            );
        }
        if HTML_TAG_RE.is_match(&text) {
            outcome.err("E_CONTENT_EN", format!("vol{volume} {} 含 HTML 标签", file.display()));
        }
        if TEX_CMD_RE.is_match(&text) {
            outcome.err("E_CONTENT_EN", format!("vol{volume} {} 含 TeX 命令", file.display()));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn temp_root(tag: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "thorndike-content-{tag}-{}-{}",
            std::process::id(),
            SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos()
        ));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn write_jsonl(path: &Path, values: &[Value]) {
        let mut text = String::new();
        for value in values {
            text.push_str(&serde_json::to_string(value).unwrap());
            text.push('\n');
        }
        fs::write(path, text).unwrap();
    }

    fn fixture(tag: &str) -> (PathBuf, Value) {
        let root = temp_root(tag);
        let dir = root.join("baseline/transcription/vol1");
        fs::create_dir_all(&dir).unwrap();
        let en_dir = root.join("en").join(VOLUME_FOLDERS[0]);
        fs::create_dir_all(&en_dir).unwrap();
        let assets = root.join("en/assets").join(VOLUME_FOLDERS[0]);
        fs::create_dir_all(&assets).unwrap();

        let pages = vec![json!({
            "volume": 1,
            "scan_page": 12,
            "printed_page": "12",
            "status": "ok",
            "notes": "",
            "source_sha256": "x"
        })];
        write_jsonl(&dir.join("pages.jsonl"), &pages);
        let layout = vec![json!({
            "volume": 1,
            "scan_page": 12,
            "content_types": ["table"],
            "content_status": "ok",
            "content_regions": [{
                "region_id": "c12-01",
                "type": "table",
                "subtype": "T0",
                "bbox_px": [0, 0, 10, 10],
                "rotation": 0,
                "reading_order": 0,
                "caption_ref": "",
                "content_ref": "v1-p12-c01",
                "asset_ref": "",
                "status": "ok",
                "notes": ""
            }]
        })];
        write_jsonl(&dir.join("layout.jsonl"), &layout);
        let content = vec![json!({
            "content_id": "v1-p12-c01",
            "volume": 1,
            "scan_page": 12,
            "printed_page": "12",
            "region_id": "c12-01",
            "type": "table",
            "subtype": "T0",
            "render_mode": "markdown_grid",
            "status": "ok",
            "languages": ["en"],
            "scripts": ["Latn"],
            "render_locator": {"file": format!("{}/01.md", VOLUME_FOLDERS[0]), "table_index": 0},
            "model": {"table_model": {
                "rows": 1,
                "cols": 2,
                "header_rows": 0,
                "cells": [
                    {"r": 0, "c": 0, "rowspan": 1, "colspan": 1, "text": "A", "cell_kind": "text"},
                    {"r": 0, "c": 1, "rowspan": 1, "colspan": 1, "text": "B", "cell_kind": "text"}
                ],
                "rules": "grid",
                "caption": "",
                "notes": [],
                "page_break": []
            }},
            "evidence": ["test"],
            "notes": ""
        })];
        write_jsonl(&dir.join("content.jsonl"), &content);
        write_jsonl(&dir.join("characters.jsonl"), &[]);
        fs::write(en_dir.join("01.md"), "# T\n\n|  |  |\n| --- | --- |\n| A | B |\n").unwrap();
        fs::write(
            assets.join("manifest.json"),
            r#"{"schema":"content-forms/assets-manifest/1","volume":1,"assets":[]}"#,
        )
        .unwrap();
        (root, content[0].clone())
    }

    #[test]
    fn accepts_valid_minimal_fixture() {
        let (root, _) = fixture("valid");
        let outcome = check_volume(&root, 1).unwrap();
        assert!(outcome.is_ok(), "{:?}", outcome.errors);
        assert_eq!(outcome.data["tables"], 1);
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn rejects_missing_content_ref() {
        let (root, _) = fixture("ref");
        let dir = root.join("baseline/transcription/vol1");
        let mut layout = Vec::new();
        for line in fs::read_to_string(dir.join("layout.jsonl")).unwrap().lines() {
            let mut value: Value = serde_json::from_str(line).unwrap();
            value["content_regions"][0]["content_ref"] = json!("v1-p12-c99");
            layout.push(value);
        }
        write_jsonl(&dir.join("layout.jsonl"), &layout);
        let outcome = check_volume(&root, 1).unwrap();
        assert!(!outcome.is_ok());
        assert!(outcome.errors.iter().any(|e| e.code == "E_CONTENT_REF"));
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn rejects_bad_codepoint_and_table_count() {
        let (root, _) = fixture("bad");
        let dir = root.join("baseline/transcription/vol1");
        write_jsonl(
            &dir.join("characters.jsonl"),
            &[json!({
                "char_id": "v1-uE000",
                "codepoint": "U+E000",
                "name": "PRIVATE USE",
                "block": "Private Use Area",
                "category": "symbol",
                "occurrences": {"count": 1, "refs": ["v1-p12-c01"]},
                "encoded": true,
                "status": "ok"
            })],
        );
        let outcome = check_volume(&root, 1).unwrap();
        assert!(!outcome.is_ok());
        assert!(outcome.errors.iter().any(|e| e.code == "E_CONTENT_CHAR"));
        let _ = fs::remove_dir_all(&root);
    }

    fn rewrite_first(path: &Path, mutate: impl FnOnce(&mut Value)) {
        let values: Vec<Value> = fs::read_to_string(path)
            .unwrap()
            .lines()
            .filter(|line| !line.trim().is_empty())
            .map(|line| serde_json::from_str(line).unwrap())
            .collect();
        let mut values = values;
        mutate(&mut values[0]);
        write_jsonl(path, &values);
    }

    #[test]
    fn rejects_bad_layout_and_record_fields() {
        let (root, _) = fixture("bad-fields");
        let dir = root.join("baseline/transcription/vol1");
        rewrite_first(&dir.join("layout.jsonl"), |value| {
            value["content_types"] = json!(["table", "table"]);
            value["content_status"] = json!("ok");
            value["content_regions"][0]["bbox_px"] = json!([0, 0, 0, 10]);
            value["content_regions"][0]["rotation"] = json!(45);
            value["content_regions"][0]["reading_order"] = json!(1);
            value["content_regions"][0]["status"] = json!("pending");
        });
        rewrite_first(&dir.join("content.jsonl"), |value| {
            value["content_id"] = json!("bad");
            value["scan_page"] = json!(99);
            value["region_id"] = json!("c99-01");
            value["type"] = json!("figure");
            value["render_mode"] = json!("html");
            value["status"] = json!("pending");
            value["languages"] = json!([]);
            value["scripts"] = json!(["Latn1"]);
            value["evidence"] = json!([]);
        });
        let outcome = check_volume(&root, 1).unwrap();
        assert!(!outcome.is_ok());
        for code in ["E_CONTENT_FIELD", "E_CONTENT_PAGE", "E_CONTENT_REF"] {
            assert!(outcome.errors.iter().any(|e| e.code == code), "missing {code}");
        }
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn rejects_bad_table_and_manifest_fields() {
        let (root, _) = fixture("bad-table-asset");
        let dir = root.join("baseline/transcription/vol1");
        rewrite_first(&dir.join("content.jsonl"), |value| {
            value["model"]["table_model"]["rows"] = json!(0);
            value["model"]["table_model"]["header_rows"] = json!(5);
            value["model"]["table_model"]["cells"][0]["r"] = json!(99);
            value["model"]["table_model"]["cells"][0]["cell_kind"] = json!("bogus");
        });
        let assets = root.join("en/assets").join(VOLUME_FOLDERS[0]);
        fs::write(
            assets.join("manifest.json"),
            r#"{"schema":"bad","volume":2,"assets":[{"asset_id":"bad","pixel_width":0,"pixel_height":0,"crop_box_px":[0,0,0,0],"source_page_px":[10,10],"source_scan_page":99,"source_copy_id":"","rotation":45,"color":"cmyk","rights":"withheld","status":"ok","sha256":"bad","bytes":0,"file":"../x.png"}]}"#,
        )
        .unwrap();
        let outcome = check_volume(&root, 1).unwrap();
        assert!(!outcome.is_ok());
        for code in [
            "E_CONTENT_TABLE",
            "E_CONTENT_FIELD",
            "E_CONTENT_ASSET",
            "E_CONTENT_PAGE",
        ] {
            assert!(outcome.errors.iter().any(|e| e.code == code), "missing {code}");
        }
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn rejects_bad_character_fields_and_tex() {
        let (root, _) = fixture("bad-char");
        let dir = root.join("baseline/transcription/vol1");
        write_jsonl(
            &dir.join("characters.jsonl"),
            &[json!({
                "char_id": "bad",
                "codepoint": "U+D800",
                "name": "",
                "block": "",
                "category": "bogus",
                "occurrences": {"count": 0, "refs": []},
                "encoded": true,
                "status": "unencoded"
            })],
        );
        fs::write(
            root.join("en").join(VOLUME_FOLDERS[0]).join("01.md"),
            "# T\n\n\\(x\\)\n",
        )
        .unwrap();
        let outcome = check_volume(&root, 1).unwrap();
        assert!(!outcome.is_ok());
        assert!(outcome.errors.iter().any(|e| e.code == "E_CONTENT_CHAR"));
        assert!(outcome.errors.iter().any(|e| e.code == "E_CONTENT_EN"));
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn accepts_figure_formula_symbol_fixture() {
        let root = temp_root("forms");
        let dir = root.join("baseline/transcription/vol1");
        fs::create_dir_all(&dir).unwrap();
        let en_dir = root.join("en").join(VOLUME_FOLDERS[0]);
        fs::create_dir_all(&en_dir).unwrap();
        let assets = root.join("en/assets").join(VOLUME_FOLDERS[0]);
        fs::create_dir_all(&assets).unwrap();
        let asset_name = "v1-p13-f01.png";
        let asset_path = assets.join(asset_name);
        fs::write(&asset_path, b"fake-png-bytes").unwrap();
        let (sha, bytes) = sha256_file(&asset_path).unwrap();

        write_jsonl(
            &dir.join("pages.jsonl"),
            &[json!({
                "volume": 1,
                "scan_page": 13,
                "printed_page": "13",
                "status": "ok",
                "notes": "",
                "source_sha256": "x"
            })],
        );
        write_jsonl(
            &dir.join("layout.jsonl"),
            &[json!({
                "volume": 1,
                "scan_page": 13,
                "content_types": ["figure", "formula", "symbol_run"],
                "content_status": "ok",
                "content_regions": [
                    {"region_id": "c13-01", "type": "figure", "subtype": "plate", "bbox_px": [0,0,10,10], "rotation": 0, "reading_order": 0, "caption_ref": "", "content_ref": "v1-p13-c01", "asset_ref": "v1-p13-f01", "status": "ok", "notes": ""},
                    {"region_id": "c13-02", "type": "formula", "subtype": "inline", "bbox_px": [10,0,20,10], "rotation": 0, "reading_order": 1, "caption_ref": "", "content_ref": "v1-p13-c02", "asset_ref": "", "status": "ok", "notes": ""},
                    {"region_id": "c13-03", "type": "symbol_run", "subtype": "alchemical", "bbox_px": [20,0,30,10], "rotation": 0, "reading_order": 2, "caption_ref": "", "content_ref": "v1-p13-c03", "asset_ref": "", "status": "ok", "notes": ""}
                ]
            })],
        );
        write_jsonl(
            &dir.join("content.jsonl"),
            &[
                json!({
                    "content_id": "v1-p13-c01", "volume": 1, "scan_page": 13, "printed_page": "13", "region_id": "c13-01",
                    "type": "figure", "subtype": "plate", "render_mode": "image_link", "status": "ok",
                    "languages": ["en"], "scripts": ["Latn"],
                    "model": {"figure_model": {"asset_id": "v1-p13-f01", "foldout": false}},
                    "evidence": ["test"], "notes": ""
                }),
                json!({
                    "content_id": "v1-p13-c02", "volume": 1, "scan_page": 13, "printed_page": "13", "region_id": "c13-02",
                    "type": "formula", "subtype": "inline", "render_mode": "inline_text", "status": "ok",
                    "languages": ["en"], "scripts": ["Latn"],
                    "model": {"formula_model": {"printed_form": "x²+1", "layout": "inline", "tex": "", "auxiliary": false, "figure_positions": []}},
                    "evidence": ["test"], "notes": ""
                }),
                json!({
                    "content_id": "v1-p13-c03", "volume": 1, "scan_page": 13, "printed_page": "13", "region_id": "c13-03",
                    "type": "symbol_run", "subtype": "alchemical", "render_mode": "inline_text", "status": "ok",
                    "languages": ["und"], "scripts": ["Zsym"],
                    "model": {"symbol_model": {"codepoints": ["U+1F700"], "reading": "⚗", "order": [0]}},
                    "evidence": ["test"], "notes": ""
                }),
            ],
        );
        write_jsonl(
            &dir.join("characters.jsonl"),
            &[json!({
                "char_id": "v1-u1F700",
                "codepoint": "U+1F700",
                "name": "ALCHEMICAL SYMBOL FOR QUICKLIME",
                "block": "Alchemical Symbols",
                "category": "symbol",
                "occurrences": {"count": 1, "refs": ["v1-p13-c03"]},
                "encoded": true,
                "status": "ok"
            })],
        );
        fs::write(
            en_dir.join("13.md"),
            "# T\n\n![](../assets/Volume_I_The_First_Thirteen_Centuries_of_Our_Era/v1-p13-f01.png)\n\nx²+1 ⚗\n",
        )
        .unwrap();
        fs::write(
            assets.join("manifest.json"),
            serde_json::to_string(&json!({
                "schema": "content-forms/assets-manifest/1",
                "volume": 1,
                "assets": [{
                    "asset_id": "v1-p13-f01",
                    "file": asset_name,
                    "sha256": sha,
                    "bytes": bytes,
                    "pixel_width": 1,
                    "pixel_height": 1,
                    "crop_box_px": [0, 0, 1, 1],
                    "source_page_px": [10, 10],
                    "source_scan_page": 13,
                    "source_copy_id": "test",
                    "rotation": 0,
                    "color": "monochrome",
                    "rights": "pd-cn",
                    "status": "ok"
                }]
            }))
            .unwrap(),
        )
        .unwrap();
        let outcome = check_volume(&root, 1).unwrap();
        assert!(outcome.is_ok(), "{:?}", outcome.errors);
        assert_eq!(outcome.data["assets"], 1);
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn rejects_html_and_control_in_en() {
        let (root, _) = fixture("en");
        fs::write(
            root.join("en").join(VOLUME_FOLDERS[0]).join("01.md"),
            "# T\n\n<sup>2</sup>\u{0007}\n",
        )
        .unwrap();
        let outcome = check_volume(&root, 1).unwrap();
        assert!(!outcome.is_ok());
        assert!(outcome.errors.iter().any(|e| e.code == "E_CONTENT_EN"));
        let _ = fs::remove_dir_all(&root);
    }

    fn has_code(outcome: &Outcome, code: &str) -> bool {
        outcome.errors.iter().any(|e| e.code == code)
    }

    fn has_message(outcome: &Outcome, needle: &str) -> bool {
        outcome.errors.iter().any(|e| e.message.contains(needle))
    }

    fn check(root: &Path) -> Outcome {
        check_volume(root, 1).unwrap()
    }

    fn set_single_record(root: &Path, kind: &str, subtype: &str, status: &str, model: Value) {
        let dir = root.join("baseline/transcription/vol1");
        let render_mode = match kind {
            "table" => "markdown_grid",
            "figure" | "music" => "image_link",
            _ => "inline_text",
        };
        write_jsonl(
            &dir.join("layout.jsonl"),
            &[json!({
                "volume": 1, "scan_page": 12, "content_types": [kind], "content_status": status,
                "content_regions": [{
                    "region_id": "c12-01", "type": kind, "subtype": subtype, "bbox_px": [0,0,10,10],
                    "rotation": 0, "reading_order": 0, "caption_ref": "",
                    "content_ref": "v1-p12-c01", "asset_ref": "", "status": status, "notes": ""
                }]
            })],
        );
        write_jsonl(
            &dir.join("content.jsonl"),
            &[json!({
                "content_id": "v1-p12-c01", "volume": 1, "scan_page": 12, "printed_page": "12",
                "region_id": "c12-01", "type": kind, "subtype": subtype, "render_mode": render_mode,
                "status": status, "languages": ["en"], "scripts": ["Latn"],
                "model": model, "evidence": ["test"], "notes": ""
            })],
        );
    }

    fn asset_root(tag: &str) -> PathBuf {
        let root = temp_root(tag);
        let dir = root.join("baseline/transcription/vol1");
        fs::create_dir_all(&dir).unwrap();
        let en_dir = root.join("en").join(VOLUME_FOLDERS[0]);
        fs::create_dir_all(&en_dir).unwrap();
        let assets = root.join("en/assets").join(VOLUME_FOLDERS[0]);
        fs::create_dir_all(&assets).unwrap();
        let name = "v1-p13-f01.png";
        let path = assets.join(name);
        fs::write(&path, b"fake-bytes").unwrap();
        let (sha, bytes) = sha256_file(&path).unwrap();
        write_jsonl(
            &dir.join("pages.jsonl"),
            &[json!({"volume":1,"scan_page":13,"printed_page":"13","status":"ok","notes":"","source_sha256":"x"})],
        );
        write_jsonl(
            &dir.join("layout.jsonl"),
            &[json!({
                "volume": 1, "scan_page": 13, "content_types": ["figure"], "content_status": "ok",
                "content_regions": [{
                    "region_id": "c13-01", "type": "figure", "subtype": "plate", "bbox_px": [0,0,10,10],
                    "rotation": 0, "reading_order": 0, "caption_ref": "",
                    "content_ref": "v1-p13-c01", "asset_ref": "v1-p13-f01", "status": "ok", "notes": ""
                }]
            })],
        );
        write_jsonl(
            &dir.join("content.jsonl"),
            &[json!({
                "content_id": "v1-p13-c01", "volume": 1, "scan_page": 13, "printed_page": "13",
                "region_id": "c13-01", "type": "figure", "subtype": "plate", "render_mode": "image_link",
                "status": "ok", "languages": ["en"], "scripts": ["Latn"],
                "model": {"figure_model": {"asset_id": "v1-p13-f01", "foldout": false}},
                "evidence": ["test"], "notes": ""
            })],
        );
        write_jsonl(&dir.join("characters.jsonl"), &[]);
        fs::write(en_dir.join("13.md"), "# T\n\n![](../assets/x.png)\n").unwrap();
        fs::write(
            assets.join("manifest.json"),
            serde_json::to_string(&json!({
                "schema": "content-forms/assets-manifest/1",
                "volume": 1,
                "assets": [{
                    "asset_id": "v1-p13-f01", "file": name, "sha256": sha, "bytes": bytes,
                    "pixel_width": 1, "pixel_height": 1, "crop_box_px": [0,0,1,1],
                    "source_page_px": [10,10], "source_scan_page": 13, "source_copy_id": "test",
                    "rotation": 0, "color": "monochrome", "rights": "pd-cn", "status": "ok"
                }]
            }))
            .unwrap(),
        )
        .unwrap();
        root
    }

    fn manifest_case(tag: &str, mutate: impl FnOnce(&mut Value)) -> Outcome {
        let root = asset_root(tag);
        let path = root.join("en/assets").join(VOLUME_FOLDERS[0]).join("manifest.json");
        let mut value: Value = serde_json::from_str(&fs::read_to_string(&path).unwrap()).unwrap();
        mutate(&mut value);
        fs::write(&path, serde_json::to_string(&value).unwrap()).unwrap();
        let outcome = check(&root);
        let _ = fs::remove_dir_all(&root);
        outcome
    }

    fn manifest_err(tag: &str, mutate: impl FnOnce(&mut Value), needles: &[&str]) {
        let outcome = manifest_case(tag, mutate);
        assert!(!outcome.is_ok(), "case {tag} 应报错");
        for needle in needles {
            assert!(
                has_message(&outcome, needle),
                "case {tag} 缺 {needle}：{:?}",
                outcome.errors
            );
        }
    }

    #[test]
    fn run_dispatch_aggregate_and_missing() {
        let (root, _) = fixture("run");
        assert!(matches!(
            run(&ContentWhat::Check { volume: Some(0) }, &root),
            Err(AppError::Data(_))
        ));
        let outcome = run(&ContentWhat::Check { volume: None }, &root).unwrap();
        assert!(outcome.is_ok(), "{:?}", outcome.errors);
        assert_eq!(outcome.data["volumes"], json!([1]));
        let empty = temp_root("run-empty");
        assert!(matches!(
            run(&ContentWhat::Check { volume: None }, &empty),
            Err(AppError::Missing(_))
        ));
        let _ = fs::remove_dir_all(&root);
        let _ = fs::remove_dir_all(&empty);
    }

    #[test]
    fn rejects_missing_inputs_and_en_dir() {
        let (root, _) = fixture("missing-input");
        fs::remove_file(root.join("baseline/transcription/vol1/pages.jsonl")).unwrap();
        assert!(matches!(check_volume(&root, 1), Err(AppError::Missing(_))));
        let _ = fs::remove_dir_all(&root);

        let (root, _) = fixture("missing-en");
        fs::remove_dir_all(root.join("en").join(VOLUME_FOLDERS[0])).unwrap();
        assert!(matches!(check_volume(&root, 1), Err(AppError::Missing(_))));
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn rejects_bad_pages_and_layout() {
        let (root, _) = fixture("bad-page-layout");
        let dir = root.join("baseline/transcription/vol1");
        let pages = vec![
            json!({"volume":1,"scan_page":12,"printed_page":"12","status":"ok"}),
            json!({"volume":1,"scan_page":12,"printed_page":"12","status":"ok"}),
            json!(7),
            json!({"volume":1,"scan_page":0,"printed_page":"0","status":"ok"}),
            json!({"volume":1,"scan_page":13,"status":"ok"}),
        ];
        write_jsonl(&dir.join("pages.jsonl"), &pages);

        let region = |id: &str, kind: &str, status: &str| {
            json!({
                "region_id": id, "type": kind, "subtype": "T0", "bbox_px": [0,0,10,10],
                "rotation": 0, "reading_order": 0, "caption_ref": "",
                "content_ref": "v1-p12-c01", "asset_ref": "", "status": status, "notes": ""
            })
        };
        let layout = vec![
            json!({
                "volume": 1, "scan_page": 12,
                "content_types": ["table", "figure", "table", "map", 5],
                "content_status": "bogus",
                "content_regions": [
                    region("c12-01", "table", "ok"),
                    region("c12-01", "table", "ok"),
                    region("c12-02", "table", "bogus"),
                    region("c12-03", "map", "ok"),
                    {"region_id": "bad", "type": "table", "subtype": "T0", "bbox_px": [0,0,10], "rotation": 45, "reading_order": 0, "content_ref": "", "status": "ok"},
                    7
                ]
            }),
            json!({"volume": 1, "scan_page": 99, "content_types": [], "content_status": "ok", "content_regions": []}),
            json!({"volume": 1, "content_types": [], "content_status": "ok", "content_regions": []}),
            json!({"volume": 1, "scan_page": 12, "content_types": ["table"], "content_status": "not_applicable",
                   "content_regions": [region("c12-04", "table", "ok")]}),
            json!({"volume": 1, "scan_page": 12, "content_types": ["table"], "content_status": "ok",
                   "content_regions": [region("c12-05", "table", "pending")]}),
            json!({"volume": 1, "scan_page": 12, "content_types": [], "content_status": "ok"}),
            json!({"volume": 1, "scan_page": 12, "content_status": "ok", "content_regions": []}),
        ];
        write_jsonl(&dir.join("layout.jsonl"), &layout);
        let outcome = check(&root);
        assert!(!outcome.is_ok());
        for code in ["E_CONTENT_FIELD", "E_CONTENT_PAGE", "E_CONTENT_REF"] {
            assert!(has_code(&outcome, code), "缺 {code}：{:?}", outcome.errors);
        }
        assert!(has_message(&outcome, "重复 scan_page=12"));
        assert!(has_message(&outcome, "printed_page"));
        assert!(has_message(&outcome, "缺少 content_regions"));
        assert!(has_message(&outcome, "未知内容类型：map"));
        assert!(has_message(&outcome, "reading_order"));
        assert!(has_message(&outcome, "bbox_px"));
        assert!(has_message(&outcome, "类型集合不一致"));
        assert!(has_message(&outcome, "not_applicable 但有区域"));
        assert!(has_message(&outcome, "content_status=ok 但区域 status=pending"));
        assert!(has_message(&outcome, "缺少 layout 记录"));
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn rejects_record_mismatches_and_duplicates() {
        let (root, _) = fixture("record-mismatch");
        let dir = root.join("baseline/transcription/vol1");
        rewrite_first(&dir.join("layout.jsonl"), |value| {
            value["content_regions"][0]["asset_ref"] = json!("v1-p12-f01");
        });
        let base = json!({
            "content_id": "v1-p12-c01", "volume": 1, "scan_page": 12, "printed_page": "99",
            "region_id": "c12-02", "type": "figure", "subtype": "T1", "render_mode": "inline_text",
            "status": "pending", "languages": ["en"], "scripts": ["Latn"],
            "model": {"figure_model": {}}, "evidence": ["test"], "notes": ""
        });
        write_jsonl(
            &dir.join("content.jsonl"),
            &[
                base.clone(),
                base,
                json!({"content_id": "v1-p12-c02", "volume": 1, "scan_page": 12}),
            ],
        );
        let outcome = check(&root);
        assert!(!outcome.is_ok());
        assert!(has_message(&outcome, "printed_page 与 pages.jsonl 不一致"));
        assert!(has_message(&outcome, "region_id 不存在"));
        assert!(has_message(&outcome, "的页／区域不一致"));
        assert!(has_message(&outcome, "type/subtype 不一致"));
        assert!(has_message(&outcome, "status=pending"));
        assert!(has_message(&outcome, "无资产记录却含 asset_ref"));
        assert!(has_message(&outcome, "content_id 重复"));
        assert!(has_message(&outcome, "缺少 model 对象"));
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn rejects_formula_and_chemical_models() {
        let (root, _) = fixture("model-empty");
        set_single_record(&root, "formula", "inline", "ok", json!({}));
        let outcome = check(&root);
        assert!(has_message(&outcome, "缺少 formula_model"));
        let _ = fs::remove_dir_all(&root);

        let (root, _) = fixture("model-formula");
        set_single_record(
            &root,
            "formula",
            "inline",
            "ok",
            json!({"formula_model": {"printed_form": "", "layout": "bogus", "tex": "x", "auxiliary": false, "figure_positions": "bad"}}),
        );
        let outcome = check(&root);
        assert!(has_message(&outcome, "printed_form 不得为空"));
        assert!(has_message(&outcome, "layout 非法"));
        assert!(has_message(&outcome, "auxiliary 不为 true"));
        assert!(has_message(&outcome, "figure_positions 须为数组"));
        let _ = fs::remove_dir_all(&root);

        let (root, _) = fixture("model-positions");
        set_single_record(
            &root,
            "formula",
            "inline",
            "ok",
            json!({"formula_model": {"printed_form": "x", "layout": "inline", "figure_positions": [1, {"position": "middle"}]}}),
        );
        let outcome = check(&root);
        assert!(has_message(&outcome, "figure_positions 项须为对象"));
        assert!(has_message(&outcome, "缺少 text"));
        assert!(has_message(&outcome, "position 非法"));
        let _ = fs::remove_dir_all(&root);

        let (root, _) = fixture("model-formula-ok");
        set_single_record(
            &root,
            "formula",
            "inline",
            "ok",
            json!({"formula_model": {"printed_form": "x", "layout": "inline", "figure_positions": [], "tex": "", "auxiliary": false}}),
        );
        assert!(check(&root).is_ok());
        let _ = fs::remove_dir_all(&root);

        let (root, _) = fixture("model-chemical-empty");
        set_single_record(&root, "chemical", "reaction", "ok", json!({}));
        assert!(has_message(&check(&root), "缺少 chemical_model"));
        let _ = fs::remove_dir_all(&root);

        let (root, _) = fixture("model-chemical");
        set_single_record(
            &root,
            "chemical",
            "reaction",
            "ok",
            json!({"chemical_model": {"printed_form": "", "formula_class": "bogus", "figure_positions": [{"text": "2", "position": "superior"}]}}),
        );
        let outcome = check(&root);
        assert!(has_message(&outcome, "printed_form 不得为空"));
        assert!(has_message(&outcome, "formula_class 非法"));
        let _ = fs::remove_dir_all(&root);

        let (root, _) = fixture("model-chemical-ok");
        set_single_record(
            &root,
            "chemical",
            "reaction",
            "ok",
            json!({"chemical_model": {"printed_form": "2H2+O2", "formula_class": "reaction", "figure_positions": []}}),
        );
        assert!(check(&root).is_ok());
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn rejects_symbol_models() {
        let (root, _) = fixture("symbol-empty");
        set_single_record(&root, "symbol_run", "alchemical", "ok", json!({}));
        assert!(has_message(&check(&root), "缺少 symbol_model"));
        let _ = fs::remove_dir_all(&root);

        let (root, _) = fixture("symbol-nocp");
        set_single_record(&root, "symbol_run", "alchemical", "ok", json!({"symbol_model": {}}));
        assert!(has_message(&check(&root), "缺少 codepoints"));
        let _ = fs::remove_dir_all(&root);

        let (root, _) = fixture("symbol-emptycp");
        set_single_record(
            &root,
            "symbol_run",
            "alchemical",
            "ok",
            json!({"symbol_model": {"codepoints": [], "reading": "x"}}),
        );
        assert!(has_message(&check(&root), "codepoints 不得为空"));
        let _ = fs::remove_dir_all(&root);

        let (root, _) = fixture("symbol-badcp");
        set_single_record(
            &root,
            "symbol_run",
            "alchemical",
            "ok",
            json!({"symbol_model": {"codepoints": [5, "U+ZZZZ", "U+E000", "U+0041"], "reading": ""}}),
        );
        let outcome = check(&root);
        assert!(has_message(&outcome, "codepoints 含非字符串"));
        assert!(has_message(&outcome, "码位非法：U+ZZZZ"));
        assert!(has_message(&outcome, "码位非法：U+E000"));
        assert!(has_message(&outcome, "缺少 reading"));
        assert!(has_message(&outcome, "未在 characters.jsonl 登记"));
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn rejects_figure_models_and_missing_assets() {
        let (root, _) = fixture("figure-empty");
        set_single_record(&root, "figure", "plate", "ok", json!({}));
        let outcome = check(&root);
        assert!(has_message(&outcome, "缺少 figure_model"));
        assert!(has_message(&outcome, "缺少 asset_id"));
        let _ = fs::remove_dir_all(&root);

        let (root, _) = fixture("figure-bad");
        set_single_record(
            &root,
            "figure",
            "plate",
            "pending",
            json!({"figure_model": {"parts": "x", "labels": [1], "foldout": "no"}}),
        );
        let outcome = check(&root);
        assert!(has_message(&outcome, "parts 非法"));
        assert!(has_message(&outcome, "labels 非法"));
        assert!(has_message(&outcome, "foldout 非法"));
        let _ = fs::remove_dir_all(&root);

        let root = asset_root("figure-manifest");
        fs::remove_file(root.join("en/assets").join(VOLUME_FOLDERS[0]).join("manifest.json")).unwrap();
        assert!(has_message(&check(&root), "缺少资产 manifest"));
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn rejects_table_models() {
        let cases: Vec<(&str, Value, &str)> = vec![
            (
                "rows",
                json!({"table_model": {"rows": 0, "cols": 2, "header_rows": 2, "cells": []}}),
                "rows/cols 必须 ≥1",
            ),
            (
                "header",
                json!({"table_model": {"rows": 1, "cols": 2, "header_rows": 2, "cells": [{"r":0,"c":0,"text":"A","cell_kind":"text"}]}}),
                "header_rows 超过 rows",
            ),
            (
                "empty-cells",
                json!({"table_model": {"rows": 1, "cols": 2, "header_rows": 0, "cells": []}}),
                "cells 不得为空",
            ),
            (
                "cell-obj",
                json!({"table_model": {"rows": 1, "cols": 2, "header_rows": 0, "cells": [1]}}),
                "须为对象",
            ),
            (
                "span",
                json!({"table_model": {"rows": 1, "cols": 2, "header_rows": 0, "cells": [{"r":0,"c":0,"rowspan":0,"text":"A","cell_kind":"text"}]}}),
                "坐标或跨度非法",
            ),
            (
                "bounds",
                json!({"table_model": {"rows": 1, "cols": 2, "header_rows": 0, "cells": [{"r":0,"c":0,"rowspan":5,"text":"A","cell_kind":"text"}]}}),
                "超出 rows/cols",
            ),
            (
                "overlap",
                json!({"table_model": {"rows": 1, "cols": 2, "header_rows": 0, "cells": [
                {"r":0,"c":0,"rowspan":1,"colspan":1,"text":"A","cell_kind":"text"},
                {"r":0,"c":0,"rowspan":1,"colspan":1,"text":"B","cell_kind":"text"}]}}),
                "重叠",
            ),
            (
                "text",
                json!({"table_model": {"rows": 1, "cols": 2, "header_rows": 0, "cells": [{"r":0,"c":0,"cell_kind":"text"}]}}),
                "缺少 text",
            ),
            (
                "kind",
                json!({"table_model": {"rows": 1, "cols": 2, "header_rows": 0, "cells": [{"r":0,"c":0,"text":"A","cell_kind":"bogus"}]}}),
                "cell_kind 非法",
            ),
            (
                "lines",
                json!({"table_model": {"rows": 1, "cols": 2, "header_rows": 0, "cells": [{"r":0,"c":0,"text":"A","cell_kind":"text","cell_lines":5}]}}),
                "cell_lines 非法",
            ),
        ];
        for (tag, model, needle) in cases {
            let (root, _) = fixture(tag);
            rewrite_first(&root.join("baseline/transcription/vol1/content.jsonl"), |value| {
                value["model"] = model.clone();
            });
            let outcome = check(&root);
            assert!(
                has_message(&outcome, needle),
                "case {tag} 缺 {needle}：{:?}",
                outcome.errors
            );
            let _ = fs::remove_dir_all(&root);
        }

        let (root, _) = fixture("no-locator");
        rewrite_first(&root.join("baseline/transcription/vol1/content.jsonl"), |value| {
            value["model"] = json!({});
            value.as_object_mut().unwrap().remove("render_locator");
        });
        let outcome = check(&root);
        assert!(has_message(&outcome, "缺少 table_model"));
        assert!(has_message(&outcome, "缺少 render_locator"));
        let _ = fs::remove_dir_all(&root);

        // `pending` 表格（尚未渲染）允许缺 `render_locator`；`ok` 表格不允许。
        let (root, _) = fixture("pending-no-locator");
        rewrite_first(&root.join("baseline/transcription/vol1/content.jsonl"), |value| {
            value.as_object_mut().unwrap().remove("render_locator");
            value["status"] = json!("pending");
        });
        rewrite_first(&root.join("baseline/transcription/vol1/layout.jsonl"), |value| {
            if let Some(regions) = value["content_regions"].as_array_mut() {
                for region in regions {
                    region["status"] = json!("pending");
                }
            }
            value["content_status"] = json!("pending");
        });
        let outcome = check(&root);
        assert!(
            !has_message(&outcome, "缺少 render_locator"),
            "pending 表格不应要求 render_locator：{:?}",
            outcome.errors
        );
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn rejects_table_markdown_mismatches() {
        let (root, _) = fixture("table-locator-volume");
        rewrite_first(&root.join("baseline/transcription/vol1/content.jsonl"), |value| {
            value["render_locator"]["file"] = json!(format!("{}/01.md", VOLUME_FOLDERS[1]));
        });
        assert!(has_message(&check(&root), "不在本卷 en/ 目录"));
        let _ = fs::remove_dir_all(&root);

        let (root, _) = fixture("table-locator-missing");
        rewrite_first(&root.join("baseline/transcription/vol1/content.jsonl"), |value| {
            value["render_locator"]["file"] = json!(format!("{}/02.md", VOLUME_FOLDERS[0]));
        });
        assert!(has_message(&check(&root), "章文件不存在"));
        let _ = fs::remove_dir_all(&root);

        let (root, _) = fixture("table-index");
        rewrite_first(&root.join("baseline/transcription/vol1/content.jsonl"), |value| {
            value["render_locator"]["table_index"] = json!(3);
        });
        assert!(has_message(&check(&root), "超出文件表格数"));
        let _ = fs::remove_dir_all(&root);

        let (root, _) = fixture("table-rows");
        fs::write(
            root.join("en").join(VOLUME_FOLDERS[0]).join("01.md"),
            "# T\n\n|  |  |\n| --- | --- |\n| A | B |\n| C | D |\n",
        )
        .unwrap();
        assert!(has_message(&check(&root), "数据行数 2 不一致"));
        let _ = fs::remove_dir_all(&root);

        let (root, _) = fixture("table-cols");
        fs::write(
            root.join("en").join(VOLUME_FOLDERS[0]).join("01.md"),
            "# T\n\n|  |  |\n| --- | --- |\n| A | B | C |\n",
        )
        .unwrap();
        assert!(has_message(&check(&root), "最大列数 3 不一致"));
        let _ = fs::remove_dir_all(&root);

        let (root, _) = fixture("table-header");
        rewrite_first(&root.join("baseline/transcription/vol1/content.jsonl"), |value| {
            value["model"]["table_model"]["rows"] = json!(2);
            value["model"]["table_model"]["header_rows"] = json!(1);
            value["model"]["table_model"]["cells"][1] = json!({"r":1,"c":0,"text":"C","cell_kind":"text"});
        });
        fs::write(
            root.join("en").join(VOLUME_FOLDERS[0]).join("01.md"),
            "# T\n\n| X | Y |\n| --- | --- |\n| C |  |\n",
        )
        .unwrap();
        let outcome = check(&root);
        assert!(has_message(&outcome, "表头文本与台账不一致"));
        assert!(has_message(&outcome, "非空单元格文本与台账不一致"));
        let _ = fs::remove_dir_all(&root);

        let (root, _) = fixture("table-header-nonempty");
        fs::write(
            root.join("en").join(VOLUME_FOLDERS[0]).join("01.md"),
            "# T\n\n| X | Y |\n| --- | --- |\n| A | B |\n",
        )
        .unwrap();
        assert!(has_message(&check(&root), "但 Markdown 表头非空"));
        let _ = fs::remove_dir_all(&root);

        let (root, _) = fixture("table-pipe");
        rewrite_first(&root.join("baseline/transcription/vol1/content.jsonl"), |value| {
            value["model"]["table_model"]["cells"][0]["text"] = json!("A|B");
        });
        fs::write(
            root.join("en").join(VOLUME_FOLDERS[0]).join("01.md"),
            "# T\n\n|  |  |\n| :--- | ---: |\n| A\\|B | B |\n\n<!-- p.12 -->\n\n|  |  |\n| --- | --- |\n| A | B |\n",
        )
        .unwrap();
        let outcome = check(&root);
        assert!(outcome.is_ok(), "{:?}", outcome.errors);
        let _ = fs::remove_dir_all(&root);

        let (root, _) = fixture("table-second");
        rewrite_first(&root.join("baseline/transcription/vol1/content.jsonl"), |value| {
            value["render_locator"]["table_index"] = json!(1);
        });
        fs::write(
            root.join("en").join(VOLUME_FOLDERS[0]).join("01.md"),
            "# T\n\n|  |  |\n| --- | --- |\n| X | Y |\n\n|  |  |\n| --- | --- |\n| A | B |\n",
        )
        .unwrap();
        let outcome = check(&root);
        assert!(has_message(&outcome, "数据行数 1 不一致") || outcome.is_ok());
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn rejects_character_variants() {
        let (root, _) = fixture("chars");
        let dir = root.join("baseline/transcription/vol1");
        let row = |id: &str, cp: Value| {
            json!({
                "char_id": id, "codepoint": cp, "name": "X", "block": "B",
                "category": "symbol", "occurrences": {"count": 1, "refs": ["v1-p12-c01"]},
                "encoded": true, "status": "ok"
            })
        };
        write_jsonl(
            &dir.join("characters.jsonl"),
            &[
                json!({"char_id": "v1-u0041", "codepoint": ["U+0041", "U+1F700"], "name": "A", "block": "B", "category": "letter", "occurrences": {"count": 2, "refs": ["v1-p12-c01"]}, "encoded": true, "status": "ok"}),
                json!({"char_id": "bad", "codepoint": "U+D800", "name": "", "block": "", "category": "bogus", "occurrences": {"count": 0, "refs": []}, "encoded": true, "status": "unencoded"}),
                row("v1-u0007", json!("U+0007")),
                row("v1-uFFFD", json!("U+FFFD")),
                row("v1-uFDD0", json!("U+FDD0")),
                row("v1-uFFFE", json!("U+FFFE")),
                row("v1-u110000", json!("U+110000")),
                json!({"char_id": "v1-u0042", "codepoint": [], "name": "X", "block": "B", "category": "symbol", "occurrences": {"count": 1, "refs": ["r"]}, "encoded": true, "status": "ok"}),
                json!({"char_id": "v1-u0043"}),
                json!({"char_id": "v1-u0044", "codepoint": "U+0044", "name": "X", "block": "B", "category": "symbol", "occurrences": {"count": 1, "refs": ["r"]}, "encoded": false}),
            ],
        );
        let outcome = check(&root);
        assert!(!outcome.is_ok());
        assert!(has_message(&outcome, "char_id 非法"));
        assert!(has_message(&outcome, "码位非法：U+D800"));
        assert!(has_message(&outcome, "码位非法：U+0007"));
        assert!(has_message(&outcome, "码位非法：U+FFFD"));
        assert!(has_message(&outcome, "码位非法：U+FDD0"));
        assert!(has_message(&outcome, "码位非法：U+FFFE"));
        assert!(has_message(&outcome, "码位非法：U+110000"));
        assert!(has_message(&outcome, "codepoint 不得为空"));
        assert!(has_message(&outcome, "缺少 codepoint"));
        assert!(has_message(&outcome, "缺少 tei_id"));
        assert!(has_message(&outcome, "status=unencoded"));
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn rejects_manifest_variants() {
        manifest_err("m-root", |value| *value = json!([]), &["根须为对象"]);
        manifest_err("m-schema", |value| value["schema"] = json!("bad"), &["schema 非法"]);
        manifest_err("m-volume", |value| value["volume"] = json!(2), &["volume 与卷号不一致"]);
        manifest_err(
            "m-assets",
            |value| {
                value.as_object_mut().unwrap().remove("assets");
            },
            &["缺少 assets 数组"],
        );
        manifest_err("m-asset-obj", |value| value["assets"][0] = json!(1), &["须为对象"]);
        manifest_err(
            "m-dup",
            |value| {
                let first = value["assets"][0].clone();
                value["assets"].as_array_mut().unwrap().push(first);
            },
            &["asset_id 重复"],
        );
        manifest_err(
            "m-status",
            |value| value["assets"][0]["status"] = json!("bogus"),
            &["status 非法"],
        );
        manifest_err(
            "m-rights",
            |value| value["assets"][0]["rights"] = json!("bogus"),
            &["rights 非法"],
        );
        manifest_err(
            "m-ok-withheld",
            |value| value["assets"][0]["rights"] = json!("withheld"),
            &["status=ok 但 rights=withheld"],
        );
        manifest_err(
            "m-withheld-rights",
            |value| {
                value["assets"][0]["status"] = json!("withheld");
            },
            &["status=withheld 但 rights 不为 withheld"],
        );
        manifest_err(
            "m-size",
            |value| value["assets"][0]["pixel_width"] = json!(0),
            &["像素尺寸非法"],
        );
        manifest_err(
            "m-crop",
            |value| {
                value["assets"][0].as_object_mut().unwrap().remove("crop_box_px");
            },
            &["缺少裁切框"],
        );
        manifest_err(
            "m-crop-len",
            |value| value["assets"][0]["crop_box_px"] = json!([0, 0, 1]),
            &["长度非法"],
        );
        manifest_err(
            "m-crop-zero",
            |value| value["assets"][0]["crop_box_px"] = json!([0, 0, 0, 0]),
            &["宽高须为正"],
        );
        manifest_err(
            "m-crop-over",
            |value| value["assets"][0]["crop_box_px"] = json!([0, 0, 11, 11]),
            &["越出页尺寸"],
        );
        manifest_err(
            "m-rotation",
            |value| value["assets"][0]["rotation"] = json!(45),
            &["rotation 非法"],
        );
        manifest_err(
            "m-pixel",
            |value| value["assets"][0]["pixel_width"] = json!(2),
            &["像素尺寸与裁切框不一致"],
        );
        manifest_err(
            "m-color",
            |value| value["assets"][0]["color"] = json!("cmyk"),
            &["color 非法"],
        );
        manifest_err(
            "m-page",
            |value| value["assets"][0]["source_scan_page"] = json!(99),
            &["source_scan_page 不存在"],
        );
        manifest_err(
            "m-copy",
            |value| value["assets"][0]["source_copy_id"] = json!(""),
            &["缺少 source_copy_id"],
        );
        manifest_err(
            "m-file-empty",
            |value| value["assets"][0]["file"] = json!(""),
            &["file 为空"],
        );
        manifest_err(
            "m-file-unsafe",
            |value| value["assets"][0]["file"] = json!("../x.png"),
            &["路径不安全"],
        );
        manifest_err(
            "m-file-missing",
            |value| {
                value["assets"][0].as_object_mut().unwrap().remove("file");
            },
            &["缺少 file"],
        );
        manifest_err(
            "m-sha",
            |value| value["assets"][0]["sha256"] = json!("bad"),
            &["sha256 非法"],
        );
        manifest_err(
            "m-bytes-zero",
            |value| value["assets"][0]["bytes"] = json!(0),
            &["bytes 为 0"],
        );
        manifest_err(
            "m-sha-mismatch",
            |value| value["assets"][0]["sha256"] = json!("0".repeat(64)),
            &["哈希不一致"],
        );
        manifest_err(
            "m-bytes-mismatch",
            |value| value["assets"][0]["bytes"] = json!(999),
            &["字节数不一致"],
        );
        manifest_err(
            "m-read",
            |value| value["assets"][0]["file"] = json!("nope.png"),
            &["文件读取失败"],
        );

        let outcome = manifest_case("m-withheld-ok", |value| {
            value["assets"][0]["status"] = json!("withheld");
            value["assets"][0]["rights"] = json!("withheld");
            value["assets"][0].as_object_mut().unwrap().remove("file");
        });
        assert!(outcome.is_ok(), "{:?}", outcome.errors);

        let outcome = manifest_case("m-missing-ok", |value| {
            value["assets"][0]["status"] = json!("missing");
            value["assets"][0]["rights"] = json!("other");
            value["assets"][0].as_object_mut().unwrap().remove("file");
        });
        assert!(outcome.is_ok(), "{:?}", outcome.errors);

        let outcome = manifest_case("m-rot90", |value| {
            value["assets"][0]["rotation"] = json!(90);
            value["assets"][0]["crop_box_px"] = json!([0, 0, 2, 1]);
            value["assets"][0]["pixel_width"] = json!(1);
            value["assets"][0]["pixel_height"] = json!(2);
        });
        assert!(outcome.is_ok(), "{:?}", outcome.errors);
    }

    #[test]
    fn rejects_unreadable_en_file() {
        let root = asset_root("en-unreadable");
        let path = root.join("en").join(VOLUME_FOLDERS[0]).join("13.md");
        fs::write(&path, [0xFFu8, 0xFE]).unwrap();
        let outcome = check(&root);
        assert!(has_message(&outcome, "读取"));
        assert!(has_code(&outcome, "E_CONTENT_EN"));
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn oversized_table_dimensions_are_rejected_without_allocation() {
        let (root, proto) = fixture("huge-dims");
        let dir = root.join("baseline/transcription/vol1");
        let mut content = proto;
        content["model"]["table_model"]["rows"] = json!(u64::MAX);
        content["model"]["table_model"]["cols"] = json!(u64::MAX);
        write_jsonl(&dir.join("content.jsonl"), std::slice::from_ref(&content));
        let outcome = check_volume(&root, 1).unwrap();
        assert!(
            outcome
                .errors
                .iter()
                .any(|f| f.code == "E_CONTENT_TABLE" && f.message.contains("超出上限")),
            "{:?}",
            outcome.errors
        );
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn swapped_column_texts_are_detected_by_grid_comparison() {
        let (root, proto) = fixture("swapped");
        let dir = root.join("baseline/transcription/vol1");
        let mut content = proto;
        content["model"]["table_model"]["cells"][0]["text"] = json!("B");
        content["model"]["table_model"]["cells"][1]["text"] = json!("A");
        write_jsonl(&dir.join("content.jsonl"), std::slice::from_ref(&content));
        let outcome = check_volume(&root, 1).unwrap();
        assert!(
            outcome
                .errors
                .iter()
                .any(|f| f.code == "E_CONTENT_TABLE" && f.message.contains("网格位置")),
            "{:?}",
            outcome.errors
        );
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn render_locator_traversal_and_non_volume_prefix_are_rejected() {
        let (root, proto) = fixture("locator");
        let dir = root.join("baseline/transcription/vol1");
        let folder = VOLUME_FOLDERS[0];
        for (tag, file) in [
            ("updir", format!("{folder}/../../Cargo.toml")),
            ("sibling", format!("{}_evil/01.md", folder)),
            (
                "othervol",
                "Volume_II_The_First_Thirteen_Centuries_of_Our_Era/00_Front_Matter.md".to_string(),
            ),
        ] {
            let mut content = proto.clone();
            content["render_locator"]["file"] = json!(file);
            write_jsonl(&dir.join("content.jsonl"), std::slice::from_ref(&content));
            let outcome = check_volume(&root, 1).unwrap();
            assert!(
                outcome.errors.iter().any(|f| f.code == "E_CONTENT_TABLE"),
                "{tag}: {:?}",
                outcome.errors
            );
        }
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn non_utf8_content_ledger_is_data_error_and_partial_volumes_warn() {
        let (root, _) = fixture("partial");
        fs::write(root.join("baseline/transcription/vol1/content.jsonl"), [0xFFu8, 0xFE]).unwrap();
        assert_eq!(check_volume(&root, 1).unwrap_err().exit_code(), 3);

        let (root, _) = fixture("partial-several");
        let outcome = run(&ContentWhat::Check { volume: None }, &root).unwrap();
        assert!(outcome.is_ok(), "{:?}", outcome.errors);
        assert!(outcome.warnings.iter().any(|w| w.code == "W_CONTENT_PARTIAL"));
        assert_eq!(outcome.data["missing_volumes"].as_array().unwrap().len(), 7);
        let _ = fs::remove_dir_all(&root);
    }
}
