//! 088 五门共享判据：lane-scope、R-17 元数据、规范化哈希、ALTO 4.4 XSD 派生校验。
//!
//! 纯 Rust、禁 unsafe；不新增依赖（`roxmltree`／`sha2`／`serde_json` 已在 thorndike-core 直接依赖中）。

use std::collections::{BTreeMap, HashMap, HashSet};
use std::fs;
use std::path::Path;

use serde_json::{Map, Value};
use sha2::{Digest, Sha256};

use crate::outcome::{AppError, Outcome};
use crate::util::rel;

/// ADR-0147 平衡八路 lane → 允许卷域（按卷号）。
pub const LANE_VOLUMES: &[(&str, &[u64])] = &[
    ("V1.1", &[1]),
    ("V1.2", &[1]),
    ("V2.1", &[2]),
    ("V2.2", &[2]),
    ("V3+4", &[3, 4]),
    ("V5+8", &[5, 8]),
    ("V6", &[6]),
    ("V7", &[7]),
];

/// R-17 元数据字段。
pub const R17_FIELDS: &[&str] = &["session_id", "model", "created_at", "image_sha256", "output_sha256"];

/// 官方 ALTO 4.4 XSD（ALTO Editorial Board 已全球放弃版权；见 `thorndike-core/data/`）。
pub const ALTO_XSD: &str = include_str!("../data/alto-4-4.xsd");
const ALTO_NS: &str = "http://www.loc.gov/standards/alto/ns-v4#";

/// 查询 lane 允许的卷域。
pub fn lane_volumes(lane: &str) -> Option<&'static [u64]> {
    LANE_VOLUMES.iter().find(|(id, _)| *id == lane).map(|(_, vols)| *vols)
}

/// `copy_id` 仅允许 ASCII 字母、数字、下划线与连字符，杜绝路径穿越。
pub fn safe_copy_id(copy_id: &str) -> bool {
    !copy_id.is_empty()
        && copy_id.len() <= 80
        && copy_id
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
}

/// 从两份底本登记推导 `copy_id → volume`（58 本有效登记）。
pub fn registered_copies(root: &Path) -> Result<BTreeMap<String, u64>, AppError> {
    let mut map = BTreeMap::new();
    let sources = root.join("baseline/sources.json");
    let alt = root.join("baseline/alt-sources.json");
    let text = fs::read_to_string(&sources)
        .map_err(|e| AppError::Missing(format!("无法读取 {}: {e}", rel(root, &sources))))?;
    let doc: Value =
        serde_json::from_str(&text).map_err(|e| AppError::Data(format!("{} 非法 JSON: {e}", rel(root, &sources))))?;
    let volumes = doc
        .get("volumes")
        .and_then(Value::as_array)
        .ok_or_else(|| AppError::Data("sources.json 缺 volumes 数组".to_string()))?;
    for v in volumes {
        let volume = v.get("volume").and_then(Value::as_u64).unwrap_or(0);
        let file = v
            .get("witness")
            .and_then(|w| w.get("file"))
            .and_then(Value::as_str)
            .unwrap_or("");
        if let Some(id) = copy_id_from_path(file) {
            map.insert(id.to_string(), volume);
        }
    }
    let text = fs::read_to_string(&alt).map_err(|e| AppError::Missing(format!("无法读取 {}: {e}", rel(root, &alt))))?;
    let doc: Value =
        serde_json::from_str(&text).map_err(|e| AppError::Data(format!("{} 非法 JSON: {e}", rel(root, &alt))))?;
    let copies = doc
        .get("copies")
        .and_then(Value::as_array)
        .ok_or_else(|| AppError::Data("alt-sources.json 缺 copies 数组".to_string()))?;
    for c in copies {
        let volume = c.get("volume").and_then(Value::as_u64).unwrap_or(0);
        let file = c.get("file").and_then(Value::as_str).unwrap_or("");
        if let Some(id) = copy_id_from_path(file) {
            map.insert(id.to_string(), volume);
        }
    }
    if map.is_empty() {
        return Err(AppError::Data("未能从登记推导任何 copy_id".to_string()));
    }
    Ok(map)
}

