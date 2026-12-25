//! `tei`：TEI P5 第 13 章校勘正本（`variants.tei.xml`）的校验与 JSONL 机械投影（001-C0）。
//!
//! 约定见 `specs/001-critical-en-base-text/contracts/tei-jsonl.md`：
//! * 根 `<TEI xmlns="http://www.tei-c.org/ns/1.0">`；`encodingDesc/variantEncoding@method="parallel-segmentation"`；
//! * `listWit/witness@xml:id` 声明见证（`copy_id`）；`app@xml:id` 为 `variant_id`，`app@loc` 为 `para_id`；
//! * 每个 `<app>` 恰一个 `<lem>` 与至少一个 `<rdg>`（可置于 `<rdgGrp>` 内）；`wit` 以 `#id` 引用见证；
//! * 结构性缺段写成 `<rdg wit="#…"><gap/></rdg>`；跨页段落以 `from`/`to`（如 `p12`/`p13`）锚定页跨度。
//!
//! 工具只读校勘记录、只做机械投影，不承担辨字（001 R-02／R-03）。

use std::collections::{BTreeSet, HashMap, HashSet};
use std::fs;
use std::path::PathBuf;

use clap::Subcommand;
use roxmltree::{Document, Node};
use serde_json::{Map, Value, json};

use crate::outcome::{AppError, Outcome};
use crate::util::rel;

/// TEI P5 命名空间。
pub const TEI_NS: &str = "http://www.tei-c.org/ns/1.0";
/// XML 命名空间（`xml:id` 用）。
const XML_NS: &str = "http://www.w3.org/XML/1998/namespace";

const KINDS: &[&str] = &[
    "wording",
    "punctuation",
    "numeral",
    "name",
    "footnote",
    "table",
    "structure",
    "typesetting_only",
    "scan_artifact",
];
const VERDICTS: &[&str] = &[
    "author_revision",
    "printing_correction",
    "original_misprint",
    "later_misprint",
    "scan_artifact",
    "unresolved",
];
const STATUSES: &[&str] = &["decided", "unresolved", "escalated"];

/// `thorndike tei` 子命令。
#[derive(Debug, Clone, PartialEq, Eq, Subcommand)]
pub enum TeiWhat {
    /// 校验 TEI P5 校勘正本（结构、引用、定位与投影不变量）
    Check {
        /// TEI XML 文件（相对 `--root` 或绝对路径）
        file: PathBuf,
    },
    /// 机械投影为 JSONL（同一 TEI 两次投影字节一致）
    Project {
        /// TEI XML 文件（相对 `--root` 或绝对路径）
        file: PathBuf,
        /// 输出 JSONL 路径（相对 `--root` 或绝对路径）
        #[arg(long)]
        out: PathBuf,
    },
}

/// 锚点标识解析结果。
#[derive(Debug, Clone, PartialEq, Eq)]
struct Anchor {
    volume: u32,
    locator: String,
    seq: String,
}

/// 一条待投影的异文（保留排序键与 JSON 值）。
#[derive(Debug)]
struct AppRecord {
    para_id: String,
    variant_id: String,
    value: Value,
}

/// 一次分析的结果：校验结果与按序投影行。
#[derive(Debug)]
struct Analysis {
    outcome: Outcome,
    lines: Vec<String>,
}

/// 按子命令分派。
///
/// `Check` 只读校验；`Project` 在无校验错误时写入 `--out`，有错误则不写盘（`written=false`）。
pub fn run(what: &TeiWhat, root: &std::path::Path) -> Result<Outcome, AppError> {
    match what {
        TeiWhat::Check { file } => check_file(&resolve(root, file), root),
        TeiWhat::Project { file, out } => project_file(&resolve(root, file), &resolve(root, out), root),
    }
}

fn resolve(root: &std::path::Path, path: &std::path::Path) -> PathBuf {
    if path.is_absolute() {
        path.to_path_buf()
    } else {
        root.join(path)
    }
}

fn read_source(path: &std::path::Path, root: &std::path::Path) -> Result<String, AppError> {
    match fs::read_to_string(path) {
        Ok(text) => Ok(text),
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => {
            Err(AppError::Missing(format!("TEI 文件不存在: {}", rel(root, path))))
        }
        Err(err) => Err(AppError::Data(format!("读取 {} 失败: {err}", rel(root, path)))),
    }
}

fn check_file(path: &std::path::Path, root: &std::path::Path) -> Result<Outcome, AppError> {
    let text = read_source(path, root)?;
    let mut analysis = analyze(&text)?;
    insert_data(&mut analysis.outcome, "file", json!(rel(root, path)));
    Ok(analysis.outcome)
}

fn project_file(source: &std::path::Path, out: &std::path::Path, root: &std::path::Path) -> Result<Outcome, AppError> {
    if crate::util::same_file(source, out) {
        return Err(AppError::Data(format!(
            "输出路径不得覆盖输入 TEI 正本: {}",
            rel(root, out)
        )));
    }
    let text = read_source(source, root)?;
    let mut analysis = analyze(&text)?;
    insert_data(&mut analysis.outcome, "file", json!(rel(root, source)));
    insert_data(&mut analysis.outcome, "out", json!(rel(root, out)));
    if !analysis.outcome.is_ok() {
        insert_data(&mut analysis.outcome, "written", json!(false));
        return Ok(analysis.outcome);
    }
    let mut content = analysis.lines.join("\n");
    if !content.is_empty() {
        content.push('\n');
    }
    if let Some(parent) = out.parent()
        && !parent.as_os_str().is_empty()
    {
        fs::create_dir_all(parent)
            .map_err(|err| AppError::Data(format!("创建输出目录失败 {}: {err}", rel(root, parent))))?;
    }
    crate::util::write_atomic(out, content.as_bytes())
        .map_err(|err| AppError::Data(format!("写 {} 失败: {err}", rel(root, out))))?;
    insert_data(&mut analysis.outcome, "written", json!(true));
    insert_data(&mut analysis.outcome, "bytes", json!(content.len()));
    Ok(analysis.outcome)
}

fn insert_data(outcome: &mut Outcome, key: &str, value: Value) {
    if let Some(map) = outcome.data.as_object_mut() {
        map.insert(key.to_string(), value);
    }
}

