//! `termbase`：术语／人名 TBX 机器载体的检查与 Markdown 装配（ADR-0106；ADR-0127；ADR-0129）。
//!
//! 唯一事实源：`baseline/termbase/terms.tbx`、`baseline/termbase/persons.tbx`。
//! `zh/shu-yu-biao.md`、`zh/ren-ming-biao.md` 为 TBX 渲染的装配产物，禁手改。
//!
//! 解析使用只读、命名空间感知的 [`roxmltree`]：不展开 DTD／外部实体（`allow_dtd` 默认关闭），
//! 只接受 XML 预定义实体与字符引用。校验失败时 `render` 不写盘；写盘采用同目录临时文件＋原子替换。

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io::{self, Write as _};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

use roxmltree::{Document, Node};
use serde_json::json;
use sha2::{Digest, Sha256};
use unicode_normalization::UnicodeNormalization;

use crate::cli::TermbaseWhat;
use crate::outcome::{AppError, Outcome};

/// ISO 30042 第 2 版（TBX-Core）命名空间。
const TBX_NS: &str = "urn:iso:std:iso:30042:ed-2";
/// XML 保留命名空间（`xml:lang`）。
const XML_NS: &str = "http://www.w3.org/XML/1998/namespace";
/// 术语 TBX 相对路径。
const TERMS_TBX: &str = "baseline/termbase/terms.tbx";
/// 人名 TBX 相对路径。
const PERSONS_TBX: &str = "baseline/termbase/persons.tbx";
/// 术语装配产物相对路径。
const TERMS_MD: &str = "zh/shu-yu-biao.md";
/// 人名装配产物相对路径。
const PERSONS_MD: &str = "zh/ren-ming-biao.md";

/// 术语表渲染前言（与 GitBook 表格体例一致；禁手改）。
const TERMS_PREAMBLE: &str = "# 术语表\n\n<!-- generated from baseline/termbase/terms.tbx; do not edit -->\n\n\
     > 本文件为 TBX 渲染的装配产物（ADR-0106；ADR-0127）。事实源为 `baseline/termbase/terms.tbx`；\
     经 `thorndike termbase render` 生成，禁手改。\n\n\
     | 键 | 原文 | 译法 | 首现（章或书目） | 依据 | 裁定日期 |\n\
     | --- | --- | --- | --- | --- | --- |\n";

/// 人名表渲染前言（与 GitBook 表格体例一致；禁手改）。
const PERSONS_PREAMBLE: &str = "# 人名表\n\n<!-- generated from baseline/termbase/persons.tbx; do not edit -->\n\n\
     > 本文件为 TBX 渲染的装配产物（ADR-0106；ADR-0127）。事实源为 `baseline/termbase/persons.tbx`；\
     经 `thorndike termbase render` 生成，禁手改。\n\n\
     | 原文 | 别名 | 译法 | 籍属 | 生卒 | 首现（章或书目） | 依据 | 裁定日期 |\n\
     | --- | --- | --- | --- | --- | --- | --- | --- |\n";

/// 词库种类（术语／人名）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Library {
    /// 术语库。
    Terms,
    /// 人名库。
    Persons,
}

impl Library {
    /// TBX 相对路径。
    const fn relpath(self) -> &'static str {
        match self {
            Self::Terms => TERMS_TBX,
            Self::Persons => PERSONS_TBX,
        }
    }

    /// `tbxHeader` 的 `descrip type="profile"` 取值。
    const fn profile(self) -> &'static str {
        match self {
            Self::Terms => "thorndike/term",
            Self::Persons => "thorndike/person",
        }
    }

    /// 新条目 id 前缀（不含短横线）。
    const fn id_prefix(self) -> &'static str {
        match self {
            Self::Terms => "t",
            Self::Persons => "p",
        }
    }

    /// 库类型的人读名称。
    const fn label(self) -> &'static str {
        match self {
            Self::Terms => "术语库",
            Self::Persons => "人名库",
        }
    }
}

/// 一条 TBX 词条（本书最小字段集，见 `baseline/termbase/tbx-profile.md`）。
#[derive(Debug, Clone, Default)]
struct Entry {
    id: String,
    key: String,
    term: String,
    status: String,
    date: String,
    source: String,
    owner: String,
    first_occurrence: String,
    original: String,
    fields: Vec<(String, String)>,
}

impl Entry {
    /// 取一条 `descrip` 的已解码值。
    fn field(&self, name: &str) -> &str {
        field_in(&self.fields, name)
    }
}

/// 在字段表中查找值；缺失返回空串。
fn field_in<'a>(fields: &'a [(String, String)], name: &str) -> &'a str {
    fields
        .iter()
        .find(|(kind, _)| kind == name)
        .map_or("", |(_, value)| value.as_str())
}

/// 读取无命名空间属性。
fn attr<'a, 'input>(node: Node<'a, 'input>, name: &str) -> Option<&'a str> {
    node.attributes()
        .find(|value| value.name() == name && value.namespace().is_none())
        .map(|value| value.value())
}

/// 读取 `xml:lang`。
fn xml_lang<'a, 'input>(node: Node<'a, 'input>) -> Option<&'a str> {
    node.attributes()
        .find(|value| value.name() == "lang" && value.namespace() == Some(XML_NS))
        .map(|value| value.value())
}

/// 是否为 TBX 命名空间下的指定元素。
fn has_tag(node: Node<'_, '_>, name: &str) -> bool {
    node.is_element() && node.tag_name().name() == name && node.tag_name().namespace() == Some(TBX_NS)
}

/// 直接元素子节点。
fn element_children<'a, 'input>(node: Node<'a, 'input>) -> impl Iterator<Item = Node<'a, 'input>> {
    node.children().filter(Node::is_element)
}

/// 元素内全部文本节点拼接（已去除首尾空白；实体已在解析期解码）。
fn element_text(node: Node<'_, '_>) -> String {
    node.descendants()
        .filter(Node::is_text)
        .filter_map(|node| node.text())
        .collect::<String>()
        .trim()
        .to_string()
}

/// 是否为严格的 ISO 8601 日历日期（`YYYY-MM-DD`）。
fn is_iso_date(value: &str) -> bool {
    let bytes = value.as_bytes();
    if bytes.len() != 10 || bytes[4] != b'-' || bytes[7] != b'-' {
        return false;
    }
    let digits_ok = bytes
        .iter()
        .enumerate()
        .all(|(index, byte)| index == 4 || index == 7 || byte.is_ascii_digit());
    if !digits_ok {
        return false;
    }
    let (Some(year), Some(month), Some(day)) = (
        value[0..4].parse::<u32>().ok(),
        value[5..7].parse::<u32>().ok(),
        value[8..10].parse::<u32>().ok(),
    ) else {
        return false;
    };
    (1..=12).contains(&month) && day >= 1 && day <= days_in_month(year, month)
}

/// 指定年月的天数（公历闰年规则）。
fn days_in_month(year: u32, month: u32) -> u32 {
    match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if year.is_multiple_of(400) || (year.is_multiple_of(4) && !year.is_multiple_of(100)) => 29,
        2 => 28,
        _ => 0,
    }
}

/// 新条目的推荐 id：前缀＋`SHA-256(key)` 前 16 位十六进制。
fn recommended_id(library: Library, key: &str) -> String {
    let digest = Sha256::digest(key.as_bytes());
    let mut hex = String::with_capacity(digest.len() * 2);
    for byte in digest {
        use std::fmt::Write as _;
        let _ = write!(hex, "{byte:02x}");
    }
    format!("{}-{}", library.id_prefix(), &hex[..16])
}

/// 排序列键：NFC 折叠（小写）＋NFC 原键＋id。
fn sort_triplet(entry: &Entry) -> (String, String, String) {
    let nfc: String = entry.key.nfc().collect();
    (nfc.to_lowercase(), nfc, entry.id.clone())
}

/// 将 Markdown 表格值折叠换行并转义反斜线与管道符。
fn markdown_cell(value: &str) -> String {
    let flattened: String = value
        .chars()
        .map(|ch| if ch == '\n' || ch == '\r' { ' ' } else { ch })
        .collect();
    flattened.trim().replace('\\', "\\\\").replace('|', "\\|")
}

/// 空值显示为长破折号；否则转义。
fn markdown_optional(value: &str) -> String {
    if value.is_empty() {
        "—".to_string()
    } else {
        markdown_cell(value)
    }
}

/// 渲染术语表（确定性排序与转义）。
fn render_terms(entries: &[Entry]) -> String {
    let mut sorted: Vec<&Entry> = entries.iter().collect();
    sorted.sort_by_cached_key(|entry| sort_triplet(entry));
    let mut out = String::from(TERMS_PREAMBLE);
    for entry in sorted {
        let line = format!(
            "| {} | {} | {} | {} | {} | {} |\n",
            markdown_cell(&entry.key),
            markdown_optional(&entry.original),
            markdown_cell(&entry.term),
            markdown_optional(&entry.first_occurrence),
            markdown_cell(&entry.source),
            markdown_cell(&entry.date),
        );
        out.push_str(&line);
    }
    out
}