fn copy_id_from_path(path: &str) -> Option<&str> {
    let name = path.rsplit('/').next()?;
    let stem = name.strip_suffix(".pdf").or_else(|| name.strip_suffix(".PDF"))?;
    safe_copy_id(stem).then_some(stem)
}

/// 校验 lane 与 copy 的从属关系；返回 `E_LANE_SCOPE` 错误码消息。
pub fn lane_scope_error(lane: &str, copy_id: &str, copies: &BTreeMap<String, u64>) -> Option<String> {
    let Some(vols) = lane_volumes(lane) else {
        return Some(format!("E_LANE_SCOPE: 未登记 lane {lane}"));
    };
    if !safe_copy_id(copy_id) {
        return Some(format!("E_LANE_SCOPE: 非法 copy_id {copy_id:?}"));
    }
    let Some(&volume) = copies.get(copy_id) else {
        return Some(format!("E_LANE_SCOPE: copy {copy_id} 不在 58 本登记中"));
    };
    if !vols.contains(&volume) {
        return Some(format!("E_LANE_SCOPE: copy {copy_id} 属卷 {volume}，不归 lane {lane}"));
    }
    None
}

/// 计算字节串 SHA-256 十六进制。
pub fn sha256_bytes(bytes: &[u8]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(bytes);
    hasher.finalize().iter().map(|b| format!("{b:02x}")).collect()
}

/// 递归按键排序的紧凑 JSON（与 2026-12-30 V1.2 重做批 `output_sha256` 算法一致）。
pub fn canonical_json(value: &Value) -> String {
    match value {
        Value::Null => "null".to_string(),
        Value::Bool(b) => b.to_string(),
        Value::Number(n) => n.to_string(),
        Value::String(s) => serde_json::to_string(s).unwrap_or_else(|_| "\"\"".to_string()),
        Value::Array(arr) => {
            let parts: Vec<String> = arr.iter().map(canonical_json).collect();
            format!("[{}]", parts.join(","))
        }
        Value::Object(map) => {
            let mut keys: Vec<&String> = map.keys().collect();
            keys.sort();
            let parts: Vec<String> = keys
                .iter()
                .map(|k| {
                    format!(
                        "{}:{}",
                        serde_json::to_string(k).unwrap_or_else(|_| "\"\"".to_string()),
                        canonical_json(&map[*k])
                    )
                })
                .collect();
            format!("{{{}}}", parts.join(","))
        }
    }
}

/// 计算规范化 JSON 的 SHA-256。
pub fn canonical_sha256(value: &Value) -> String {
    sha256_bytes(canonical_json(value).as_bytes())
}

fn is_sha256_hex(s: &str) -> bool {
    s.len() == 64 && s.bytes().all(|b| b.is_ascii_hexdigit())
}

/// 宽松 ISO 8601（`YYYY-MM-DDTHH:MM:SSZ` 或带 `±HH:MM` 偏移）。
pub fn is_iso8601(s: &str) -> bool {
    let b = s.as_bytes();
    if b.len() < 20 || b.len() > 30 {
        return false;
    }
    let digits = |i: usize, n: usize| b[i..i + n].iter().all(u8::is_ascii_digit);
    if !(digits(0, 4)
        && b[4] == b'-'
        && digits(5, 2)
        && b[7] == b'-'
        && digits(8, 2)
        && b[10] == b'T'
        && digits(11, 2)
        && b[13] == b':'
        && digits(14, 2)
        && b[16] == b':'
        && digits(17, 2))
    {
        return false;
    }
    let rest = &s[19..];
    rest == "Z"
        || (rest.len() == 6
            && (rest.as_bytes()[0] == b'+' || rest.as_bytes()[0] == b'-')
            && rest.as_bytes()[1..3].iter().all(u8::is_ascii_digit)
            && rest.as_bytes()[3] == b':'
            && rest.as_bytes()[4..6].iter().all(u8::is_ascii_digit))
}