fn is_tei_element(node: Node<'_, '_>, name: &str) -> bool {
    node.is_element() && node.tag_name().name() == name && node.tag_name().namespace() == Some(TEI_NS)
}

fn is_valid_ncname(id: &str) -> bool {
    let mut chars = id.chars();
    let Some(first) = chars.next() else {
        return false;
    };
    (first.is_ascii_alphabetic() || first == '_')
        && chars.all(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '_' | '.' | '-'))
}

fn analyze(text: &str) -> Result<Analysis, AppError> {
    let doc = Document::parse(text).map_err(|err| AppError::Data(format!("TEI XML 解析失败: {err}")))?;
    let mut outcome = Outcome::new(json!({}));
    let root = doc.root_element();
    let sibling_pos = sibling_index_map(root);
    if root.tag_name().name() != "TEI" {
        outcome.err(
            "E_TEI_ROOT",
            format!("根元素应为 <TEI>，实际 <{}>", root.tag_name().name()),
        );
    }
    if root.tag_name().namespace() != Some(TEI_NS) {
        outcome.err("E_TEI_NS", format!("TEI 根命名空间应为 {TEI_NS}"));
    }
    match doc.descendants().find(|node| is_tei_element(*node, "variantEncoding")) {
        None => outcome.err("E_TEI_ENCODING", "缺少 TEI 命名空间的 <encodingDesc><variantEncoding>"),
        Some(node) => {
            let encoding_desc = node.parent_element().filter(|p| is_tei_element(*p, "encodingDesc"));
            let tei_header = encoding_desc
                .and_then(|p| p.parent_element())
                .filter(|gp| is_tei_element(*gp, "teiHeader"));
            if encoding_desc.is_none() || tei_header.is_none() {
                outcome.err(
                    "E_TEI_ENCODING",
                    "variantEncoding 必须直接位于 <teiHeader><encodingDesc> 内",
                );
            }
            if node.attribute("method") != Some("parallel-segmentation")
                || node.attribute("location") != Some("internal")
            {
                outcome.err(
                    "E_TEI_ENCODING",
                    format!(
                        "variantEncoding 须为 method=\"parallel-segmentation\" location=\"internal\"，实际 method={:?} location={:?}",
                        node.attribute("method"),
                        node.attribute("location")
                    ),
                );
            }
        }
    }

    let mut witnesses: Vec<String> = Vec::new();
    let mut seen_witnesses: HashSet<String> = HashSet::new();
    for witness in doc.descendants().filter(|node| is_tei_element(*node, "witness")) {
        if !witness.parent_element().is_some_and(|p| is_tei_element(p, "listWit")) {
            outcome.err(
                "E_TEI_WITNESS",
                format!(
                    "{}: <witness> 必须直接位于 <listWit> 下",
                    xpath_indexed(witness, &sibling_pos)
                ),
            );
        }
        match xml_id(witness).filter(|id| is_valid_ncname(id)) {
            None => outcome.err(
                "E_TEI_WITNESS_ID",
                format!(
                    "{}: <witness> 缺合法 NCName xml:id",
                    xpath_indexed(witness, &sibling_pos)
                ),
            ),
            Some(id) => {
                if seen_witnesses.insert(id.clone()) {
                    witnesses.push(id);
                } else {
                    outcome.err("E_TEI_WITNESS_DUP", format!("见证 xml:id 重复: {id}"));
                }
            }
        }
    }
    if witnesses.is_empty() {
        outcome.err("E_TEI_WITNESS", "缺少 <listWit>/<witness> 见证声明");
    }
    let witness_set: HashSet<&str> = witnesses.iter().map(String::as_str).collect();

    let app_nodes: Vec<Node<'_, '_>> = doc.descendants().filter(|node| is_tei_element(*node, "app")).collect();
    if app_nodes.is_empty() {
        outcome.err("E_TEI_APP_NONE", "未找到 <app> 异文条目");
    }

    let mut records: Vec<AppRecord> = Vec::new();
    let mut seen_variants: HashSet<String> = HashSet::new();
    let mut para_ids: BTreeSet<String> = BTreeSet::new();
    let mut used_witnesses: HashSet<String> = HashSet::new();
    for app in &app_nodes {
        process_app(
            *app,
            &witness_set,
            &mut outcome,
            &mut records,
            &mut seen_variants,
            &mut para_ids,
            &mut used_witnesses,
            &seen_witnesses,
            &sibling_pos,
        );
    }
    for witness in &witnesses {
        if !used_witnesses.contains(witness) {
            outcome.warn(
                "W_TEI_WITNESS_UNUSED",
                format!("见证 {witness} 未出现在任何 <app> 的读数中"),
            );
        }
    }

    let lines = project_lines(&mut records);
    let lines_again = project_lines(&mut records);
    if lines != lines_again {
        outcome.err("E_TEI_NONDET", "同一 TEI 两次投影输出不一致");
    }
    if outcome.is_ok() && lines.len() != app_nodes.len() {
        outcome.err(
            "E_TEI_COUNT",
            format!("投影条数 {} 与 <app> 数 {} 不守恒", lines.len(), app_nodes.len()),
        );
    }
    outcome.data = json!({
        "witnesses": witnesses,
        "apps": app_nodes.len(),
        "paragraphs": para_ids.len(),
        "jsonl_records": lines.len(),
    });
    Ok(Analysis { outcome, lines })
}