/// 渲染人名表（确定性排序与转义）。
fn render_persons(entries: &[Entry]) -> String {
    let mut sorted: Vec<&Entry> = entries.iter().collect();
    sorted.sort_by_cached_key(|entry| sort_triplet(entry));
    let mut out = String::from(PERSONS_PREAMBLE);
    for entry in sorted {
        let line = format!(
            "| {} | {} | {} | {} | {} | {} | {} | {} |\n",
            markdown_cell(&entry.key),
            markdown_optional(entry.field("alias")),
            markdown_cell(&entry.term),
            markdown_optional(entry.field("nationality")),
            markdown_optional(entry.field("life")),
            markdown_optional(&entry.first_occurrence),
            markdown_cell(&entry.source),
            markdown_cell(&entry.date),
        );
        out.push_str(&line);
    }
    out
}

/// `descrip type` 是否属于该库的本书最小剖面。
fn allowed_descrip(library: Library, kind: &str) -> bool {
    const SHARED: &[&str] = &[
        "key",
        "status",
        "date",
        "source",
        "owner",
        "firstOccurrence",
        "original",
        "definition",
        "subjectField",
    ];
    SHARED.contains(&kind) || (library == Library::Persons && matches!(kind, "nationality" | "life" | "alias"))
}

/// 校验根元素及其属性、命名空间。
fn validate_root(root: Node<'_, '_>, relpath: &str, outcome: &mut Outcome) -> bool {
    if !has_tag(root, "tbx") {
        outcome.err(
            "E_TB_ROOT",
            format!(
                "{relpath}: 根元素应为命名空间 {TBX_NS} 下的 tbx，实际为 {}",
                root.tag_name().name()
            ),
        );
        return false;
    }
    for (name, expected) in [("type", "TBX-Core"), ("style", "dct"), ("xml:lang", "en")] {
        let actual = if name == "xml:lang" {
            xml_lang(root)
        } else {
            attr(root, name)
        };
        if actual != Some(expected) {
            outcome.err(
                "E_TB_ROOT",
                format!(
                    "{relpath}: 根元素 {name} 应为 {expected}，实际为 {}",
                    actual.unwrap_or("（缺失）")
                ),
            );
        }
    }
    true
}

/// 解析 `encodingDesc` 中的 `entries=N; keys_unique=M`。
fn encoding_counts(text: &str) -> Result<(usize, usize), String> {
    let mut entries: Option<usize> = None;
    let mut keys_unique: Option<usize> = None;
    for raw in text.split(';') {
        let part = raw.trim();
        if part.is_empty() {
            continue;
        }
        let Some((name, value)) = part.split_once('=') else {
            return Err(format!("字段 {part} 不是 name=value 形式"));
        };
        let name = name.trim();
        let value = value.trim();
        if value.is_empty() || !value.chars().all(|ch| ch.is_ascii_digit()) {
            return Err(format!("字段 {name} 的计数不是非负整数: {value}"));
        }
        let parsed = value
            .parse::<usize>()
            .map_err(|_| format!("字段 {name} 的计数溢出: {value}"))?;
        let slot = match name {
            "entries" => &mut entries,
            "keys_unique" => &mut keys_unique,
            _ => return Err(format!("未知 header 计数字段: {name}")),
        };
        if slot.replace(parsed).is_some() {
            return Err(format!("header 计数字段重复: {name}"));
        }
    }
    match (entries, keys_unique) {
        (Some(entries), Some(keys_unique)) => Ok((entries, keys_unique)),
        _ => Err("encodingDesc 缺少 entries 或 keys_unique".to_string()),
    }
}

/// 校验 `tbxHeader`：profile／profileVersion／sortProfile 与空库计数。
fn validate_header(
    header: Node<'_, '_>,
    library: Library,
    relpath: &str,
    outcome: &mut Outcome,
) -> Option<(usize, usize)> {
    let mut seen = BTreeSet::new();
    let mut values = BTreeMap::new();
    for descrip in element_children(header).filter(|node| has_tag(*node, "descrip")) {
        let Some(kind) = attr(descrip, "type").map(str::trim).filter(|kind| !kind.is_empty()) else {
            outcome.err("E_TB_HEADER", format!("{relpath}: tbxHeader 的 descrip 缺少 type 属性"));
            continue;
        };
        if !seen.insert(kind.to_string()) {
            outcome.err(
                "E_TB_HEADER",
                format!("{relpath}: tbxHeader 的 descrip type 重复: {kind}"),
            );
            continue;
        }
        if !matches!(kind, "profile" | "profileVersion" | "sortProfile") {
            outcome.err(
                "E_TB_HEADER",
                format!("{relpath}: tbxHeader 出现未知 descrip type: {kind}"),
            );
            continue;
        }
        values.insert(kind.to_string(), element_text(descrip));
    }

    for (kind, expected) in [("profile", library.profile()), ("profileVersion", "1")] {
        match values.get(kind) {
            None => outcome.err("E_TB_HEADER", format!("{relpath}: tbxHeader 缺少 descrip type={kind}")),
            Some(actual) if actual != expected => outcome.err(
                "E_TB_HEADER",
                format!("{relpath}: {kind} 应为 {expected}，实际为 {actual}"),
            ),
            Some(_) => {}
        }
    }
    match values.get("sortProfile") {
        None => outcome.err(
            "E_TB_HEADER",
            format!("{relpath}: tbxHeader 缺少 descrip type=sortProfile"),
        ),
        Some(actual) if actual.is_empty() => {
            outcome.err("E_TB_HEADER", format!("{relpath}: sortProfile 不得为空"));
        }
        Some(_) => {}
    }

    let encodings: Vec<Node<'_, '_>> = element_children(header)
        .filter(|node| has_tag(*node, "encodingDesc"))
        .collect();
    if encodings.len() != 1 {
        outcome.err(
            "E_TB_HEADER",
            format!(
                "{relpath}: tbxHeader 必须恰有一个 encodingDesc（实际 {}）",
                encodings.len()
            ),
        );
        return None;
    }
    match encoding_counts(&element_text(encodings[0])) {
        Ok(counts) => Some(counts),
        Err(message) => {
            outcome.err("E_TB_HEADER", format!("{relpath}: {message}"));
            None
        }
    }
}

/// 校验 conceptEntry 直属的 langSec／termSec／term 结构并返回中文主形。
fn parse_lang_sec(node: Node<'_, '_>, relpath: &str, label: &str, outcome: &mut Outcome) -> String {
    if xml_lang(node) != Some("zh-Hans") {
        outcome.err(
            "E_TB_STRUCT",
            format!(
                "{relpath}: {label} 的 langSec 必须为 xml:lang=\"zh-Hans\"，实际为 {}",
                xml_lang(node).unwrap_or("（缺失）")
            ),
        );
    }
    let mut term_secs = Vec::new();
    for child in element_children(node) {
        if has_tag(child, "termSec") {
            term_secs.push(child);
        } else {
            outcome.err(
                "E_TB_STRUCT",
                format!(
                    "{relpath}: {label} 的 langSec 出现非法子元素 {}",
                    child.tag_name().name()
                ),
            );
        }
    }
    if term_secs.len() != 1 {
        outcome.err(
            "E_TB_STRUCT",
            format!(
                "{relpath}: {label} 的 langSec 必须恰有一个 termSec（实际 {}）",
                term_secs.len()
            ),
        );
        return String::new();
    }
    let mut terms = Vec::new();
    for child in element_children(term_secs[0]) {
        if has_tag(child, "term") {
            terms.push(child);
        } else {
            outcome.err(
                "E_TB_STRUCT",
                format!(
                    "{relpath}: {label} 的 termSec 出现非法子元素 {}",
                    child.tag_name().name()
                ),
            );
        }
    }
    if terms.len() != 1 {
        outcome.err(
            "E_TB_STRUCT",
            format!(
                "{relpath}: {label} 的 termSec 必须恰有一个 term（实际 {}）",
                terms.len()
            ),
        );
        return String::new();
    }
    if element_children(terms[0]).next().is_some() {
        outcome.err("E_TB_STRUCT", format!("{relpath}: {label} 的 term 不得包含子元素"));
    }
    element_text(terms[0])
}