/// R-17 元数据校验：`require=true` 时缺项即 `E_ROUNDS_META`；
/// `require=false` 时仅在出现任一部分字段时强制全套（防半截元数据），否则记 `W_ROUNDS_META_ABSENT`。
pub fn validate_r17(value: &Value, relpath: &str, outcome: &mut Outcome, require: bool) {
    let obj = value.as_object();
    let present: Vec<&str> = R17_FIELDS
        .iter()
        .copied()
        .filter(|k| obj.is_some_and(|m| m.contains_key(*k)))
        .collect();
    if present.is_empty() {
        if require {
            outcome.err("E_ROUNDS_META", format!("{relpath}: 缺 R-17 元数据"));
        } else {
            outcome.warn("W_ROUNDS_META_ABSENT", format!("{relpath}: 无 R-17 元数据（历史批次）"));
        }
        return;
    }
    if present.len() != R17_FIELDS.len() {
        outcome.err(
            "E_ROUNDS_META",
            format!("{relpath}: R-17 元数据不完整（仅含 {}）", present.join("、")),
        );
        return;
    }
    let Some(map) = obj else { return };
    for key in ["session_id", "model", "created_at"] {
        if !map
            .get(key)
            .and_then(Value::as_str)
            .is_some_and(|s| !s.trim().is_empty())
        {
            outcome.err("E_ROUNDS_META", format!("{relpath}: {key} 须为非空字符串"));
        }
    }
    if !map.get("created_at").and_then(Value::as_str).is_some_and(is_iso8601) {
        outcome.err("E_ROUNDS_META", format!("{relpath}: created_at 非 ISO 8601"));
    }
    for key in ["image_sha256", "output_sha256"] {
        if !map.get(key).and_then(Value::as_str).is_some_and(is_sha256_hex) {
            outcome.err("E_ROUNDS_META", format!("{relpath}: {key} 非 64 位十六进制 SHA-256"));
        }
    }
    let mut without_output = map.clone();
    let declared = without_output.remove("output_sha256");
    if let Some(declared) = declared.as_ref().and_then(Value::as_str)
        && canonical_sha256(&Value::Object(without_output)) != declared
    {
        outcome.err(
            "E_ROUNDS_META",
            format!("{relpath}: output_sha256 与规范化记录哈希不符"),
        );
    }
}

/// 跨页续注校验（088 附加谓词）：相邻扫描页以连字符断词接续时，两端块类型须一致。
pub fn validate_continuation(records: &[(String, Value)], outcome: &mut Outcome) {
    let mut by_page: BTreeMap<(String, u64), (String, String)> = BTreeMap::new();
    for (path, value) in records {
        let Some(obj) = value.as_object() else { continue };
        let Some(copy_id) = obj.get("copy_id").and_then(Value::as_str) else {
            continue;
        };
        let Some(page) = obj.get("scan_page").and_then(Value::as_u64) else {
            continue;
        };
        let blocks = obj.get("blocks").and_then(Value::as_array);
        let last = blocks
            .and_then(|b| b.last())
            .and_then(|b| b.get("text"))
            .and_then(Value::as_str)
            .unwrap_or("")
            .trim_end();
        let first = blocks
            .and_then(|b| b.first())
            .and_then(|b| b.get("text"))
            .and_then(Value::as_str)
            .unwrap_or("")
            .trim_start();
        let last_kind = blocks
            .and_then(|b| b.last())
            .and_then(|b| b.get("kind"))
            .and_then(Value::as_str)
            .unwrap_or("");
        let first_kind = blocks
            .and_then(|b| b.first())
            .and_then(|b| b.get("kind"))
            .and_then(Value::as_str)
            .unwrap_or("");
        by_page.insert(
            (copy_id.to_string(), page),
            (
                format!("{last}\u{0}{last_kind}\u{0}{path}"),
                format!("{first}\u{0}{first_kind}\u{0}{path}"),
            ),
        );
    }
    for ((copy_id, page), (last, _)) in &by_page {
        let (last_text, last_kind, last_path) = {
            let mut it = last.split('\u{0}');
            (
                it.next().unwrap_or(""),
                it.next().unwrap_or(""),
                it.next().unwrap_or(""),
            )
        };
        if !last_text.ends_with('-') {
            continue;
        }
        let Some((first, _)) = by_page.get(&(copy_id.clone(), page + 1)) else {
            continue;
        };
        let (first_text, first_kind, first_path) = {
            let mut it = first.split('\u{0}');
            (
                it.next().unwrap_or(""),
                it.next().unwrap_or(""),
                it.next().unwrap_or(""),
            )
        };
        // 续注候选：上一页末块以连字符断词结尾、下一页首块以字母开头（如 as-／cribed）。
        if !first_text.chars().next().is_some_and(|c| c.is_ascii_alphabetic()) {
            continue;
        }
        if last_kind != first_kind && matches!((last_kind, first_kind), ("footnote", _) | (_, "footnote")) {
            outcome.err(
                "E_ROUNDS_CONTINUATION",
                format!(
                    "{last_path}（{copy_id} p.{page}）与 {first_path}（p.{}）跨页续注块类型不一致：{last_kind} vs {first_kind}",
                    page + 1
                ),
            );
        }
    }
}