#[allow(clippy::too_many_arguments)]
fn process_app(
    app: Node<'_, '_>,
    witness_set: &HashSet<&str>,
    outcome: &mut Outcome,
    records: &mut Vec<AppRecord>,
    seen_variants: &mut HashSet<String>,
    para_ids: &mut BTreeSet<String>,
    used_witnesses: &mut HashSet<String>,
    seen_witness_ids: &HashSet<String>,
    sibling_pos: &HashMap<roxmltree::NodeId, usize>,
) {
    let xp = xpath_indexed(app, sibling_pos);
    let variant_id = match xml_id(app).filter(|id| is_valid_ncname(id)) {
        Some(id) => {
            if !seen_variants.insert(id.clone()) {
                outcome.err("E_TEI_VARIANT_DUP", format!("variant_id 重复: {id}"));
            }
            if seen_witness_ids.contains(&id) {
                outcome.err("E_TEI_VARIANT_DUP", format!("app 与 witness 共用同一 xml:id: {id}"));
            }
            id
        }
        None => {
            outcome.err(
                "E_TEI_VARIANT_ID",
                format!("{xp}: <app> 缺合法 NCName xml:id（variant_id）"),
            );
            String::new()
        }
    };
    let variant_anchor = parse_anchor(&variant_id);
    if !variant_id.is_empty() && variant_anchor.is_none() {
        outcome.err(
            "E_TEI_VARIANT_ID",
            format!("{variant_id}: variant_id 格式应为 v<卷>-p<印刷页>-<序号> 或 v<卷>-scan<扫描页>-<序号>"),
        );
    }
    let para_id = app.attribute("loc").unwrap_or("").trim().to_string();
    let para_anchor = parse_anchor(&para_id).filter(|anchor| anchor.seq.len() == 2);
    if para_id.is_empty() {
        outcome.err("E_TEI_LOC", format!("{variant_id}: <app> 缺 loc（para_id）"));
    } else if para_anchor.is_none() {
        outcome.err(
            "E_TEI_LOC",
            format!("{para_id}: para_id 格式应为 v<卷>-p<印刷页>-<两位段序>"),
        );
    }
    if let (Some(v), Some(p)) = (&variant_anchor, &para_anchor) {
        if v.volume != p.volume {
            outcome.err("E_TEI_ANCHOR", format!("{variant_id}/{para_id}: 卷号不一致"));
        }
        match (app.attribute("from"), app.attribute("to")) {
            (Some(from), Some(to)) => {
                if !span_matches(from.trim(), to.trim(), &p.locator, &v.locator) {
                    outcome.err(
                        "E_TEI_ANCHOR",
                        format!("{variant_id}/{para_id}: from/to 页跨度不覆盖 variant 页"),
                    );
                }
            }
            (None, None) => {
                if v.locator != p.locator {
                    outcome.err(
                        "E_TEI_ANCHOR",
                        format!("{variant_id}/{para_id}: 印刷页不一致且未声明 from/to 跨页"),
                    );
                }
            }
            _ => outcome.err("E_TEI_ANCHOR", format!("{variant_id}: from 与 to 必须成对出现")),
        }
    }

    let kind_raw = app
        .attribute("type")
        .or_else(|| app.attribute("ana"))
        .unwrap_or("")
        .trim();
    let raw_kind = kind_raw.strip_prefix('#').unwrap_or(kind_raw).to_string();
    if raw_kind.is_empty() {
        outcome.err("E_TEI_KIND", format!("{variant_id}: 缺 type/ana（kind）"));
    } else if !KINDS.contains(&raw_kind.as_str()) {
        outcome.err("E_TEI_KIND", format!("{variant_id}: 未知 kind {raw_kind}"));
    }

    let verdict = app
        .attribute("verdict")
        .map_or_else(|| "unresolved".to_string(), |s| s.trim().to_string());
    if !VERDICTS.contains(&verdict.as_str()) {
        outcome.err("E_TEI_VERDICT", format!("{variant_id}: 未知 verdict {verdict}"));
    }
    let status_default = if verdict == "unresolved" {
        "unresolved"
    } else {
        "decided"
    };
    let status = app
        .attribute("status")
        .map_or_else(|| status_default.to_string(), |s| s.trim().to_string());
    if !STATUSES.contains(&status.as_str()) {
        outcome.err("E_TEI_STATUS", format!("{variant_id}: 未知 status {status}"));
    }

    let mut lems: Vec<Node<'_, '_>> = Vec::new();
    let mut rdgs: Vec<Node<'_, '_>> = Vec::new();
    for child in app.children().filter(Node::is_element) {
        if child.tag_name().namespace() != Some(TEI_NS) {
            continue;
        }
        match child.tag_name().name() {
            "lem" => lems.push(child),
            "rdg" => rdgs.push(child),
            "rdgGrp" => {
                let mut found = false;
                for inner in child.children().filter(Node::is_element) {
                    if is_tei_element(inner, "rdg") {
                        rdgs.push(inner);
                        found = true;
                    }
                }
                if !found {
                    outcome.warn("W_TEI_RDGGRP_EMPTY", format!("{variant_id}: <rdgGrp> 内无 <rdg>"));
                }
            }
            _ => {}
        }
    }
    if lems.len() != 1 {
        outcome.err(
            "E_TEI_LEM",
            format!("{variant_id}: <app> 必须恰有一个 <lem>（实 {}）", lems.len()),
        );
    }
    if rdgs.is_empty() {
        outcome.err("E_TEI_RDG", format!("{variant_id}: <app> 至少需一个 <rdg>"));
    }

    let mut entries: Vec<(&str, Node<'_, '_>)> = Vec::new();
    if let Some(lem) = lems.first() {
        entries.push(("lem", *lem));
    }
    for rdg in &rdgs {
        entries.push(("rdg", *rdg));
    }
    let mut readings: Vec<Value> = Vec::new();
    let mut chosen_reading = String::new();
    let mut used_in_app: HashSet<String> = HashSet::new();
    for (role, node) in entries {
        let mut reading_wits: Vec<String> = Vec::new();
        let wit_attr = node.attribute("wit").unwrap_or("").trim();
        if wit_attr.is_empty() {
            outcome.err("E_TEI_WIT", format!("{variant_id}: <{role}> 缺 wit 引用"));
        }
        let mut local_seen: HashSet<String> = HashSet::new();
        for token in wit_attr.split_whitespace() {
            let Some(id) = token.strip_prefix('#') else {
                outcome.err("E_TEI_WIT_REF", format!("{variant_id}: wit 引用 {token} 应以 # 开头"));
                continue;
            };
            if id.is_empty() || !witness_set.contains(id) {
                outcome.err(
                    "E_TEI_WIT_REF",
                    format!("{variant_id}: wit 引用 {token} 未在 <listWit> 声明"),
                );
                continue;
            }
            if !local_seen.insert(id.to_string()) {
                outcome.err("E_TEI_WIT_DUP", format!("{variant_id}: 读数内见证重复 {token}"));
                continue;
            }
            if !used_in_app.insert(id.to_string()) {
                outcome.err("E_TEI_WIT_DUP", format!("{variant_id}: 同一见证出现在多个读数 {token}"));
                continue;
            }
            reading_wits.push(id.to_string());
            used_witnesses.insert(id.to_string());
        }
        let gap = node.descendants().any(|desc| is_tei_element(desc, "gap"));
        let text: String = node
            .descendants()
            .filter(|desc| desc.is_text())
            .filter(|desc| {
                let mut anc = desc.parent();
                while let Some(a) = anc {
                    if a == node {
                        return true;
                    }
                    if is_tei_element(a, "app") {
                        return false;
                    }
                    anc = a.parent();
                }
                false
            })
            .filter_map(|desc| desc.text())
            .collect::<String>()
            .trim()
            .to_string();
        if gap {
            if role == "lem" {
                outcome.err("E_TEI_LEM", format!("{variant_id}: <lem> 不得包含 <gap> 结构缺段"));
            }
            if !text.is_empty() {
                outcome.err(
                    "E_TEI_RDG",
                    format!("{variant_id}: 含 <gap> 的读数文本须为空（契约 §2.5）"),
                );
            }
        }
        if role == "lem" {
            chosen_reading.clone_from(&text);
        }
        let mut obj = Map::new();
        obj.insert("role".to_string(), json!(role));
        obj.insert("text".to_string(), json!(text));
        obj.insert("witnesses".to_string(), json!(reading_wits));
        if gap {
            obj.insert("gap".to_string(), json!(true));
        }
        readings.push(Value::Object(obj));
    }

    let authority_basis = app.attribute("authority_basis").unwrap_or("").trim().to_string();
    let evidence = app.attribute("evidence").unwrap_or("").trim().to_string();
    let resp = app.attribute("resp").map(str::trim).filter(|s| !s.is_empty());
    let cert = app.attribute("cert").map(str::trim).filter(|s| !s.is_empty());

    let mut obj = Map::new();
    obj.insert("variant_id".to_string(), json!(variant_id.clone()));
    obj.insert(
        "volume".to_string(),
        json!(variant_anchor.as_ref().map_or(0, |anchor| anchor.volume)),
    );
    obj.insert(
        "printed_page".to_string(),
        json!(
            variant_anchor
                .as_ref()
                .map_or_else(String::new, |anchor| printed_page(&anchor.locator))
        ),
    );
    obj.insert("para_id".to_string(), json!(para_id.clone()));
    obj.insert("kind".to_string(), json!(raw_kind));
    obj.insert("readings".to_string(), json!(readings));
    obj.insert("verdict".to_string(), json!(verdict));
    obj.insert("authority_basis".to_string(), json!(authority_basis));
    obj.insert("chosen_reading".to_string(), json!(chosen_reading));
    obj.insert("status".to_string(), json!(status));
    obj.insert("evidence".to_string(), json!(evidence));
    obj.insert("tei_xpath".to_string(), json!(xp));
    if let Some(resp) = resp {
        obj.insert("resp".to_string(), json!(resp));
    }
    if let Some(cert) = cert {
        obj.insert("cert".to_string(), json!(cert));
    }
    if !para_id.is_empty() {
        para_ids.insert(para_id.clone());
    }
    records.push(AppRecord {
        para_id,
        variant_id,
        value: Value::Object(obj),
    });
}