/// 解析并校验一条 `conceptEntry`。
fn parse_entry(
    node: Node<'_, '_>,
    library: Library,
    relpath: &str,
    index: usize,
    seen_ids: &mut BTreeSet<String>,
    seen_keys: &mut BTreeSet<String>,
    outcome: &mut Outcome,
) -> Entry {
    let label = format!("第 {index} 条 conceptEntry");
    let id = attr(node, "id").map(str::trim).unwrap_or("").to_string();
    if id.is_empty() {
        outcome.err("E_TB_FIELD", format!("{relpath}: {label} 缺少必填 id 属性"));
    } else {
        if !seen_ids.insert(id.clone()) {
            outcome.err("E_TB_DUP", format!("{relpath}: id 重复（跨库唯一）: {id}"));
        }
        let expected_prefix = format!("{}-", library.id_prefix());
        if !id.starts_with(&expected_prefix) {
            outcome.err(
                "E_TB_ID_PREFIX",
                format!(
                    "{relpath}: {label} 的 id {id} 前缀应为 {expected_prefix}（{}）",
                    library.label()
                ),
            );
        }
    }

    let mut fields: Vec<(String, String)> = Vec::new();
    let mut lang_secs = Vec::new();
    for child in element_children(node) {
        if has_tag(child, "descrip") {
            let Some(kind) = attr(child, "type").map(str::trim).filter(|kind| !kind.is_empty()) else {
                outcome.err("E_TB_DESCRIP", format!("{relpath}: {label} 的 descrip 缺少 type 属性"));
                continue;
            };
            if element_children(child).next().is_some() {
                outcome.err(
                    "E_TB_STRUCT",
                    format!("{relpath}: {label} 的 descrip type={kind} 不得包含子元素"),
                );
            }
            let duplicate = fields.iter().any(|(seen, _)| seen == kind);
            if duplicate {
                outcome.err(
                    "E_TB_DESCRIP",
                    format!("{relpath}: {label} 的 descrip type 重复: {kind}"),
                );
                continue;
            }
            if !allowed_descrip(library, kind) {
                outcome.err(
                    "E_TB_DESCRIP",
                    format!("{relpath}: {label} 出现未知 descrip type: {kind}"),
                );
                continue;
            }
            fields.push((kind.to_string(), element_text(child)));
        } else if has_tag(child, "langSec") {
            lang_secs.push(child);
        } else {
            outcome.err(
                "E_TB_STRUCT",
                format!("{relpath}: {label} 出现非法子元素 {}", child.tag_name().name()),
            );
        }
    }
    let term = if lang_secs.len() == 1 {
        parse_lang_sec(lang_secs[0], relpath, &label, outcome)
    } else {
        outcome.err(
            "E_TB_STRUCT",
            format!("{relpath}: {label} 必须恰有一个 langSec（实际 {}）", lang_secs.len()),
        );
        String::new()
    };

    let entry = Entry {
        id,
        key: field_in(&fields, "key").to_string(),
        term,
        status: field_in(&fields, "status").to_string(),
        date: field_in(&fields, "date").to_string(),
        source: field_in(&fields, "source").to_string(),
        owner: field_in(&fields, "owner").to_string(),
        first_occurrence: field_in(&fields, "firstOccurrence").to_string(),
        original: field_in(&fields, "original").to_string(),
        fields,
    };

    let mut missing = Vec::new();
    for (name, value) in [
        ("key", entry.key.as_str()),
        ("term", entry.term.as_str()),
        ("status", entry.status.as_str()),
        ("date", entry.date.as_str()),
        ("source", entry.source.as_str()),
        ("owner", entry.owner.as_str()),
    ] {
        if value.is_empty() {
            missing.push(name);
        }
    }
    if !missing.is_empty() {
        outcome.err(
            "E_TB_FIELD",
            format!(
                "{relpath}: {label}（id={}）缺少必填字段: {}",
                entry.id,
                missing.join("/")
            ),
        );
    }

    if !entry.key.is_empty() && !seen_keys.insert(entry.key.clone()) {
        outcome.err("E_TB_DUP", format!("{relpath}: key 重复（同库唯一）: {}", entry.key));
    }

    if !matches!(entry.status.as_str(), "current" | "candidate" | "deprecated") {
        outcome.err(
            "E_TB_STATUS",
            format!("{relpath}: 词条 {} 的 status 非法: {}", entry.key, entry.status),
        );
    }

    if !entry.date.is_empty() && !is_iso_date(&entry.date) {
        outcome.err(
            "E_TB_FIELD",
            format!(
                "{relpath}: 词条 {} 的 date 不是合法 ISO 日期（YYYY-MM-DD）: {}",
                entry.key, entry.date
            ),
        );
    }

    if library == Library::Terms && entry.status == "current" {
        let mut missing = Vec::new();
        if entry.field("definition").is_empty() {
            missing.push("definition");
        }
        if entry.field("subjectField").is_empty() {
            missing.push("subjectField");
        }
        if !missing.is_empty() {
            outcome.err(
                "E_TB_FIELD",
                format!(
                    "{relpath}: current 术语条目 {} 缺少必填字段: {}",
                    entry.key,
                    missing.join("/")
                ),
            );
        }
    }

    if library == Library::Persons {
        let mut missing = Vec::new();
        if entry.field("nationality").is_empty() {
            missing.push("nationality");
        }
        if entry.field("life").is_empty() {
            missing.push("life");
        }
        if !missing.is_empty() {
            outcome.err(
                "E_TB_FIELD",
                format!("{relpath}: 人名条目 {} 缺少必填字段: {}", entry.key, missing.join("/")),
            );
        }
    }

    if !entry.key.is_empty() {
        let recommended = recommended_id(library, &entry.key);
        if entry.id != recommended {
            outcome.warn(
                "W_TB_ID_LEGACY",
                format!(
                    "{relpath}: 词条 {} 的 id {} 不是推荐格式 {recommended}（历史显式 id 可接受）",
                    entry.key, entry.id
                ),
            );
        }
    }

    entry
}

/// 解析整份 TBX：根、header、结构、词条与字段。
fn parse_library(
    text: &str,
    library: Library,
    relpath: &str,
    seen_ids: &mut BTreeSet<String>,
    outcome: &mut Outcome,
) -> Vec<Entry> {
    let doc = match Document::parse(text) {
        Ok(doc) => doc,
        Err(error) => {
            outcome.err("E_TB_XML", format!("{relpath}: XML 解析失败: {error}"));
            return Vec::new();
        }
    };
    let root = doc.root_element();
    if !validate_root(root, relpath, outcome) {
        return Vec::new();
    }

    let mut headers = Vec::new();
    let mut texts = Vec::new();
    for child in element_children(root) {
        if has_tag(child, "tbxHeader") {
            headers.push(child);
        } else if has_tag(child, "text") {
            texts.push(child);
        } else {
            outcome.err(
                "E_TB_STRUCT",
                format!("{relpath}: tbx 根出现非法子元素 {}", child.tag_name().name()),
            );
        }
    }
    let header_counts = if headers.len() == 1 {
        validate_header(headers[0], library, relpath, outcome)
    } else {
        outcome.err(
            "E_TB_HEADER",
            format!("{relpath}: tbx 必须恰有一个 tbxHeader（实际 {}）", headers.len()),
        );
        None
    };

    let body = if texts.len() == 1 {
        let mut bodies = Vec::new();
        for child in element_children(texts[0]) {
            if has_tag(child, "body") {
                bodies.push(child);
            } else {
                outcome.err(
                    "E_TB_STRUCT",
                    format!("{relpath}: text 出现非法子元素 {}", child.tag_name().name()),
                );
            }
        }
        if bodies.len() == 1 {
            Some(bodies[0])
        } else {
            outcome.err(
                "E_TB_STRUCT",
                format!("{relpath}: text 必须恰有一个 body（实际 {}）", bodies.len()),
            );
            None
        }
    } else {
        outcome.err(
            "E_TB_STRUCT",
            format!("{relpath}: tbx 必须恰有一个 text（实际 {}）", texts.len()),
        );
        None
    };

    let mut entries = Vec::new();
    let mut seen_keys = BTreeSet::new();
    if let Some(body) = body {
        let mut index = 0;
        for child in element_children(body) {
            if has_tag(child, "conceptEntry") {
                index += 1;
                entries.push(parse_entry(
                    child,
                    library,
                    relpath,
                    index,
                    seen_ids,
                    &mut seen_keys,
                    outcome,
                ));
            } else {
                outcome.err(
                    "E_TB_STRUCT",
                    format!("{relpath}: body 出现非法子元素 {}", child.tag_name().name()),
                );
            }
        }
    }

    if let Some((header_entries, header_keys)) = header_counts {
        if header_entries != entries.len() {
            outcome.err(
                "E_TB_HEADER",
                format!(
                    "{relpath}: header entries={header_entries} 与 body 实际 {} 不符",
                    entries.len()
                ),
            );
        }
        if header_keys != seen_keys.len() {
            outcome.err(
                "E_TB_HEADER",
                format!(
                    "{relpath}: header keys_unique={header_keys} 与实际唯一 key 数 {} 不符",
                    seen_keys.len()
                ),
            );
        }
    }
    entries
}

/// 读取并校验一个 TBX，返回词条与“本库是否无错误”。
fn load_library(
    root: &Path,
    library: Library,
    seen_ids: &mut BTreeSet<String>,
    outcome: &mut Outcome,
) -> Result<(Vec<Entry>, bool), AppError> {
    let relpath = library.relpath();
    let text = fs::read_to_string(root.join(relpath))
        .map_err(|error| AppError::Missing(format!("无法读取 {relpath}: {error}")))?;
    let before = outcome.errors.len();
    let entries = parse_library(&text, library, relpath, seen_ids, outcome);
    let clean = outcome.errors.len() == before;
    Ok((entries, clean))
}