/// 脚注切分口径（088 附加谓词）：`layout.footnotes[].key` 与 `blocks` 中 `kind=footnote` 条数一致。
pub fn validate_footnote_split(records: &[(String, Value)], outcome: &mut Outcome) {
    for (path, value) in records {
        let Some(obj) = value.as_object() else { continue };
        let declared = obj
            .get("layout")
            .and_then(|l| l.get("footnotes"))
            .and_then(Value::as_array)
            .map(|a| a.len())
            .unwrap_or(0);
        let actual = obj
            .get("blocks")
            .and_then(Value::as_array)
            .map(|b| {
                b.iter()
                    .filter(|item| item.get("kind").and_then(Value::as_str) == Some("footnote"))
                    .count()
            })
            .unwrap_or(0);
        if declared != actual {
            outcome.err(
                "E_ROUNDS_FN_SPLIT",
                format!("{path}: layout.footnotes {declared} 条 ≠ blocks 脚注块 {actual} 条"),
            );
        }
    }
}

#[derive(Default)]
struct XsdClasses {
    /// complexType → (allowed attrs, required attrs)
    types: HashMap<String, (HashSet<String>, HashSet<String>)>,
    /// attributeGroup → attrs
    groups: HashMap<String, HashSet<String>>,
    /// element local name → complexType
    elements: HashMap<String, String>,
    /// simpleType 名称（无属性，校验时跳过属性白名单）
    simple_types: HashSet<String>,
}