fn project_lines(records: &mut [AppRecord]) -> Vec<String> {
    records.sort_by(|left, right| {
        left.para_id
            .cmp(&right.para_id)
            .then_with(|| left.variant_id.cmp(&right.variant_id))
    });
    records
        .iter()
        .map(|record| serde_json::to_string(&record.value).unwrap_or_else(|_| "{}".to_string()))
        .collect()
}

fn xml_id(node: Node<'_, '_>) -> Option<String> {
    node.attribute((XML_NS, "id"))
        .map(str::to_string)
        .filter(|value| !value.is_empty())
}

/// 一次遍历预计算全树每个元素在同名兄弟中的 1 起序号（O(N) 总复杂度，替代逐节点重复扫描兄弟的 O(N²)）。
fn sibling_index_map(root: Node<'_, '_>) -> HashMap<roxmltree::NodeId, usize> {
    let mut map = HashMap::new();
    for parent in root.descendants().filter(|n| n.is_element()) {
        let mut counts: HashMap<&str, usize> = HashMap::new();
        for child in parent.children().filter(|n| n.is_element()) {
            let entry = counts.entry(child.tag_name().name()).or_insert(0);
            *entry += 1;
            map.insert(child.id(), *entry);
        }
    }
    map
}

fn xpath_indexed(node: Node<'_, '_>, sibling_pos: &HashMap<roxmltree::NodeId, usize>) -> String {
    let mut segments: Vec<String> = Vec::new();
    let mut current = Some(node);
    while let Some(element) = current {
        if !element.is_element() {
            break;
        }
        let name = element.tag_name().name();
        let index = sibling_pos.get(&element.id()).copied().unwrap_or(1);
        segments.push(format!("{name}[{index}]"));
        current = element.parent_element();
    }
    segments.reverse();
    format!("/{}", segments.join("/"))
}

#[cfg(test)]
fn xpath(node: Node<'_, '_>) -> String {
    let mut top = node;
    while let Some(parent) = top.parent() {
        top = parent;
    }
    let sibling_pos = sibling_index_map(top);
    xpath_indexed(node, &sibling_pos)
}

fn parse_anchor(value: &str) -> Option<Anchor> {
    let rest = value.strip_prefix('v')?;
    let mut parts = rest.splitn(3, '-');
    let volume: u32 = parts.next()?.parse().ok()?;
    let mut locator = parts.next()?.to_string();
    let seq = parts.next()?.to_string();
    if !(1..=8).contains(&volume) || locator.is_empty() || seq.is_empty() {
        return None;
    }
    if locator.chars().all(|ch| ch.is_ascii_digit()) {
        locator.insert(0, 'p');
    }
    if !locator.chars().all(|ch| ch.is_ascii_lowercase() || ch.is_ascii_digit())
        || !seq.chars().all(|ch| ch.is_ascii_digit())
    {
        return None;
    }
    let valid_locator = locator
        .strip_prefix("scan")
        .is_some_and(|digits| !digits.is_empty() && digits.chars().all(|ch| ch.is_ascii_digit()))
        || locator
            .strip_prefix('p')
            .is_some_and(|label| !label.is_empty() && label.chars().all(|ch| ch.is_ascii_alphanumeric()));
    if !valid_locator {
        return None;
    }
    Some(Anchor { volume, locator, seq })
}