/// 比较 Markdown 装配产物与 TBX 渲染结果。
fn compare_markdown(root: &Path, relpath: &str, expected: &str, outcome: &mut Outcome) {
    match fs::read_to_string(root.join(relpath)) {
        Ok(actual) => {
            if actual != expected {
                outcome.err(
                    "E_TB_MD_DRIFT",
                    format!("{relpath} 与 TBX 渲染产物不一致；请运行 thorndike termbase render（禁手改）"),
                );
            }
        }
        Err(error) => outcome.err("E_TB_MD_READ", format!("无法读取 {relpath}: {error}")),
    }
}

/// 目标是否为符号链接（不存在视为否）。
fn target_is_symlink(path: &Path) -> io::Result<bool> {
    match fs::symlink_metadata(path) {
        Ok(metadata) => Ok(metadata.file_type().is_symlink()),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(false),
        Err(error) => Err(error),
    }
}

/// 临时文件序号（同进程内唯一）。
static TEMP_SEQ: AtomicU64 = AtomicU64::new(0);

/// 同目录临时文件；未提交时析构自动清理。
struct StagedFile {
    target: PathBuf,
    temp: PathBuf,
    committed: bool,
}

impl StagedFile {
    /// 在目标同目录创建并写入临时文件（`create_new` 防符号链接抢占）。
    fn create(target: &Path, contents: &str) -> io::Result<Self> {
        let parent = target.parent().unwrap_or(Path::new("."));
        let file_name = target
            .file_name()
            .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "目标路径没有文件名"))?
            .to_string_lossy()
            .to_string();
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |duration| duration.as_nanos());
        let seq = TEMP_SEQ.fetch_add(1, Ordering::Relaxed);
        let temp = parent.join(format!("{file_name}.tmp-{}-{nanos}-{seq}", std::process::id()));
        let mut file = fs::OpenOptions::new().write(true).create_new(true).open(&temp)?;
        if let Err(error) = file.write_all(contents.as_bytes()).and_then(|()| file.sync_all()) {
            drop(file);
            let _ = fs::remove_file(&temp);
            return Err(error);
        }
        drop(file);
        Ok(Self {
            target: target.to_path_buf(),
            temp,
            committed: false,
        })
    }

    /// 原子替换目标；提交前再次拒绝符号链接。
    fn commit(mut self) -> io::Result<()> {
        if target_is_symlink(&self.target)? {
            return Err(io::Error::new(io::ErrorKind::InvalidInput, "目标为符号链接，拒绝写入"));
        }
        fs::rename(&self.temp, &self.target)?;
        self.committed = true;
        Ok(())
    }
}

impl Drop for StagedFile {
    fn drop(&mut self) {
        if !self.committed {
            let _ = fs::remove_file(&self.temp);
        }
    }
}

/// 先暂存两份产物，再依次原子替换。
fn write_artifacts(root: &Path, terms_markdown: &str, persons_markdown: &str) -> Result<(), AppError> {
    let terms_path = root.join(TERMS_MD);
    let persons_path = root.join(PERSONS_MD);
    let staged_terms = StagedFile::create(&terms_path, terms_markdown)
        .map_err(|error| AppError::Data(format!("无法写入 {TERMS_MD}: {error}")))?;
    let staged_persons = StagedFile::create(&persons_path, persons_markdown)
        .map_err(|error| AppError::Data(format!("无法写入 {PERSONS_MD}: {error}")))?;
    staged_terms
        .commit()
        .map_err(|error| AppError::Data(format!("无法写入 {TERMS_MD}: {error}")))?;
    staged_persons
        .commit()
        .map_err(|error| AppError::Data(format!("无法写入 {PERSONS_MD}: {error}")))?;
    Ok(())
}

/// `termbase check`：只读校验 TBX 与装配产物一致性。
fn check(root: &Path) -> Result<Outcome, AppError> {
    let mut outcome = Outcome::new(json!({"terms": 0, "persons": 0}));
    let mut seen_ids = BTreeSet::new();
    let (terms, terms_clean) = load_library(root, Library::Terms, &mut seen_ids, &mut outcome)?;
    let (persons, persons_clean) = load_library(root, Library::Persons, &mut seen_ids, &mut outcome)?;

    if terms_clean {
        compare_markdown(root, TERMS_MD, &render_terms(&terms), &mut outcome);
    }
    if persons_clean {
        compare_markdown(root, PERSONS_MD, &render_persons(&persons), &mut outcome);
    }

    outcome.data["terms"] = json!(terms.len());
    outcome.data["persons"] = json!(persons.len());
    Ok(outcome)
}

/// `termbase render`：验证通过后原子写出两份 Markdown 装配产物。
fn render(root: &Path) -> Result<Outcome, AppError> {
    let mut outcome = Outcome::new(json!({"terms": 0, "persons": 0}));
    let mut seen_ids = BTreeSet::new();
    let (terms, _) = load_library(root, Library::Terms, &mut seen_ids, &mut outcome)?;
    let (persons, _) = load_library(root, Library::Persons, &mut seen_ids, &mut outcome)?;
    outcome.data["terms"] = json!(terms.len());
    outcome.data["persons"] = json!(persons.len());
    if !outcome.is_ok() {
        return Ok(outcome);
    }

    for relpath in [TERMS_MD, PERSONS_MD] {
        match target_is_symlink(&root.join(relpath)) {
            Ok(true) => outcome.err("E_TB_TARGET", format!("{relpath} 为符号链接，拒绝写入")),
            Ok(false) => {}
            Err(error) => outcome.err("E_TB_TARGET", format!("无法检查 {relpath} 的写入目标: {error}")),
        }
    }
    if !outcome.is_ok() {
        return Ok(outcome);
    }

    write_artifacts(root, &render_terms(&terms), &render_persons(&persons))?;
    Ok(outcome)
}