fn parse_xsd(xsd: &str) -> Result<XsdClasses, String> {
    let doc = roxmltree::Document::parse(xsd).map_err(|e| format!("XSD 解析失败: {e}"))?;
    let mut classes = XsdClasses::default();
    // 先收集 attributeGroup（仅直接子 attribute，避免嵌套类型属性泄漏）。
    for node in doc
        .descendants()
        .filter(|n| n.is_element() && n.tag_name().name() == "attributeGroup")
    {
        if let Some(name) = node.attribute("name") {
            let attrs = node
                .children()
                .filter(|n| n.is_element() && n.tag_name().name() == "attribute")
                .filter_map(|n| n.attribute("name"))
                .map(ToString::to_string)
                .collect();
            classes.groups.insert(name.to_string(), attrs);
        }
    }
    // 再收集 complexType（仅直接 attribute／attributeGroup 与 complexContent/extension 的
    // 直接 attribute；不得用 descendants，否则嵌套匿名类型（如 TextLine 内的 String）会泄漏）。
    for node in doc
        .descendants()
        .filter(|n| n.is_element() && n.tag_name().name() == "complexType")
    {
        let Some(name) = node.attribute("name") else { continue };
        let mut allowed: HashSet<String> = HashSet::new();
        let mut required: HashSet<String> = HashSet::new();
        fn collect(
            scope: &roxmltree::Node<'_, '_>,
            allowed: &mut HashSet<String>,
            required: &mut HashSet<String>,
            groups: &HashMap<String, HashSet<String>>,
        ) {
            for child in scope.children().filter(|n| n.is_element()) {
                match child.tag_name().name() {
                    "attribute" => {
                        if let Some(attr) = child.attribute("name") {
                            allowed.insert(attr.to_string());
                            if child.attribute("use") == Some("required") {
                                required.insert(attr.to_string());
                            }
                        }
                    }
                    "attributeGroup" => {
                        if let Some(ref_name) = child.attribute("ref").and_then(|r| r.rsplit(':').next())
                            && let Some(attrs) = groups.get(ref_name)
                        {
                            allowed.extend(attrs.iter().cloned());
                        }
                    }
                    _ => {}
                }
            }
        }
        collect(&node, &mut allowed, &mut required, &classes.groups);
        for cc in node
            .children()
            .filter(|n| n.is_element() && n.tag_name().name() == "complexContent")
        {
            for ext in cc
                .children()
                .filter(|n| n.is_element() && matches!(n.tag_name().name(), "extension" | "restriction"))
            {
                if let Some(base) = ext.attribute("base").and_then(|b| b.rsplit(':').next())
                    && let Some((base_allowed, base_required)) = classes.types.get(base)
                {
                    allowed.extend(base_allowed.iter().cloned());
                    required.extend(base_required.iter().cloned());
                }
                collect(&ext, &mut allowed, &mut required, &classes.groups);
            }
        }
        classes.types.insert(name.to_string(), (allowed, required));
    }
    for node in doc
        .descendants()
        .filter(|n| n.is_element() && n.tag_name().name() == "simpleType")
    {
        if let Some(name) = node.attribute("name") {
            classes.simple_types.insert(name.to_string());
        }
    }
    // 收集 element → type。
    for node in doc
        .descendants()
        .filter(|n| n.is_element() && n.tag_name().name() == "element")
    {
        if let Some(name) = node.attribute("name") {
            match node.attribute("type") {
                Some(ty) => {
                    classes
                        .elements
                        .insert(name.to_string(), ty.rsplit(':').next().unwrap_or(ty).to_string());
                }
                None => {
                    classes.elements.entry(name.to_string()).or_default();
                }
            }
        }
    }
    if !classes.elements.contains_key("alto") || !classes.types.contains_key("PageType") {
        return Err("XSD 缺少 alto 元素或 PageType 定义".to_string());
    }
    Ok(classes)
}

/// 基于官方 ALTO 4.4 XSD 的派生属性／必填项／几何数值校验。
///
/// 范围声明：校验命名空间、元素与属性是否在 XSD 声明内、required 属性是否齐备、几何属性是否为有限数；
/// 不是完整 XSD 1.0 验证器（不检查元素顺序与复杂类型全约束），但可拦住注入非法属性与缺必填项。
pub fn validate_alto_44(xml: &str, xsd: &str) -> Result<(), String> {
    let classes = parse_xsd(xsd)?;
    let doc = roxmltree::Document::parse(xml).map_err(|e| format!("ALTO XML 解析失败: {e}"))?;
    let root = doc.root_element();
    if root.tag_name().name() != "alto"
        || root.tag_name().namespace() != Some(ALTO_NS)
        || root.attribute("SCHEMAVERSION") != Some("4.4")
    {
        return Err("ALTO 根元素须为 ns-v4 的 alto@SCHEMAVERSION=4.4".to_string());
    }
    for node in doc.descendants().filter(|n| n.is_element()) {
        let local = node.tag_name().name();
        if node.tag_name().namespace() != Some(ALTO_NS) {
            return Err(format!("元素 {local} 不在 ALTO ns-v4 命名空间内"));
        }
        let Some(ty) = classes.elements.get(local) else {
            return Err(format!("ALTO 4.4 XSD 未声明元素 {local}"));
        };
        if ty.is_empty() {
            // 匿名局部类型（如 TextLine）：跳过属性白名单，仅保留命名空间与数值检查。
            for key in ["HPOS", "VPOS", "WIDTH", "HEIGHT", "PHYSICAL_IMG_NR"] {
                if let Some(val) = node.attribute(key) {
                    let n: f64 = val.parse().map_err(|_| format!("{local}@{key} 非数值: {val}"))?;
                    if !n.is_finite() || n < 0.0 {
                        return Err(format!("{local}@{key} 非有限非负数: {val}"));
                    }
                }
            }
            continue;
        }
        let Some((allowed, required)) = classes.types.get(ty) else {
            if classes.simple_types.contains(ty) || ty.starts_with("xsd:") {
                for key in ["HPOS", "VPOS", "WIDTH", "HEIGHT", "PHYSICAL_IMG_NR"] {
                    if let Some(val) = node.attribute(key) {
                        let n: f64 = val.parse().map_err(|_| format!("{local}@{key} 非数值: {val}"))?;
                        if !n.is_finite() || n < 0.0 {
                            return Err(format!("{local}@{key} 非有限非负数: {val}"));
                        }
                    }
                }
                continue;
            }
            return Err(format!("ALTO 4.4 XSD 未声明类型 {ty}（元素 {local}）"));
        };
        for attr in node.attributes() {
            if attr.name().starts_with("xmlns") || attr.namespace() == Some("http://www.w3.org/1999/xlink") {
                continue;
            }
            if attr.namespace().is_some() {
                return Err(format!("元素 {local} 含未声明命名空间属性 {}", attr.name()));
            }
            if !allowed.contains(attr.name()) {
                return Err(format!("ALTO 4.4 XSD 禁止 {local}@{}={}", attr.name(), attr.value()));
            }
        }
        for req in required {
            if node.attribute(req.as_str()).is_none() {
                return Err(format!("ALTO 4.4 XSD 要求 {local}@{req} 必填"));
            }
        }
        for key in ["HPOS", "VPOS", "WIDTH", "HEIGHT", "PHYSICAL_IMG_NR"] {
            if let Some(val) = node.attribute(key) {
                let n: f64 = val.parse().map_err(|_| format!("{local}@{key} 非数值: {val}"))?;
                if !n.is_finite() || n < 0.0 {
                    return Err(format!("{local}@{key} 非有限非负数: {val}"));
                }
            }
        }
    }
    Ok(())
}