#[cfg(test)]
fn locator_number(locator: &str) -> Option<u32> {
    let digits = locator.strip_prefix("scan").or_else(|| locator.strip_prefix('p'))?;
    digits.parse().ok()
}

fn locator_value(locator: &str) -> Option<(bool, u32)> {
    if let Some(digits) = locator.strip_prefix("scan") {
        return digits.parse::<u32>().ok().map(|n| (false, n));
    }
    if let Some(label) = locator.strip_prefix('p') {
        let (is_numeric, value) = crate::util::page_label_kind(label);
        return value.map(|n| (is_numeric, n));
    }
    None
}

fn span_matches(from: &str, to: &str, para_locator: &str, page_locator: &str) -> bool {
    if from != para_locator {
        return false;
    }
    if let (Some((kind_f, start)), Some((kind_t, end)), Some((kind_p, page))) =
        (locator_value(from), locator_value(to), locator_value(page_locator))
    {
        return kind_f == kind_t && kind_f == kind_p && start <= end && start <= page && page <= end;
    }
    false
}

fn printed_page(locator: &str) -> String {
    if let Some(label) = locator.strip_prefix('p') {
        label.to_string()
    } else if let Some(number) = locator.strip_prefix("scan") {
        format!("scan.{number}")
    } else {
        locator.to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    const SAMPLE: &str = r##"<?xml version="1.0" encoding="UTF-8"?>
<TEI xmlns="http://www.tei-c.org/ns/1.0">
  <teiHeader>
    <fileDesc><titleStmt><title>trial</title></titleStmt></fileDesc>
    <encodingDesc><variantEncoding method="parallel-segmentation" location="internal"/></encodingDesc>
  </teiHeader>
  <text>
    <body>
      <listWit>
        <witness xml:id="vol1_1923_a">A</witness>
        <witness xml:id="vol1_1923_b">B</witness>
        <witness xml:id="vol1_1923_c">C</witness>
      </listWit>
      <p>
        <pb n="12"/>
        <app xml:id="v1-p12-01" loc="v1-12-01" type="wording" verdict="printing_correction" status="decided" authority_basis="初版初印权威" evidence="版权页与勘误页">
          <lem wit="#vol1_1923_a #vol1_1923_b">magic</lem>
          <rdg wit="#vol1_1923_c">magicke</rdg>
        </app>
      </p>
      <p>
        <app xml:id="v1-p12-02" loc="v1-12-02" type="structure" verdict="unresolved" status="escalated">
          <lem wit="#vol1_1923_a #vol1_1923_c">the text survives</lem>
          <rdg wit="#vol1_1923_b"><gap reason="omitted"/></rdg>
        </app>
      </p>
      <p>
        <app xml:id="v1-p12-03" loc="v1-12-03" from="p12" to="p13" type="punctuation" verdict="unresolved" status="escalated">
          <lem wit="#vol1_1923_a #vol1_1923_b">cross</lem>
          <rdg wit="#vol1_1923_c">cross,</rdg>
        </app>
        <pb n="13"/>
        <app xml:id="v1-p13-01" loc="v1-12-03" from="p12" to="p13" type="punctuation" verdict="author_revision" status="decided">
          <lem wit="#vol1_1923_a">page</lem>
          <rdg wit="#vol1_1923_b #vol1_1923_c">page.</rdg>
        </app>
      </p>
    </body>
  </text>
</TEI>
"##;

    fn sample_analysis() -> Analysis {
        analyze(SAMPLE).unwrap()
    }

    #[test]
    fn valid_sample_passes_and_projects() {
        let analysis = sample_analysis();
        assert!(analysis.outcome.is_ok(), "{:?}", analysis.outcome.errors);
        assert_eq!(analysis.outcome.data["witnesses"].as_array().unwrap().len(), 3);
        assert_eq!(analysis.outcome.data["apps"], 4);
        assert_eq!(analysis.outcome.data["paragraphs"], 3);
        assert_eq!(analysis.outcome.data["jsonl_records"], 4);
        assert_eq!(analysis.lines.len(), 4);

        let first: Value = serde_json::from_str(&analysis.lines[0]).unwrap();
        assert_eq!(first["variant_id"], "v1-p12-01");
        assert_eq!(first["volume"], 1);
        assert_eq!(first["printed_page"], "12");
        assert_eq!(first["para_id"], "v1-12-01");
        assert_eq!(first["kind"], "wording");
        assert_eq!(first["verdict"], "printing_correction");
        assert_eq!(first["status"], "decided");
        assert_eq!(first["chosen_reading"], "magic");
        assert_eq!(first["readings"][0]["witnesses"].as_array().unwrap().len(), 2);
        assert!(first["tei_xpath"].as_str().unwrap().ends_with("/app[1]"));

        let second: Value = serde_json::from_str(&analysis.lines[1]).unwrap();
        assert_eq!(second["kind"], "structure");
        assert_eq!(second["readings"][1]["gap"], true);
        assert_eq!(second["chosen_reading"], "the text survives");

        let third: Value = serde_json::from_str(&analysis.lines[2]).unwrap();
        let fourth: Value = serde_json::from_str(&analysis.lines[3]).unwrap();
        assert_eq!(third["para_id"], "v1-12-03");
        assert_eq!(fourth["para_id"], "v1-12-03");
        assert_eq!(fourth["printed_page"], "13");
        assert_eq!(fourth["variant_id"], "v1-p13-01");
        assert_eq!(third["status"], "escalated");
        assert_eq!(fourth["status"], "decided");
    }

    #[test]
    fn projection_is_deterministic() {
        let first = sample_analysis().lines;
        let second = sample_analysis().lines;
        assert_eq!(first, second);
        assert_eq!(first.len(), 4);
    }

    #[test]
    fn malformed_xml_is_data_error() {
        let err = analyze("<TEI><text>").unwrap_err();
        assert_eq!(err.exit_code(), 3);
        assert!(err.message().contains("XML 解析失败"));
    }

    #[test]
    fn root_and_namespace_errors() {
        let xml = r#"<root><encodingDesc><variantEncoding method="parallel-segmentation"/></encodingDesc></root>"#;
        let outcome = analyze(xml).unwrap().outcome;
        let codes: Vec<_> = outcome.errors.iter().map(|f| f.code.as_str()).collect();
        assert!(codes.contains(&"E_TEI_ROOT"));
        assert!(codes.contains(&"E_TEI_NS"));
        assert!(codes.contains(&"E_TEI_WITNESS"));
        assert!(codes.contains(&"E_TEI_APP_NONE"));
    }

    #[test]
    fn encoding_missing_or_wrong_method() {
        let xml = r#"<TEI xmlns="http://www.tei-c.org/ns/1.0"><teiHeader/><text/></TEI>"#;
        let codes: Vec<_> = analyze(xml)
            .unwrap()
            .outcome
            .errors
            .iter()
            .map(|f| f.code.clone())
            .collect();
        assert!(codes.contains(&"E_TEI_ENCODING".to_string()));
        let xml2 = r#"<TEI xmlns="http://www.tei-c.org/ns/1.0"><teiHeader><encodingDesc><variantEncoding method="location-referenced"/></encodingDesc></teiHeader><text/></TEI>"#;
        let codes2: Vec<_> = analyze(xml2)
            .unwrap()
            .outcome
            .errors
            .iter()
            .map(|f| f.code.clone())
            .collect();
        assert!(codes2.contains(&"E_TEI_ENCODING".to_string()));
    }

    #[test]
    fn duplicate_witness_and_missing_id_flagged() {
        let xml = r#"<TEI xmlns="http://www.tei-c.org/ns/1.0"><teiHeader><encodingDesc><variantEncoding method="parallel-segmentation"/></encodingDesc></teiHeader><text><body><listWit><witness xml:id="a"/><witness xml:id="a"/><witness/></listWit></body></text></TEI>"#;
        let codes: Vec<_> = analyze(xml)
            .unwrap()
            .outcome
            .errors
            .iter()
            .map(|f| f.code.clone())
            .collect();
        assert!(codes.contains(&"E_TEI_WITNESS_DUP".to_string()));
        assert!(codes.contains(&"E_TEI_WITNESS_ID".to_string()));
    }

    fn sample_modified(from: &str, to: &str) -> Outcome {
        analyze(&SAMPLE.replacen(from, to, 1)).unwrap().outcome
    }

    fn codes(outcome: &Outcome) -> Vec<String> {
        outcome.errors.iter().map(|f| f.code.clone()).collect()
    }

    #[test]
    fn invalid_variant_and_loc_flagged() {
        let out = sample_modified(
            r#"<app xml:id="v1-p12-01" loc="v1-12-01" "#,
            r#"<app xml:id="bad-id" loc="bad-loc" "#,
        );
        let c = codes(&out);
        assert!(c.contains(&"E_TEI_VARIANT_ID".to_string()));
        assert!(c.contains(&"E_TEI_LOC".to_string()));
        let out2 = sample_modified(r#"xml:id="v1-p12-02""#, r#"xml:id="v1-p12-01""#);
        assert!(codes(&out2).contains(&"E_TEI_VARIANT_DUP".to_string()));
    }

    #[test]
    fn anchor_mismatch_and_from_to_errors() {
        let out = sample_modified(r#"loc="v1-12-01""#, r#"loc="v1-13-01""#);
        assert!(codes(&out).contains(&"E_TEI_ANCHOR".to_string()));
        let out2 = analyze(&SAMPLE.replace(r#"from="p12" to="p13""#, r#"from="p12" to="p12""#))
            .unwrap()
            .outcome;
        assert!(codes(&out2).contains(&"E_TEI_ANCHOR".to_string()));
        let out3 = sample_modified(r#"loc="v1-12-03" from="p12" to="p13""#, r#"loc="v1-12-03" from="p12""#);
        assert!(codes(&out3).contains(&"E_TEI_ANCHOR".to_string()));
        let out4 = sample_modified(r#"loc="v1-12-01""#, r#"loc="v2-12-01""#);
        assert!(codes(&out4).contains(&"E_TEI_ANCHOR".to_string()));
    }

    #[test]
    fn kind_verdict_status_errors() {
        let out = sample_modified(r#"type="wording""#, r#"type="unknown_kind""#);
        assert!(codes(&out).contains(&"E_TEI_KIND".to_string()));
        let out2 = sample_modified(r#"type="wording""#, r#""#);
        assert!(codes(&out2).contains(&"E_TEI_KIND".to_string()));
        let out3 = sample_modified(r#"verdict="printing_correction""#, r#"verdict="maybe""#);
        assert!(codes(&out3).contains(&"E_TEI_VERDICT".to_string()));
        let out4 = sample_modified(r#"status="decided""#, r#"status="weird""#);
        assert!(codes(&out4).contains(&"E_TEI_STATUS".to_string()));
    }

    #[test]
    fn readings_structure_and_wit_errors() {
        let out = sample_modified(
            r##"<lem wit="#vol1_1923_a #vol1_1923_b">magic</lem>"##,
            "<lem>magic</lem>",
        );
        let c = codes(&out);
        assert!(c.contains(&"E_TEI_WIT".to_string()));
        let out2 = sample_modified(r##"wit="#vol1_1923_c""##, r#"wit="vol1_1923_c""#);
        assert!(codes(&out2).contains(&"E_TEI_WIT_REF".to_string()));
        let out3 = sample_modified(r##"wit="#vol1_1923_c""##, r##"wit="#vol1_1923_unknown""##);
        assert!(codes(&out3).contains(&"E_TEI_WIT_REF".to_string()));
        let out4 = sample_modified(r##"wit="#vol1_1923_c""##, r##"wit="#vol1_1923_a""##);
        assert!(codes(&out4).contains(&"E_TEI_WIT_DUP".to_string()));
        let out5 = sample_modified(r##"<lem wit="#vol1_1923_a #vol1_1923_b">magic</lem>"##, "");
        assert!(codes(&out5).contains(&"E_TEI_LEM".to_string()));
        let out6 = sample_modified(r##"<rdg wit="#vol1_1923_c">magicke</rdg>"##, "");
        assert!(codes(&out6).contains(&"E_TEI_RDG".to_string()));
    }

    #[test]
    fn rdg_group_supported_and_empty_group_warns() {
        let grouped = SAMPLE.replacen(
            r##"<rdg wit="#vol1_1923_c">magicke</rdg>"##,
            r##"<rdgGrp type="alternative"><rdg wit="#vol1_1923_c">magicke</rdg></rdgGrp>"##,
            1,
        );
        let analysis = analyze(&grouped).unwrap();
        assert!(analysis.outcome.is_ok(), "{:?}", analysis.outcome.errors);
        assert_eq!(analysis.lines.len(), 4);
        let empty = SAMPLE.replacen(
            r##"<rdg wit="#vol1_1923_c">magicke</rdg>"##,
            r##"<rdgGrp/><rdg wit="#vol1_1923_c">magicke</rdg>"##,
            1,
        );
        let outcome = analyze(&empty).unwrap().outcome;
        assert!(outcome.warnings.iter().any(|w| w.code == "W_TEI_RDGGRP_EMPTY"));
    }

    #[test]
    fn witness_unused_warning_and_optional_attrs() {
        let extra = sample_modified(
            r#"type="wording" verdict="printing_correction""#,
            r##"type="wording" verdict="printing_correction" resp="#editor" cert="high""##,
        );
        assert!(extra.is_ok());
        let unused_xml = SAMPLE.replace(
            r#"<witness xml:id="vol1_1923_c">C</witness>"#,
            r#"<witness xml:id="vol1_1923_c">C</witness><witness xml:id="vol9_x">X</witness>"#,
        );
        let outcome = analyze(&unused_xml).unwrap().outcome;
        assert!(outcome.warnings.iter().any(|w| w.code == "W_TEI_WITNESS_UNUSED"));
    }

    #[test]
    fn parse_anchor_and_helpers() {
        let anchor = parse_anchor("v1-p12-03").unwrap();
        assert_eq!(anchor.volume, 1);
        assert_eq!(anchor.locator, "p12");
        assert_eq!(anchor.seq, "03");
        assert_eq!(parse_anchor("v1-scan4-01").unwrap().locator, "scan4");
        assert!(parse_anchor("v9-p1-01").is_none());
        assert!(parse_anchor("x1-p1-01").is_none());
        assert!(parse_anchor("v1-p-01").is_none());
        assert!(parse_anchor("v1-p12-3a").is_none());
        assert!(parse_anchor("v1-z12-01").is_none());
        assert_eq!(printed_page("p12"), "12");
        assert_eq!(printed_page("scan4"), "scan.4");
        assert!(span_matches("p12", "p13", "p12", "p13"));
        assert!(span_matches("p12", "p13", "p12", "p12"));
        assert!(!span_matches("p12", "p13", "p12", "p14"));
        assert!(span_matches("scan4", "scan5", "scan4", "scan5"));
        assert!(!span_matches("p12", "p13", "p13", "p13"));
        assert_eq!(locator_number("scan4"), Some(4));
        assert_eq!(locator_number("pxii"), None);
    }

    #[test]
    fn xpath_includes_indexes() {
        let doc = Document::parse(SAMPLE).unwrap();
        let apps: Vec<_> = doc
            .descendants()
            .filter(|n| n.is_element() && n.tag_name().name() == "app")
            .collect();
        assert!(xpath(apps[0]).contains("/text[1]/body[1]/p[1]/app[1]"));
        assert!(xpath(apps[1]).contains("/p[2]/app[1]"));
    }

    #[test]
    fn run_check_and_project_files_roundtrip() {
        let dir = std::env::temp_dir().join(format!("thorndike-tei-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let xml_path = dir.join("variants.tei.xml");
        fs::write(&xml_path, SAMPLE).unwrap();

        let check = run(
            &TeiWhat::Check {
                file: PathBuf::from("variants.tei.xml"),
            },
            &dir,
        )
        .unwrap();
        assert!(check.is_ok(), "{:?}", check.errors);
        assert_eq!(check.data["file"], "variants.tei.xml");

        let out_path = dir.join("out/variants.jsonl");
        let project = run(
            &TeiWhat::Project {
                file: PathBuf::from("variants.tei.xml"),
                out: PathBuf::from("out/variants.jsonl"),
            },
            &dir,
        )
        .unwrap();
        assert!(project.is_ok(), "{:?}", project.errors);
        assert_eq!(project.data["written"], true);
        let bytes_first = fs::read(&out_path).unwrap();
        assert_eq!(bytes_first.iter().filter(|b| **b == b'\n').count(), 4);
        let second = run(
            &TeiWhat::Project {
                file: xml_path.clone(),
                out: out_path.clone(),
            },
            &dir,
        )
        .unwrap();
        assert!(second.is_ok());
        let bytes_second = fs::read(&out_path).unwrap();
        assert_eq!(bytes_first, bytes_second);

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn run_reports_missing_and_invalid_inputs() {
        let dir = std::env::temp_dir().join(format!("thorndike-tei-miss-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let missing = run(
            &TeiWhat::Check {
                file: PathBuf::from("nope.xml"),
            },
            &dir,
        )
        .unwrap_err();
        assert_eq!(missing.exit_code(), 2);

        fs::write(dir.join("bad.xml"), "<TEI>").unwrap();
        let bad = run(
            &TeiWhat::Check {
                file: PathBuf::from("bad.xml"),
            },
            &dir,
        )
        .unwrap_err();
        assert_eq!(bad.exit_code(), 3);

        fs::write(
            dir.join("inval.xml"),
            r#"<TEI xmlns="http://www.tei-c.org/ns/1.0"><teiHeader/><text/></TEI>"#,
        )
        .unwrap();
        let invalid_out = dir.join("should-not-exist.jsonl");
        let outcome = run(
            &TeiWhat::Project {
                file: PathBuf::from("inval.xml"),
                out: invalid_out.clone(),
            },
            &dir,
        )
        .unwrap();
        assert!(!outcome.is_ok());
        assert_eq!(outcome.data["written"], false);
        assert!(!invalid_out.exists());
        let err = run(
            &TeiWhat::Check {
                file: dir.join("inval.xml"),
            },
            &dir,
        )
        .unwrap();
        assert_eq!(err.exit_code(), 1);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn variant_encoding_requires_internal_location_and_header_parent() {
        let no_loc = SAMPLE.replacen(r#" location="internal""#, "", 1);
        assert!(codes(&analyze(&no_loc).unwrap().outcome).contains(&"E_TEI_ENCODING".to_string()));

        let wrong_parent = SAMPLE.replacen(
            r#"<encodingDesc><variantEncoding method="parallel-segmentation" location="internal"/></encodingDesc>"#,
            "<encodingDesc/>",
            1,
        )
        .replacen("<body>", r#"<body><encodingDesc><variantEncoding method="parallel-segmentation" location="internal"/></encodingDesc>"#, 1);
        assert!(codes(&analyze(&wrong_parent).unwrap().outcome).contains(&"E_TEI_ENCODING".to_string()));

        let foreign_ns = SAMPLE.replacen("<variantEncoding ", r#"<variantEncoding xmlns="urn:other" "#, 1);
        assert!(codes(&analyze(&foreign_ns).unwrap().outcome).contains(&"E_TEI_ENCODING".to_string()));
    }

    #[test]
    fn namespace_ncname_and_shared_xml_id_rules_enforced() {
        let out = analyze(&SAMPLE.replace("</listWit>", "</listWit><witness xml:id=\"extra_w\"/>"))
            .unwrap()
            .outcome;
        assert!(codes(&out).contains(&"E_TEI_WITNESS".to_string()));

        let bad_wit_id = SAMPLE.replacen(r#"xml:id="vol1_1923_c""#, r#"xml:id="a#b""#, 1);
        assert!(codes(&analyze(&bad_wit_id).unwrap().outcome).contains(&"E_TEI_WITNESS_ID".to_string()));

        let shared_id = SAMPLE.replacen(r#"xml:id="v1-p12-01""#, r#"xml:id="vol1_1923_a""#, 1);
        assert!(codes(&analyze(&shared_id).unwrap().outcome).contains(&"E_TEI_VARIANT_DUP".to_string()));

        let non_ns_lem = SAMPLE.replacen(
            r##"<lem wit="#vol1_1923_a #vol1_1923_b">magic</lem>"##,
            r##"<lem xmlns="" wit="#vol1_1923_a #vol1_1923_b">magic</lem>"##,
            1,
        );
        assert!(codes(&analyze(&non_ns_lem).unwrap().outcome).contains(&"E_TEI_LEM".to_string()));

        let double_hash = SAMPLE.replacen("type=\"wording\"", "ana=\"##wording\"", 1);
        assert!(codes(&analyze(&double_hash).unwrap().outcome).contains(&"E_TEI_KIND".to_string()));
    }

    #[test]
    fn span_matches_rejects_inverted_mixed_and_overflow_and_gap_with_text() {
        assert!(!span_matches("scan5", "scan4", "scan5", "scan5"));
        assert!(!span_matches("p12", "scan12", "p12", "scan12"));
        assert!(!span_matches("p12", "p99999999999999999999", "p12", "p12"));
        assert!(span_matches("pxii", "pxiv", "pxii", "pxiii"));
        assert!(!span_matches("pxiv", "pxii", "pxii", "pxiii"));

        let bad_gap = SAMPLE.replacen(
            r##"<rdg wit="#vol1_1923_c">magicke</rdg>"##,
            r##"<rdg wit="#vol1_1923_c">残留文字<gap/></rdg>"##,
            1,
        );
        assert!(codes(&analyze(&bad_gap).unwrap().outcome).contains(&"E_TEI_RDG".to_string()));
        let bad_lem_gap = SAMPLE.replacen(
            r##"<lem wit="#vol1_1923_a #vol1_1923_b">magic</lem>"##,
            r##"<lem wit="#vol1_1923_a #vol1_1923_b"><gap/></lem>"##,
            1,
        );
        assert!(codes(&analyze(&bad_lem_gap).unwrap().outcome).contains(&"E_TEI_LEM".to_string()));
    }

    #[test]
    fn project_refuses_overwriting_source_and_multiple_sibling_apps_indexed_linearly() {
        let dir = std::env::temp_dir().join(format!("thorndike-tei-overwrite-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("v.xml"), SAMPLE).unwrap();
        let err = run(
            &TeiWhat::Project {
                file: PathBuf::from("v.xml"),
                out: PathBuf::from("./v.xml"),
            },
            &dir,
        )
        .unwrap_err();
        assert_eq!(err.exit_code(), 3);
        assert_eq!(fs::read_to_string(dir.join("v.xml")).unwrap(), SAMPLE);

        let mut apps = String::from(
            r#"<TEI xmlns="http://www.tei-c.org/ns/1.0"><teiHeader><encodingDesc><variantEncoding method="parallel-segmentation" location="internal"/></encodingDesc></teiHeader><text><body><listWit><witness xml:id="w1"/><witness xml:id="w2"/></listWit><p>"#,
        );
        for i in 1..=50 {
            let vid = format!("v1-p1-{i:02}");
            apps.push_str(&format!(r##"<app xml:id="{vid}" loc="v1-1-01" type="wording"><lem wit="#w1">a</lem><rdg wit="#w2">b</rdg></app>"##));
        }
        apps.push_str("</p></body></text></TEI>");
        let analysis = analyze(&apps).unwrap();
        assert!(analysis.outcome.is_ok(), "{:?}", analysis.outcome.errors);
        assert_eq!(analysis.lines.len(), 50);
        let last: Value = serde_json::from_str(analysis.lines.last().unwrap()).unwrap();
        assert_eq!(last["tei_xpath"], "/TEI[1]/text[1]/body[1]/p[1]/app[50]");

        let dtd_xml = r#"<!DOCTYPE TEI [ <!ENTITY x "y"> ]><TEI xmlns="http://www.tei-c.org/ns/1.0"/>"#;
        assert_eq!(analyze(dtd_xml).unwrap_err().exit_code(), 3);
        let _ = fs::remove_dir_all(&dir);
    }
}