/// 执行 `termbase` 子命令。
pub fn run(what: TermbaseWhat, root: &Path) -> Result<Outcome, AppError> {
    match what {
        TermbaseWhat::Check => check(root),
        TermbaseWhat::Render => render(root),
        TermbaseWhat::Sync { what } => crate::termbase_sync::run(&what, root),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    const TERMS_PROFILE: &str = "thorndike/term";
    const PERSONS_PROFILE: &str = "thorndike/person";

    fn tbx_doc(profile: &str, header: &str, body: &str) -> String {
        format!(
            "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n\
             <tbx xmlns=\"urn:iso:std:iso:30042:ed-2\" style=\"dct\" type=\"TBX-Core\" xml:lang=\"en\">\n\
             <tbxHeader><fileDesc><sourceDesc><p>测试</p></sourceDesc></fileDesc>\
             <encodingDesc><p>{header}</p></encodingDesc>\
             <descrip type=\"profile\">{profile}</descrip>\
             <descrip type=\"profileVersion\">1</descrip>\
             <descrip type=\"sortProfile\">v1</descrip></tbxHeader>\
             <text><body>{body}</body></text></tbx>\n"
        )
    }

    fn empty_doc(profile: &str) -> String {
        tbx_doc(profile, "entries=0; keys_unique=0", "")
    }

    fn term_entry(id: &str, key: &str, status: &str, term: &str, extra: &str) -> String {
        format!(
            "<conceptEntry id=\"{id}\">\
             <descrip type=\"key\">{key}</descrip>\
             <descrip type=\"status\">{status}</descrip>\
             <descrip type=\"date\">2026-12-18</descrip>\
             <descrip type=\"source\">通行译名</descrip>\
             <descrip type=\"owner\">术语员</descrip>\
             <descrip type=\"firstOccurrence\">vol01/ch01</descrip>\
             {extra}\
             <langSec xml:lang=\"zh-Hans\"><termSec><term>{term}</term></termSec></langSec>\
             </conceptEntry>"
        )
    }

    fn current_term(id: &str, key: &str, term: &str, extra: &str) -> String {
        term_entry(
            id,
            key,
            "current",
            term,
            &format!(
                "<descrip type=\"definition\">定义</descrip>\
                 <descrip type=\"subjectField\">思想史</descrip>{extra}"
            ),
        )
    }

    fn person_entry(id: &str, key: &str, extra: &str) -> String {
        format!(
            "<conceptEntry id=\"{id}\">\
             <descrip type=\"key\">{key}</descrip>\
             <descrip type=\"status\">current</descrip>\
             <descrip type=\"date\">2026-12-18</descrip>\
             <descrip type=\"source\">通行译名</descrip>\
             <descrip type=\"owner\">术语员</descrip>\
             <descrip type=\"firstOccurrence\">vol01/ch01</descrip>\
             <descrip type=\"definition\">定义</descrip>\
             <descrip type=\"subjectField\">思想史</descrip>\
             <descrip type=\"nationality\">德国</descrip>\
             <descrip type=\"life\">1770–1831</descrip>\
             {extra}\
             <langSec xml:lang=\"zh-Hans\"><termSec><term>黑格尔</term></termSec></langSec>\
             </conceptEntry>"
        )
    }

    fn temp_root(tag: &str, terms: &str, persons: &str) -> std::path::PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "thorndike-tb-{tag}-{}-{}",
            std::process::id(),
            TEMP_SEQ.fetch_add(1, Ordering::Relaxed)
        ));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(dir.join("baseline/termbase")).unwrap();
        fs::create_dir_all(dir.join("zh")).unwrap();
        fs::write(dir.join(TERMS_TBX), terms).unwrap();
        fs::write(dir.join(PERSONS_TBX), persons).unwrap();
        dir
    }

    fn codes(outcome: &Outcome) -> Vec<&str> {
        outcome.errors.iter().map(|finding| finding.code.as_str()).collect()
    }

    fn messages(outcome: &Outcome) -> String {
        outcome
            .errors
            .iter()
            .map(|finding| finding.message.as_str())
            .collect::<Vec<_>>()
            .join("\n")
    }

    #[test]
    fn renders_checks_and_is_idempotent() {
        let terms = tbx_doc(
            TERMS_PROFILE,
            "entries=1; keys_unique=1",
            &current_term("t-1", "magic", "魔法", ""),
        );
        let persons = tbx_doc(
            PERSONS_PROFILE,
            "entries=1; keys_unique=1",
            &person_entry("p-1", "Hegel", "<descrip type=\"alias\">G.W.F. Hegel</descrip>"),
        );
        let root = temp_root("ok", &terms, &persons);

        let rendered = run(TermbaseWhat::Render, &root).unwrap();
        assert!(rendered.is_ok(), "{:?}", rendered.errors);
        assert!(rendered.warnings.iter().any(|warning| warning.code == "W_TB_ID_LEGACY"));

        let terms_md = fs::read_to_string(root.join(TERMS_MD)).unwrap();
        assert!(terms_md.contains("| magic | — | 魔法 | vol01/ch01 | 通行译名 | 2026-12-18 |"));
        assert!(!terms_md.contains("magu"));
        assert!(!terms_md.contains("magc"));
        let persons_md = fs::read_to_string(root.join(PERSONS_MD)).unwrap();
        assert!(persons_md.contains("| Hegel | G.W.F. Hegel | 黑格尔 | 德国 | 1770–1831 | vol01/ch01 |"));

        let checked = run(TermbaseWhat::Check, &root).unwrap();
        assert!(checked.is_ok(), "{:?}", checked.errors);
        assert_eq!(checked.data["terms"], 1);
        assert_eq!(checked.data["persons"], 1);

        let first_terms = fs::read(root.join(TERMS_MD)).unwrap();
        let first_persons = fs::read(root.join(PERSONS_MD)).unwrap();
        let rerendered = run(TermbaseWhat::Render, &root).unwrap();
        assert!(rerendered.is_ok(), "{:?}", rerendered.errors);
        assert_eq!(fs::read(root.join(TERMS_MD)).unwrap(), first_terms);
        assert_eq!(fs::read(root.join(PERSONS_MD)).unwrap(), first_persons);
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn flags_hand_edited_markdown() {
        let terms = tbx_doc(
            TERMS_PROFILE,
            "entries=1; keys_unique=1",
            &current_term("t-1", "magic", "魔法", ""),
        );
        let root = temp_root("drift", &terms, &empty_doc(PERSONS_PROFILE));
        let _ = run(TermbaseWhat::Render, &root).unwrap();
        fs::write(root.join(TERMS_MD), "手改\n").unwrap();
        let checked = run(TermbaseWhat::Check, &root).unwrap();
        assert!(codes(&checked).contains(&"E_TB_MD_DRIFT"));
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn flags_invalid_status() {
        let terms = tbx_doc(
            TERMS_PROFILE,
            "entries=1; keys_unique=1",
            &term_entry("t-1", "magic", "bogus", "魔法", ""),
        );
        let root = temp_root("status", &terms, &empty_doc(PERSONS_PROFILE));
        let checked = run(TermbaseWhat::Check, &root).unwrap();
        assert!(codes(&checked).contains(&"E_TB_STATUS"), "{:?}", checked.errors);
        assert!(messages(&checked).contains("bogus"));
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn accepts_multiple_descrips_on_one_line_and_namespace_prefixes() {
        let entry = "<tbx:conceptEntry id=\"t-1\">\
            <tbx:descrip type=\"key\">magic</tbx:descrip><tbx:descrip type=\"status\">current</tbx:descrip>\
            <tbx:descrip type=\"date\">2026-12-18</tbx:descrip><tbx:descrip type=\"source\">通行译名</tbx:descrip>\
            <tbx:descrip type=\"owner\">术语员</tbx:descrip><tbx:descrip type=\"definition\">定义</tbx:descrip>\
            <tbx:descrip type=\"subjectField\">思想史</tbx:descrip>\
            <tbx:langSec xml:lang=\"zh-Hans\"><tbx:termSec><tbx:term>魔法</tbx:term></tbx:termSec></tbx:langSec>\
            </tbx:conceptEntry>";
        let terms = format!(
            "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n\
             <tbx:tbx xmlns:tbx=\"urn:iso:std:iso:30042:ed-2\" style=\"dct\" type=\"TBX-Core\" xml:lang=\"en\">\
             <tbx:tbxHeader><tbx:fileDesc><tbx:sourceDesc><tbx:p>测试</tbx:p></tbx:sourceDesc></tbx:fileDesc>\
             <tbx:encodingDesc><tbx:p>entries=1; keys_unique=1</tbx:p></tbx:encodingDesc>\
             <tbx:descrip type=\"profile\">{TERMS_PROFILE}</tbx:descrip>\
             <tbx:descrip type=\"profileVersion\">1</tbx:descrip>\
             <tbx:descrip type=\"sortProfile\">v1</tbx:descrip></tbx:tbxHeader>\
             <tbx:text><tbx:body>{entry}</tbx:body></tbx:text></tbx:tbx>\n"
        );
        let root = temp_root("prefix", &terms, &empty_doc(PERSONS_PROFILE));
        let rendered = run(TermbaseWhat::Render, &root).unwrap();
        assert!(rendered.is_ok(), "{:?}", rendered.errors);
        let checked = run(TermbaseWhat::Check, &root).unwrap();
        assert!(checked.is_ok(), "{:?}", checked.errors);
        assert_eq!(checked.data["terms"], 1);
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn decodes_entities_and_escapes_pipes_and_newlines() {
        let entry = term_entry(
            "t-1",
            "magic &amp; ritual",
            "current",
            "魔法&#x4E0E;仪式",
            "<descrip type=\"definition\">定义</descrip><descrip type=\"subjectField\">思想史</descrip>",
        )
        .replace(
            "<descrip type=\"source\">通行译名</descrip>",
            "<descrip type=\"source\">a&#124;b\nc</descrip>",
        );
        let terms = tbx_doc(TERMS_PROFILE, "entries=1; keys_unique=1", &entry);
        let root = temp_root("entities", &terms, &empty_doc(PERSONS_PROFILE));
        let rendered = run(TermbaseWhat::Render, &root).unwrap();
        assert!(rendered.is_ok(), "{:?}", rendered.errors);
        let markdown = fs::read_to_string(root.join(TERMS_MD)).unwrap();
        assert!(markdown.contains("| magic & ritual | — | 魔法与仪式 |"));
        assert!(markdown.contains("a\\|b c"));
        assert!(
            markdown
                .lines()
                .any(|line| line.starts_with("| magic & ritual |") && line.contains("a\\|b c"))
        );
        let checked = run(TermbaseWhat::Check, &root).unwrap();
        assert!(checked.is_ok(), "{:?}", checked.errors);
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn rejects_unclosed_xml() {
        let terms = "<tbx xmlns=\"urn:iso:std:iso:30042:ed-2\"><text><body></text></tbx>";
        let root = temp_root("unclosed", terms, &empty_doc(PERSONS_PROFILE));
        let checked = run(TermbaseWhat::Check, &root).unwrap();
        assert!(codes(&checked).contains(&"E_TB_XML"), "{:?}", checked.errors);
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn empty_library_is_valid_and_renders_headers_only() {
        let root = temp_root("empty", &empty_doc(TERMS_PROFILE), &empty_doc(PERSONS_PROFILE));
        let rendered = run(TermbaseWhat::Render, &root).unwrap();
        assert!(rendered.is_ok(), "{:?}", rendered.errors);
        assert_eq!(fs::read_to_string(root.join(TERMS_MD)).unwrap(), render_terms(&[]));
        assert_eq!(fs::read_to_string(root.join(PERSONS_MD)).unwrap(), render_persons(&[]));
        let checked = run(TermbaseWhat::Check, &root).unwrap();
        assert!(checked.is_ok(), "{:?}", checked.errors);
        assert_eq!(checked.data["terms"], 0);
        assert_eq!(checked.data["persons"], 0);
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn rejects_header_count_mismatch() {
        let too_many = tbx_doc(
            TERMS_PROFILE,
            "entries=2; keys_unique=1",
            &current_term("t-1", "magic", "魔法", ""),
        );
        let root = temp_root("header-many", &too_many, &empty_doc(PERSONS_PROFILE));
        let checked = run(TermbaseWhat::Check, &root).unwrap();
        assert!(codes(&checked).contains(&"E_TB_HEADER"), "{:?}", checked.errors);
        assert!(messages(&checked).contains("entries=2"));
        let _ = fs::remove_dir_all(&root);

        let too_few = tbx_doc(
            TERMS_PROFILE,
            "entries=0; keys_unique=0",
            &current_term("t-1", "magic", "魔法", ""),
        );
        let root = temp_root("header-zero", &too_few, &empty_doc(PERSONS_PROFILE));
        let checked = run(TermbaseWhat::Check, &root).unwrap();
        assert!(codes(&checked).contains(&"E_TB_HEADER"), "{:?}", checked.errors);
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn rejects_duplicate_ids_and_keys() {
        let duplicate_ids = format!(
            "{}{}",
            current_term("t-1", "alpha", "甲", ""),
            current_term("t-1", "beta", "乙", "")
        );
        let terms = tbx_doc(TERMS_PROFILE, "entries=2; keys_unique=2", &duplicate_ids);
        let root = temp_root("dup-id", &terms, &empty_doc(PERSONS_PROFILE));
        let checked = run(TermbaseWhat::Check, &root).unwrap();
        assert!(codes(&checked).contains(&"E_TB_DUP"), "{:?}", checked.errors);
        assert!(messages(&checked).contains("id 重复"));
        let _ = fs::remove_dir_all(&root);

        let duplicate_keys = format!(
            "{}{}",
            current_term("t-1", "magic", "魔法", ""),
            current_term("t-2", "magic", "魔法", "")
        );
        let terms = tbx_doc(TERMS_PROFILE, "entries=2; keys_unique=1", &duplicate_keys);
        let root = temp_root("dup-key", &terms, &empty_doc(PERSONS_PROFILE));
        let checked = run(TermbaseWhat::Check, &root).unwrap();
        assert!(codes(&checked).contains(&"E_TB_DUP"), "{:?}", checked.errors);
        assert!(messages(&checked).contains("key 重复"));
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn rejects_unknown_and_duplicate_descrips() {
        let entry = term_entry(
            "t-1",
            "magic",
            "current",
            "魔法",
            "<descrip type=\"bogus\">x</descrip><descrip type=\"status\">candidate</descrip>\
             <descrip type=\"definition\">定义</descrip><descrip type=\"subjectField\">思想史</descrip>",
        );
        let terms = tbx_doc(TERMS_PROFILE, "entries=1; keys_unique=1", &entry);
        let root = temp_root("descrip", &terms, &empty_doc(PERSONS_PROFILE));
        let checked = run(TermbaseWhat::Check, &root).unwrap();
        assert!(codes(&checked).contains(&"E_TB_DESCRIP"), "{:?}", checked.errors);
        assert!(messages(&checked).contains("bogus"));
        assert!(messages(&checked).contains("status"));
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn current_terms_require_definition_and_subject_field() {
        let entry = term_entry("t-1", "magic", "current", "魔法", "");
        let terms = tbx_doc(TERMS_PROFILE, "entries=1; keys_unique=1", &entry);
        let root = temp_root("current-fields", &terms, &empty_doc(PERSONS_PROFILE));
        let checked = run(TermbaseWhat::Check, &root).unwrap();
        assert!(codes(&checked).contains(&"E_TB_FIELD"), "{:?}", checked.errors);
        assert!(messages(&checked).contains("definition"));
        assert!(messages(&checked).contains("subjectField"));
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn current_persons_do_not_require_term_definition_fields() {
        let entry = "<conceptEntry id=\"p-1\">\
             <descrip type=\"key\">Hegel</descrip><descrip type=\"status\">current</descrip>\
             <descrip type=\"date\">2026-12-18</descrip><descrip type=\"source\">通行译名</descrip>\
             <descrip type=\"owner\">术语员</descrip>\
             <descrip type=\"nationality\">德国</descrip><descrip type=\"life\">1770–1831</descrip>\
             <langSec xml:lang=\"zh-Hans\"><termSec><term>黑格尔</term></termSec></langSec>\
             </conceptEntry>";
        let persons = tbx_doc(PERSONS_PROFILE, "entries=1; keys_unique=1", entry);
        let root = temp_root("person-current", &empty_doc(TERMS_PROFILE), &persons);
        let checked = run(TermbaseWhat::Check, &root).unwrap();
        assert!(
            !codes(&checked).contains(&"E_TB_FIELD"),
            "person current 不应要求 definition/subjectField: {:?}",
            checked.errors
        );
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn persons_require_nationality_and_life() {
        let entry = "<conceptEntry id=\"p-1\">\
             <descrip type=\"key\">Hegel</descrip><descrip type=\"status\">current</descrip>\
             <descrip type=\"date\">2026-12-18</descrip><descrip type=\"source\">通行译名</descrip>\
             <descrip type=\"owner\">术语员</descrip><descrip type=\"definition\">定义</descrip>\
             <descrip type=\"subjectField\">思想史</descrip>\
             <langSec xml:lang=\"zh-Hans\"><termSec><term>黑格尔</term></termSec></langSec>\
             </conceptEntry>";
        let persons = tbx_doc(PERSONS_PROFILE, "entries=1; keys_unique=1", entry);
        let root = temp_root("person-fields", &empty_doc(TERMS_PROFILE), &persons);
        let checked = run(TermbaseWhat::Check, &root).unwrap();
        assert!(codes(&checked).contains(&"E_TB_FIELD"), "{:?}", checked.errors);
        assert!(messages(&checked).contains("nationality"));
        assert!(messages(&checked).contains("life"));
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn rejects_invalid_dates_but_accepts_leap_days() {
        let bad = term_entry("t-1", "magic", "candidate", "魔法", "").replace("2026-12-18", "2026-02-30");
        let terms = tbx_doc(TERMS_PROFILE, "entries=1; keys_unique=1", &bad);
        let root = temp_root("date-bad", &terms, &empty_doc(PERSONS_PROFILE));
        let checked = run(TermbaseWhat::Check, &root).unwrap();
        assert!(codes(&checked).contains(&"E_TB_FIELD"), "{:?}", checked.errors);
        assert!(messages(&checked).contains("date"));
        let _ = fs::remove_dir_all(&root);

        let leap = term_entry("t-1", "magic", "candidate", "魔法", "").replace("2026-12-18", "2024-02-29");
        let terms = tbx_doc(TERMS_PROFILE, "entries=1; keys_unique=1", &leap);
        let root = temp_root("date-leap", &terms, &empty_doc(PERSONS_PROFILE));
        let rendered = run(TermbaseWhat::Render, &root).unwrap();
        assert!(rendered.is_ok(), "{:?}", rendered.errors);
        let checked = run(TermbaseWhat::Check, &root).unwrap();
        assert!(checked.is_ok(), "{:?}", checked.errors);
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn enforces_id_prefix_and_recommended_ids() {
        let recommended = recommended_id(Library::Terms, "magic");
        assert_eq!(recommended.len(), 18);
        let terms = tbx_doc(
            TERMS_PROFILE,
            "entries=1; keys_unique=1",
            &current_term(&recommended, "magic", "魔法", ""),
        );
        let root = temp_root("id-good", &terms, &empty_doc(PERSONS_PROFILE));
        let rendered = run(TermbaseWhat::Render, &root).unwrap();
        assert!(rendered.is_ok(), "{:?}", rendered.errors);
        assert!(!rendered.warnings.iter().any(|warning| warning.code == "W_TB_ID_LEGACY"));
        let _ = fs::remove_dir_all(&root);

        let terms = tbx_doc(
            TERMS_PROFILE,
            "entries=1; keys_unique=1",
            &current_term("p-1", "magic", "魔法", ""),
        );
        let root = temp_root("id-prefix", &terms, &empty_doc(PERSONS_PROFILE));
        let checked = run(TermbaseWhat::Check, &root).unwrap();
        assert!(codes(&checked).contains(&"E_TB_ID_PREFIX"), "{:?}", checked.errors);
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn rejects_wrong_root_and_profile() {
        let wrong_ns = empty_doc(TERMS_PROFILE).replace("urn:iso:std:iso:30042:ed-2", "urn:example:wrong");
        let root = temp_root("root-ns", &wrong_ns, &empty_doc(PERSONS_PROFILE));
        let checked = run(TermbaseWhat::Check, &root).unwrap();
        assert!(codes(&checked).contains(&"E_TB_ROOT"), "{:?}", checked.errors);
        let _ = fs::remove_dir_all(&root);

        let wrong_profile = empty_doc(PERSONS_PROFILE);
        let root = temp_root("root-profile", &wrong_profile, &empty_doc(PERSONS_PROFILE));
        let checked = run(TermbaseWhat::Check, &root).unwrap();
        assert!(codes(&checked).contains(&"E_TB_HEADER"), "{:?}", checked.errors);
        assert!(messages(&checked).contains("profile"));
        let _ = fs::remove_dir_all(&root);

        let wrong_type = empty_doc(TERMS_PROFILE).replace("TBX-Core", "TBX-Lite");
        let root = temp_root("root-type", &wrong_type, &empty_doc(PERSONS_PROFILE));
        let checked = run(TermbaseWhat::Check, &root).unwrap();
        assert!(codes(&checked).contains(&"E_TB_ROOT"), "{:?}", checked.errors);
        let _ = fs::remove_dir_all(&root);

        let wrong_style = empty_doc(TERMS_PROFILE).replace("style=\"dct\"", "style=\"gen\"");
        let root = temp_root("root-style", &wrong_style, &empty_doc(PERSONS_PROFILE));
        let checked = run(TermbaseWhat::Check, &root).unwrap();
        assert!(codes(&checked).contains(&"E_TB_ROOT"), "{:?}", checked.errors);
        let _ = fs::remove_dir_all(&root);

        let wrong_lang = empty_doc(TERMS_PROFILE).replace("xml:lang=\"en\"", "xml:lang=\"zh\"");
        let root = temp_root("root-lang", &wrong_lang, &empty_doc(PERSONS_PROFILE));
        let checked = run(TermbaseWhat::Check, &root).unwrap();
        assert!(codes(&checked).contains(&"E_TB_ROOT"), "{:?}", checked.errors);
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn rejects_malformed_header_and_encoding_counts() {
        let missing_sort = tbx_doc(TERMS_PROFILE, "entries=0; keys_unique=0", "")
            .replace("<descrip type=\"sortProfile\">v1</descrip>", "");
        let root = temp_root("header-sort", &missing_sort, &empty_doc(PERSONS_PROFILE));
        let checked = run(TermbaseWhat::Check, &root).unwrap();
        assert!(codes(&checked).contains(&"E_TB_HEADER"), "{:?}", checked.errors);
        let _ = fs::remove_dir_all(&root);

        let empty_sort = tbx_doc(TERMS_PROFILE, "entries=0; keys_unique=0", "").replace(
            "<descrip type=\"sortProfile\">v1</descrip>",
            "<descrip type=\"sortProfile\"></descrip>",
        );
        let root = temp_root("header-sort-empty", &empty_sort, &empty_doc(PERSONS_PROFILE));
        let checked = run(TermbaseWhat::Check, &root).unwrap();
        assert!(codes(&checked).contains(&"E_TB_HEADER"), "{:?}", checked.errors);
        let _ = fs::remove_dir_all(&root);

        let bad_counts = tbx_doc(TERMS_PROFILE, "entries=x; keys_unique=0", "");
        let root = temp_root("header-counts", &bad_counts, &empty_doc(PERSONS_PROFILE));
        let checked = run(TermbaseWhat::Check, &root).unwrap();
        assert!(codes(&checked).contains(&"E_TB_HEADER"), "{:?}", checked.errors);
        assert!(messages(&checked).contains("entries"));
        let _ = fs::remove_dir_all(&root);

        let missing_key_count = tbx_doc(TERMS_PROFILE, "entries=0", "");
        let root = temp_root("header-count-missing", &missing_key_count, &empty_doc(PERSONS_PROFILE));
        let checked = run(TermbaseWhat::Check, &root).unwrap();
        assert!(codes(&checked).contains(&"E_TB_HEADER"), "{:?}", checked.errors);
        let _ = fs::remove_dir_all(&root);

        let duplicate_count = tbx_doc(TERMS_PROFILE, "entries=0; entries=0; keys_unique=0", "");
        let root = temp_root("header-count-dup", &duplicate_count, &empty_doc(PERSONS_PROFILE));
        let checked = run(TermbaseWhat::Check, &root).unwrap();
        assert!(codes(&checked).contains(&"E_TB_HEADER"), "{:?}", checked.errors);
        let _ = fs::remove_dir_all(&root);

        let unknown_count = tbx_doc(TERMS_PROFILE, "entries=0; keys_unique=0; extra=1", "");
        let root = temp_root("header-count-unknown", &unknown_count, &empty_doc(PERSONS_PROFILE));
        let checked = run(TermbaseWhat::Check, &root).unwrap();
        assert!(codes(&checked).contains(&"E_TB_HEADER"), "{:?}", checked.errors);
        assert!(messages(&checked).contains("extra"));
        let _ = fs::remove_dir_all(&root);

        let malformed_count = tbx_doc(TERMS_PROFILE, "entries=0; keys_unique", "");
        let root = temp_root("header-count-malformed", &malformed_count, &empty_doc(PERSONS_PROFILE));
        let checked = run(TermbaseWhat::Check, &root).unwrap();
        assert!(codes(&checked).contains(&"E_TB_HEADER"), "{:?}", checked.errors);
        let _ = fs::remove_dir_all(&root);

        let overflow_count = tbx_doc(TERMS_PROFILE, "entries=999999999999999999999999; keys_unique=0", "");
        let root = temp_root("header-count-overflow", &overflow_count, &empty_doc(PERSONS_PROFILE));
        let checked = run(TermbaseWhat::Check, &root).unwrap();
        assert!(codes(&checked).contains(&"E_TB_HEADER"), "{:?}", checked.errors);
        let _ = fs::remove_dir_all(&root);

        let duplicate_encoding = empty_doc(TERMS_PROFILE).replace(
            "<encodingDesc><p>entries=0; keys_unique=0</p></encodingDesc>",
            "<encodingDesc><p>entries=0; keys_unique=0</p></encodingDesc>\
             <encodingDesc><p>entries=0; keys_unique=0</p></encodingDesc>",
        );
        let root = temp_root("header-encoding", &duplicate_encoding, &empty_doc(PERSONS_PROFILE));
        let checked = run(TermbaseWhat::Check, &root).unwrap();
        assert!(codes(&checked).contains(&"E_TB_HEADER"), "{:?}", checked.errors);
        let _ = fs::remove_dir_all(&root);

        let unknown_header = tbx_doc(TERMS_PROFILE, "entries=0; keys_unique=0", "").replace(
            "<descrip type=\"sortProfile\">v1</descrip>",
            "<descrip type=\"sortProfile\">v1</descrip><descrip type=\"bogus\">x</descrip>",
        );
        let root = temp_root("header-unknown", &unknown_header, &empty_doc(PERSONS_PROFILE));
        let checked = run(TermbaseWhat::Check, &root).unwrap();
        assert!(codes(&checked).contains(&"E_TB_HEADER"), "{:?}", checked.errors);
        assert!(messages(&checked).contains("bogus"));
        let _ = fs::remove_dir_all(&root);

        let duplicate_profile = empty_doc(TERMS_PROFILE).replace(
            "<descrip type=\"profileVersion\">1</descrip>",
            "<descrip type=\"profile\">thorndike/term</descrip>\
             <descrip type=\"profileVersion\">1</descrip>",
        );
        let root = temp_root("header-profile-dup", &duplicate_profile, &empty_doc(PERSONS_PROFILE));
        let checked = run(TermbaseWhat::Check, &root).unwrap();
        assert!(codes(&checked).contains(&"E_TB_HEADER"), "{:?}", checked.errors);
        let _ = fs::remove_dir_all(&root);

        let missing_type = empty_doc(TERMS_PROFILE).replace(
            "<descrip type=\"sortProfile\">v1</descrip>",
            "<descrip>no-type</descrip><descrip type=\"sortProfile\">v1</descrip>",
        );
        let root = temp_root("header-descrip-no-type", &missing_type, &empty_doc(PERSONS_PROFILE));
        let checked = run(TermbaseWhat::Check, &root).unwrap();
        assert!(codes(&checked).contains(&"E_TB_HEADER"), "{:?}", checked.errors);
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn rejects_missing_lang_sec_and_unknown_children() {
        let entry = "<conceptEntry id=\"t-1\">\
             <descrip type=\"key\">magic</descrip><descrip type=\"status\">candidate</descrip>\
             <descrip type=\"date\">2026-12-18</descrip><descrip type=\"source\">通行译名</descrip>\
             <descrip type=\"owner\">术语员</descrip><unknown/>\
             </conceptEntry>";
        let terms = tbx_doc(TERMS_PROFILE, "entries=1; keys_unique=1", entry);
        let root = temp_root("lang-missing", &terms, &empty_doc(PERSONS_PROFILE));
        let checked = run(TermbaseWhat::Check, &root).unwrap();
        assert!(codes(&checked).contains(&"E_TB_STRUCT"), "{:?}", checked.errors);
        assert!(codes(&checked).contains(&"E_TB_FIELD"), "{:?}", checked.errors);
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn rejects_descrip_and_lang_structure_errors() {
        let entry = "<conceptEntry id=\"t-1\">\
            <descrip>no-type</descrip>\
            <descrip type=\"key\">magic</descrip>\
            <descrip type=\"status\">candidate<inner/></descrip>\
            <descrip type=\"date\">2026-12-18</descrip>\
            <descrip type=\"source\">通行译名</descrip>\
            <descrip type=\"owner\">术语员</descrip>\
            <langSec xml:lang=\"zh-Hant\"><junk/><termSec><term><inner/></term><extra/></termSec></langSec>\
            </conceptEntry>\
            <conceptEntry id=\"t-2\">\
            <descrip type=\"key\">other</descrip><descrip type=\"status\">candidate</descrip>\
            <descrip type=\"date\">2026-12-18</descrip><descrip type=\"source\">通行译名</descrip>\
            <descrip type=\"owner\">术语员</descrip>\
            <langSec xml:lang=\"zh-Hans\"><termSec><term>甲</term></termSec></langSec>\
            <langSec xml:lang=\"zh-Hans\"><termSec><term>乙</term></termSec></langSec>\
            </conceptEntry>";
        let terms = tbx_doc(TERMS_PROFILE, "entries=2; keys_unique=2", entry);
        let root = temp_root("lang-structure", &terms, &empty_doc(PERSONS_PROFILE));
        let checked = run(TermbaseWhat::Check, &root).unwrap();
        assert!(codes(&checked).contains(&"E_TB_DESCRIP"), "{:?}", checked.errors);
        assert!(codes(&checked).contains(&"E_TB_STRUCT"), "{:?}", checked.errors);
        assert!(messages(&checked).contains("缺少 type"));
        assert!(messages(&checked).contains("zh-Hans"));
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn rejects_illegal_root_text_and_body_children() {
        let body = "<unknown/><conceptEntry id=\"t-1\"><descrip type=\"key\">a</descrip></conceptEntry>";
        let terms = tbx_doc(TERMS_PROFILE, "entries=1; keys_unique=1", body)
            .replace("<text>", "<text><bogus/>")
            .replace("<tbxHeader>", "<extra/><tbxHeader>");
        let root = temp_root("structure-children", &terms, &empty_doc(PERSONS_PROFILE));
        let checked = run(TermbaseWhat::Check, &root).unwrap();
        assert!(codes(&checked).contains(&"E_TB_STRUCT"), "{:?}", checked.errors);
        assert!(messages(&checked).contains("unknown"));
        assert!(messages(&checked).contains("bogus"));
        assert!(messages(&checked).contains("extra"));
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn rejects_multiple_headers_texts_and_bodies() {
        let duplicated_header = empty_doc(TERMS_PROFILE).replace(
            "<text>",
            "<tbxHeader><encodingDesc><p>entries=0; keys_unique=0</p></encodingDesc></tbxHeader><text>",
        );
        let root = temp_root("multi-header", &duplicated_header, &empty_doc(PERSONS_PROFILE));
        let checked = run(TermbaseWhat::Check, &root).unwrap();
        assert!(codes(&checked).contains(&"E_TB_HEADER"), "{:?}", checked.errors);
        let _ = fs::remove_dir_all(&root);

        let duplicated_text = empty_doc(TERMS_PROFILE).replace("</text>", "</text><text><body/></text>");
        let root = temp_root("multi-text", &duplicated_text, &empty_doc(PERSONS_PROFILE));
        let checked = run(TermbaseWhat::Check, &root).unwrap();
        assert!(codes(&checked).contains(&"E_TB_STRUCT"), "{:?}", checked.errors);
        assert!(messages(&checked).contains("text"));
        let _ = fs::remove_dir_all(&root);

        let duplicated_body = empty_doc(TERMS_PROFILE).replace("<body>", "<body></body><body>");
        let root = temp_root("multi-body", &duplicated_body, &empty_doc(PERSONS_PROFILE));
        let checked = run(TermbaseWhat::Check, &root).unwrap();
        assert!(codes(&checked).contains(&"E_TB_STRUCT"), "{:?}", checked.errors);
        assert!(messages(&checked).contains("body"));
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn rejects_missing_id_attribute() {
        let entry = current_term("t-1", "magic", "魔法", "").replace(" id=\"t-1\"", "");
        let terms = tbx_doc(TERMS_PROFILE, "entries=1; keys_unique=1", &entry);
        let root = temp_root("id-missing", &terms, &empty_doc(PERSONS_PROFILE));
        let checked = run(TermbaseWhat::Check, &root).unwrap();
        assert!(codes(&checked).contains(&"E_TB_FIELD"), "{:?}", checked.errors);
        assert!(messages(&checked).contains("id"));
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn render_failure_writes_nothing() {
        let duplicate_keys = format!(
            "{}{}",
            current_term("t-1", "magic", "魔法", ""),
            current_term("t-2", "magic", "魔法", "")
        );
        let terms = tbx_doc(TERMS_PROFILE, "entries=2; keys_unique=1", &duplicate_keys);
        let root = temp_root("render-fail", &terms, &empty_doc(PERSONS_PROFILE));
        fs::write(root.join(TERMS_MD), "手改术语\n").unwrap();
        fs::write(root.join(PERSONS_MD), "手改人名\n").unwrap();
        let rendered = run(TermbaseWhat::Render, &root).unwrap();
        assert!(!rendered.is_ok(), "{:?}", rendered.errors);
        assert!(codes(&rendered).contains(&"E_TB_DUP"));
        assert_eq!(fs::read_to_string(root.join(TERMS_MD)).unwrap(), "手改术语\n");
        assert_eq!(fs::read_to_string(root.join(PERSONS_MD)).unwrap(), "手改人名\n");
        let _ = fs::remove_dir_all(&root);
    }

    #[cfg(unix)]
    fn make_symlink(target: &Path, link: &Path) -> io::Result<()> {
        std::os::unix::fs::symlink(target, link)
    }

    #[cfg(windows)]
    fn make_symlink(target: &Path, link: &Path) -> io::Result<()> {
        std::os::windows::fs::symlink_file(target, link)
    }

    #[cfg(any(unix, windows))]
    #[test]
    fn rejects_symlink_target() {
        let terms = tbx_doc(
            TERMS_PROFILE,
            "entries=1; keys_unique=1",
            &current_term("t-1", "magic", "魔法", ""),
        );
        let root = temp_root("symlink", &terms, &empty_doc(PERSONS_PROFILE));
        let sentinel = root.join("sentinel.txt");
        fs::write(&sentinel, "不可覆盖\n").unwrap();
        let link = root.join(TERMS_MD);
        if make_symlink(&sentinel, &link).is_err() {
            eprintln!("跳过符号链接测试：当前 Windows 环境未授予创建符号链接的权限");
            let _ = fs::remove_dir_all(&root);
            return;
        }
        let rendered = run(TermbaseWhat::Render, &root).unwrap();
        assert!(codes(&rendered).contains(&"E_TB_TARGET"), "{:?}", rendered.errors);
        assert_eq!(fs::read_to_string(&sentinel).unwrap(), "不可覆盖\n");
        assert!(!root.join(PERSONS_MD).exists());
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn write_failure_is_data_error_and_cleans_temps() {
        let terms = tbx_doc(
            TERMS_PROFILE,
            "entries=1; keys_unique=1",
            &current_term("t-1", "magic", "魔法", ""),
        );
        let root = temp_root("write-fail", &terms, &empty_doc(PERSONS_PROFILE));
        fs::create_dir(root.join(TERMS_MD)).unwrap();
        let error = run(TermbaseWhat::Render, &root).unwrap_err();
        assert_eq!(error.exit_code(), 3);
        let leftovers: Vec<_> = fs::read_dir(root.join("zh"))
            .unwrap()
            .filter_map(Result::ok)
            .filter(|entry| entry.file_name().to_string_lossy().contains(".tmp-"))
            .collect();
        assert!(leftovers.is_empty(), "临时文件未清理: {leftovers:?}");
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn missing_tbx_is_missing_input() {
        let root = std::env::temp_dir().join(format!(
            "thorndike-tb-missing-{}-{}",
            std::process::id(),
            TEMP_SEQ.fetch_add(1, Ordering::Relaxed)
        ));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(&root).unwrap();
        let error = run(TermbaseWhat::Check, &root).unwrap_err();
        assert_eq!(error.exit_code(), 2);
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn check_reports_missing_markdown() {
        let root = temp_root("md-missing", &empty_doc(TERMS_PROFILE), &empty_doc(PERSONS_PROFILE));
        let checked = run(TermbaseWhat::Check, &root).unwrap();
        assert!(codes(&checked).contains(&"E_TB_MD_READ"), "{:?}", checked.errors);
        assert!(!root.join(TERMS_MD).exists());
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn sort_is_deterministic_and_person_alias_and_original_render() {
        let terms = format!(
            "{}{}",
            current_term("t-2", "Zulu", "祖鲁", "<descrip type=\"original\">Zulu</descrip>"),
            current_term("t-1", "alpha", "阿尔法", "")
        );
        let terms = tbx_doc(TERMS_PROFILE, "entries=2; keys_unique=2", &terms);
        let persons = tbx_doc(
            PERSONS_PROFILE,
            "entries=1; keys_unique=1",
            &person_entry("p-1", "Hegel", "<descrip type=\"alias\">G.W.F. Hegel</descrip>"),
        );
        let root = temp_root("sort", &terms, &persons);
        let rendered = run(TermbaseWhat::Render, &root).unwrap();
        assert!(rendered.is_ok(), "{:?}", rendered.errors);
        let markdown = fs::read_to_string(root.join(TERMS_MD)).unwrap();
        let alpha = markdown.find("| alpha |").unwrap();
        let zulu = markdown.find("| Zulu |").unwrap();
        assert!(alpha < zulu);
        assert!(markdown.contains("| Zulu | Zulu | 祖鲁 |"));
        assert!(
            fs::read_to_string(root.join(PERSONS_MD))
                .unwrap()
                .contains("| Hegel | G.W.F. Hegel | 黑格尔 |")
        );
        let _ = fs::remove_dir_all(&root);
    }
}