/// 供 `rounds write` 组装规范化输出对象（不修改输入，仅去掉非法字段后补齐五字段）。
pub fn build_r17_object(input: &Value, session_id: &str, model: &str, created_at: &str, image_sha256: &str) -> Value {
    let mut obj = match input {
        Value::Object(m) => m.clone(),
        _ => Map::new(),
    };
    obj.remove("output_sha256");
    obj.insert("session_id".to_string(), Value::String(session_id.to_string()));
    obj.insert("model".to_string(), Value::String(model.to_string()));
    obj.insert("created_at".to_string(), Value::String(created_at.to_string()));
    obj.insert("image_sha256".to_string(), Value::String(image_sha256.to_string()));
    let hash = canonical_sha256(&Value::Object(obj.clone()));
    obj.insert("output_sha256".to_string(), Value::String(hash));
    Value::Object(obj)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn canonical_hash_matches_redo_record_vector() {
        let record: Value = serde_json::from_str(
            r#"{"volume":1,"copy_id":"vol1_1929_dli","scan_page":60,"printed_page":"14","round":1,"status":"ok","languages":["en"],"scripts":["Latn"],"layout":{"columns":1},"blocks":[],"text":"x"}"#,
        )
        .unwrap();
        let with_hash = build_r17_object(&record, "sess-1", "model-x", "2026-12-30T02:14:14Z", &"a".repeat(64));
        let mut without = with_hash.as_object().unwrap().clone();
        let declared = without.remove("output_sha256").unwrap();
        assert_eq!(
            canonical_sha256(&Value::Object(without)).as_str(),
            declared.as_str().unwrap()
        );
        assert_eq!(with_hash["session_id"], "sess-1");
        assert_eq!(with_hash["image_sha256"], "a".repeat(64));
    }

    #[test]
    fn iso8601_and_copy_id_shapes() {
        assert!(is_iso8601("2026-12-30T02:14:14Z"));
        assert!(is_iso8601("2026-12-30T02:14:14+08:00"));
        assert!(!is_iso8601("2026-12-30 02:14:14"));
        assert!(!is_iso8601("2026-12-30"));
        assert!(safe_copy_id("vol1_1929_dli"));
        assert!(!safe_copy_id("../evil"));
        assert!(!safe_copy_id("a/b"));
        assert!(!safe_copy_id(""));
    }

    #[test]
    fn r17_validation_requires_all_fields_and_hash() {
        let mut complete = json!({
            "session_id":"s","model":"m","created_at":"2026-12-30T02:14:14Z","image_sha256":"a".repeat(64)
        })
        .as_object()
        .unwrap()
        .clone();
        let h = canonical_sha256(&Value::Object(complete.clone()));
        complete.insert("output_sha256".to_string(), json!(h));
        let complete = Value::Object(complete);
        let mut outcome = Outcome::new(json!({}));
        validate_r17(&complete, "ok.json", &mut outcome, true);
        assert!(outcome.is_ok(), "{:?}", outcome.errors);

        let mut outcome = Outcome::new(json!({}));
        validate_r17(&json!({"volume":1}), "legacy.json", &mut outcome, false);
        assert!(outcome.is_ok());
        assert!(outcome.warnings.iter().any(|w| w.code == "W_ROUNDS_META_ABSENT"));

        let mut outcome = Outcome::new(json!({}));
        validate_r17(&json!({"volume":1}), "legacy.json", &mut outcome, true);
        assert!(outcome.errors.iter().any(|e| e.code == "E_ROUNDS_META"));

        let mut partial = complete.as_object().unwrap().clone();
        partial.remove("model");
        let mut outcome = Outcome::new(json!({}));
        validate_r17(&Value::Object(partial), "partial.json", &mut outcome, false);
        assert!(outcome.errors.iter().any(|e| e.code == "E_ROUNDS_META"));

        let mut bad = complete.as_object().unwrap().clone();
        bad.insert("output_sha256".to_string(), json!("b".repeat(64)));
        let mut outcome = Outcome::new(json!({}));
        validate_r17(&Value::Object(bad), "bad.json", &mut outcome, true);
        assert!(outcome.errors.iter().any(|e| e.code == "E_ROUNDS_META"));
    }

    #[test]
    fn continuation_and_footnote_split_predicates() {
        let p1 = json!({
            "copy_id":"c","scan_page":16,
            "layout":{"footnotes":[]},
            "blocks":[{"kind":"footnote","text":"properties as-"}]
        });
        let p2 = json!({
            "copy_id":"c","scan_page":17,
            "layout":{"footnotes":[]},
            "blocks":[{"kind":"body","text":"cribed to the number seven."}]
        });
        let mut outcome = Outcome::new(json!({}));
        let records = vec![("p1".to_string(), p1), ("p2".to_string(), p2)];
        validate_continuation(&records, &mut outcome);
        validate_footnote_split(&records, &mut outcome);
        assert!(outcome.errors.iter().any(|e| e.code == "E_ROUNDS_CONTINUATION"));
        assert!(outcome.errors.iter().any(|e| e.code == "E_ROUNDS_FN_SPLIT"));
    }

    #[test]
    fn alto_xsd_validator_accepts_export_and_rejects_bogus_attribute() {
        let ok = r#"<?xml version="1.0" encoding="UTF-8"?>
<alto xmlns="http://www.loc.gov/standards/alto/ns-v4#" SCHEMAVERSION="4.4">
  <Layout><Page ID="page_1" PHYSICAL_IMG_NR="1" WIDTH="100" HEIGHT="200"><PrintSpace HPOS="0" VPOS="0" WIDTH="100" HEIGHT="200"><TextBlock ID="b1" HPOS="0" VPOS="0" WIDTH="10" HEIGHT="10"><TextLine HPOS="0" VPOS="0" WIDTH="10" HEIGHT="10"><String CONTENT="hi"/></TextLine></TextBlock></PrintSpace></Page></Layout>
</alto>"#;
        assert!(
            validate_alto_44(ok, ALTO_XSD).is_ok(),
            "{:?}",
            validate_alto_44(ok, ALTO_XSD)
        );
        let bad = ok.replace("PHYSICAL_IMG_NR=\"1\"", "PHYSICAL_IMG_NR=\"1\" BOGUS=\"x\"");
        let err = validate_alto_44(&bad, ALTO_XSD).unwrap_err();
        assert!(err.contains("BOGUS"), "{err}");
        let missing = ok.replace(" PHYSICAL_IMG_NR=\"1\"", "");
        assert!(validate_alto_44(&missing, ALTO_XSD).is_err());
    }
}
