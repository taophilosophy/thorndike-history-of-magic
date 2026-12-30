//! `errata`：全局勘误表的校验与人读渲染（001-I1、ADR-0148）。
//!
//! 唯一登记面为按卷分片 `baseline/errata/shards/errata-vol01…08.jsonl`（ADR-0148 条 1）：
//! 每分片只收本卷记录，卷号与文件名一致，历史号 `E-0001–E-0999` 保留、卷 N 新号自 `E-N001` 起。
//! `baseline/errata/errata.jsonl` 与 `baseline/errata/errata.md` 均为生成产物（禁手改）：
//! 前者由 `errata render --merge` 从八分片确定性装配，后者由同一渲染路径生成。
//! 记录契约 `baseline/errata/errata.schema.json` 与
//! `specs/001-critical-en-base-text/contracts/errata-jsonl.md`。
//!
//! 内部原则（D-16，2026-12-22）：以重印或再版的为默认正确文本，通常不必专门加注；
//! 明显的语法疏忽、重复、漏字等“手滑”性质的错误在译文中直接改正，通常不出注；
//! 仅对影响学术理解的实质性差异或残留错误出注。所有差异均登记于本表。

use std::collections::BTreeSet;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};

use clap::Subcommand;
use serde_json::{Map, Value, json};
use unicode_normalization::UnicodeNormalization;

use crate::outcome::{AppError, Outcome};
use crate::util::{page_label_kind, rel};

/// 默认机器事实源路径（相对 `--root`）：由分片合并装配的产物，禁手改。
pub const DEFAULT_INPUT: &str = "baseline/errata/errata.jsonl";
/// 默认人读渲染产物路径（相对 `--root`）。
pub const DEFAULT_OUTPUT: &str = "baseline/errata/errata.md";
/// 默认按卷分片目录（相对 `--root`，ADR-0148 条 1.1）。
pub const DEFAULT_SHARDS: &str = "baseline/errata/shards";
/// 分片卷数（卷 I–VIII）；分片集合固定，空卷保留空文件。
pub const SHARD_VOLUMES: u8 = 8;
/// 卷分片文件名的前缀与后缀（中间为两位卷号）。
const SHARD_STEM: (&str, &str) = ("errata-vol", ".jsonl");

const CLASSIFICATIONS: &[&str] = &[
    "slip_grammar",
    "slip_duplication",
    "slip_omission",
    "slip_typo",
    "substantive",
    "residual_error",
    "typesetting_only",
    "other",
];
const DISPOSITIONS: &[&str] = &["direct_correct", "note", "record_only", "unresolved"];
const STATUSES: &[&str] = &["recorded", "verified", "unresolved"];
const DEFAULT_SOURCES: &[&str] = &["reprint", "first_printing", "errata_page"];
/// 差异来源类别：两印真实异文、`en/` 转写偏离两印共同读法、原书目录自身排印错误
/// （`catalog_error`：各印同误、非异文，指向 CONTENTS 页而非正文；D-23／ADR-0162）、
/// 出版方自印勘误页（`printed_erratum`：文末 ERRATA AND ADDENDA，权威性最高，
/// 以 `errata_page` 对象承载；ADR-0166）。
const COMPARISON_TYPES: &[&str] = &[
    "printing_variant",
    "transcription_error",
    "catalog_error",
    "printed_erratum",
];
const RECORD_KEYS: &[&str] = &[
    "id",
    "volume",
    "chapter",
    "printed_page",
    "locator",
    "first_printing",
    "reprint",
    "errata_page",
    "default_text",
    "default_source",
    "classification",
    "annotation_required",
    "disposition",
    "status",
    "comparison_type",
    "evidence",
    "recorded_at",
    "notes",
    "adjudicator",
    "second_read",
    "escalation",
];
/// 裁定主体（ADR-0149 条 3.1）。
const ADJUDICATORS: &[&str] = &["ai_chain", "user", "legacy"];
/// 升级状态（ADR-0149 条 3.3）。
const ESCALATIONS: &[&str] = &["none", "to_user_pending", "to_user_decided"];
/// 记录顶层**必填**字段；须与 `errata.schema.json` 的 `required` 完全一致（ADR-0171 同源校验）。
const RECORD_REQUIRED: &[&str] = &[
    "id",
    "volume",
    "chapter",
    "printed_page",
    "locator",
    "first_printing",
    "default_text",
    "default_source",
    "classification",
    "annotation_required",
    "disposition",
    "status",
    "evidence",
    "recorded_at",
    "comparison_type",
];
const READING_KEYS: &[&str] = &["edition", "witness", "text"];
const ERRATA_PAGE_KEYS: &[&str] = &["witness", "scan_page", "text"];

/// `thorndike errata` 子命令。
#[derive(Debug, Clone, PartialEq, Eq, Subcommand)]
pub enum ErrataWhat {
    /// 校验 JSONL 勘误表（字段、枚举、原则一致性、编号唯一）；`--shards` 改为逐分片校验
    Check {
        /// JSONL 勘误表（相对 `--root` 或绝对路径；缺省 `baseline/errata/errata.jsonl`）
        #[arg(long)]
        file: Option<PathBuf>,
        /// 按卷分片目录（相对 `--root` 或绝对路径；单独 `--shards` 时取 `baseline/errata/shards`）
        #[arg(
            long,
            value_name = "DIR",
            num_args = 0..=1,
            default_missing_value = "baseline/errata/shards"
        )]
        shards: Option<PathBuf>,
    },
    /// 由 JSONL 渲染人读 Markdown（确定性输出；`--check` 只校验不写盘）；`--merge` 改为分片合并装配
    Render {
        /// JSONL 勘误表（相对 `--root` 或绝对路径；缺省 `baseline/errata/errata.jsonl`）
        ///
        /// 与 `--merge` 同用时表示装配产物路径（即 merge 的输出）。
        #[arg(long)]
        file: Option<PathBuf>,
        /// 输出 Markdown（相对 `--root` 或绝对路径；缺省 `baseline/errata/errata.md`）
        #[arg(long)]
        out: Option<PathBuf>,
        /// 仅校验既有输出与渲染结果一致，不写盘
        #[arg(long)]
        check: bool,
        /// 由按卷分片合并装配 `errata.jsonl` 并渲染人读表（相对 `--root` 或绝对路径；单独 `--merge` 时取 `baseline/errata/shards`）
        #[arg(
            long,
            value_name = "DIR",
            num_args = 0..=1,
            default_missing_value = "baseline/errata/shards"
        )]
        merge: Option<PathBuf>,
    },
}

/// 一种印次的读法。
#[derive(Debug, Clone)]
struct Reading {
    edition: String,
    witness: String,
    text: String,
}

/// 出版方自印勘误页（文末 `ERRATA AND ADDENDA`）给出的订正读法（ADR-0166）。
#[derive(Debug, Clone)]
struct ErrataPage {
    witness: String,
    scan_page: String,
    text: String,
}

/// 一条已校验的勘误记录。
#[derive(Debug, Clone)]
struct Record {
    id: String,
    volume: u8,
    chapter: String,
    printed_page: String,
    locator: String,
    first: Reading,
    /// `printed_erratum` 时可为 `None`：以自印勘误页为第三来源，重印读法不必存在。
    reprint: Option<Reading>,
    /// 仅 `printed_erratum` 使用。
    errata_page: Option<ErrataPage>,
    default_text: String,
    default_source: String,
    classification: String,
    annotation_required: bool,
    disposition: String,
    status: String,
    comparison_type: String,
    evidence: Vec<String>,
    recorded_at: String,
    notes: String,
    /// 裁定主体（ADR-0149 条 3.1）；缺失等同 `legacy`。
    adjudicator: String,
    /// 二读记录（ADR-0149 条 3.2）；仅 `adjudicator=ai_chain` 必填。
    second_read: Option<SecondRead>,
    /// 升级状态（ADR-0149 条 3.3）。
    escalation: String,
}

/// 二读（盲读子代理）记录。
#[derive(Debug, Clone)]
struct SecondRead {
    agent: String,
    model: String,
    chosen_reading: String,
    agrees: bool,
}

type Problems = Vec<(String, String)>;

fn push(errors: &mut Problems, code: &str, message: impl Into<String>) {
    errors.push((code.to_string(), message.into()));
}

fn unknown_keys(obj: &Map<String, Value>, allowed: &[&str], label: &str, errors: &mut Problems) -> bool {
    let mut ok = true;
    for key in obj.keys() {
        if !allowed.contains(&key.as_str()) {
            push(errors, "E_ERRATA_FIELD", format!("{label} 含未知字段 {key}"));
            ok = false;
        }
    }
    ok
}

/// 解析二读记录（ADR-0149 条 3.2）：`agent`、`model`、`chosen_reading`、`agrees`。
fn parse_second_read(value: &Value, errors: &mut Problems) -> SecondRead {
    let Some(obj) = value.as_object() else {
        push(errors, "E_ERRATA_READ", "second_read 须为对象");
        return SecondRead {
            agent: String::new(),
            model: String::new(),
            chosen_reading: String::new(),
            agrees: false,
        };
    };
    unknown_keys(
        obj,
        &["agent", "model", "chosen_reading", "agrees"],
        "second_read",
        errors,
    );
    let agent = text_field(obj, "agent", "second_read", false, errors);
    let model = text_field(obj, "model", "second_read", false, errors);
    let chosen_reading = match obj.get("chosen_reading") {
        Some(Value::String(s)) => s.clone(),
        _ => {
            push(errors, "E_ERRATA_READ", "second_read.chosen_reading 须为字符串");
            String::new()
        }
    };
    let agrees = match obj.get("agrees").and_then(Value::as_bool) {
        Some(value) => value,
        None => {
            push(errors, "E_ERRATA_READ", "second_read.agrees 须为布尔值");
            false
        }
    };
    SecondRead {
        agent,
        model,
        chosen_reading,
        agrees,
    }
}

fn text_field(obj: &Map<String, Value>, key: &str, label: &str, allow_empty: bool, errors: &mut Problems) -> String {
    match obj.get(key) {
        Some(Value::String(s)) if allow_empty || !s.is_empty() => s.clone(),
        Some(Value::String(_)) => {
            push(errors, "E_ERRATA_FIELD", format!("{label}.{key} 不得为空"));
            String::new()
        }
        _ => {
            push(errors, "E_ERRATA_FIELD", format!("{label}.{key} 缺失或非字符串"));
            String::new()
        }
    }
}

fn bool_field(obj: &Map<String, Value>, key: &str, errors: &mut Problems) -> bool {
    match obj.get(key) {
        Some(Value::Bool(b)) => *b,
        _ => {
            push(errors, "E_ERRATA_FIELD", format!("字段 {key} 缺失或非布尔值"));
            false
        }
    }
}

fn parse_reading(value: &Value, label: &str, errors: &mut Problems) -> Reading {
    let Some(obj) = value.as_object() else {
        push(errors, "E_ERRATA_FIELD", format!("{label} 须为对象"));
        return Reading {
            edition: String::new(),
            witness: String::new(),
            text: String::new(),
        };
    };
    unknown_keys(obj, READING_KEYS, label, errors);
    Reading {
        edition: text_field(obj, "edition", label, false, errors),
        witness: text_field(obj, "witness", label, false, errors),
        text: text_field(obj, "text", label, true, errors),
    }
}

/// 解析 `errata_page` 对象（出版方自印勘误页；ADR-0166）。
fn parse_errata_page(value: &Value, label: &str, errors: &mut Problems) -> ErrataPage {
    let Some(obj) = value.as_object() else {
        push(errors, "E_ERRATA_FIELD", format!("{label} 须为对象"));
        return ErrataPage {
            witness: String::new(),
            scan_page: String::new(),
            text: String::new(),
        };
    };
    unknown_keys(obj, ERRATA_PAGE_KEYS, label, errors);
    ErrataPage {
        witness: text_field(obj, "witness", label, false, errors),
        scan_page: text_field(obj, "scan_page", label, false, errors),
        text: text_field(obj, "text", label, true, errors),
    }
}

fn is_leap_year(year: u32) -> bool {
    (year.is_multiple_of(4) && !year.is_multiple_of(100)) || year.is_multiple_of(400)
}

fn days_in_month(year: u32, month: u32) -> u32 {
    match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if is_leap_year(year) => 29,
        2 => 28,
        _ => 0,
    }
}

fn valid_date(value: &str) -> bool {
    let bytes = value.as_bytes();
    if bytes.len() != 10 || bytes[4] != b'-' || bytes[7] != b'-' {
        return false;
    }
    if !bytes
        .iter()
        .enumerate()
        .all(|(i, b)| i == 4 || i == 7 || b.is_ascii_digit())
    {
        return false;
    }
    let year: u32 = value[0..4].parse().unwrap_or(0);
    let month: u32 = value[5..7].parse().unwrap_or(0);
    let day: u32 = value[8..10].parse().unwrap_or(0);
    (1900..=9999).contains(&year) && (1..=12).contains(&month) && day >= 1 && day <= days_in_month(year, month)
}

fn valid_id(id: &str) -> bool {
    let Some(rest) = id.strip_prefix("E-") else {
        return false;
    };
    rest.len() >= 4 && rest.bytes().all(|b| b.is_ascii_digit())
}

/// 解析并校验单条记录；返回全部问题（空则合法）。
fn parse_record(value: &Value) -> Result<Record, Problems> {
    let mut errors: Problems = Vec::new();
    let Some(obj) = value.as_object() else {
        push(&mut errors, "E_ERRATA_FIELD", "每行须为 JSON 对象");
        return Err(errors);
    };
    unknown_keys(obj, RECORD_KEYS, "记录", &mut errors);

    let id = text_field(obj, "id", "记录", false, &mut errors);
    if !id.is_empty() && !valid_id(&id) {
        push(
            &mut errors,
            "E_ERRATA_ID",
            format!("id 格式应为 E-<4 位以上数字>：{id}"),
        );
    }
    let volume = match obj.get("volume").and_then(Value::as_u64) {
        Some(v) if (1..=8).contains(&v) => v as u8,
        _ => {
            push(&mut errors, "E_ERRATA_FIELD", "volume 须为 1..=8 的整数");
            0
        }
    };
    let chapter = text_field(obj, "chapter", "记录", false, &mut errors);
    let printed_page = text_field(obj, "printed_page", "记录", false, &mut errors);
    let locator = text_field(obj, "locator", "记录", false, &mut errors);
    let first = match obj.get("first_printing") {
        Some(v) => parse_reading(v, "first_printing", &mut errors),
        None => {
            push(&mut errors, "E_ERRATA_FIELD", "缺少 first_printing 对象");
            Reading {
                edition: String::new(),
                witness: String::new(),
                text: String::new(),
            }
        }
    };
    let reprint = obj.get("reprint").map(|v| parse_reading(v, "reprint", &mut errors));
    let errata_page = obj
        .get("errata_page")
        .map(|v| parse_errata_page(v, "errata_page", &mut errors));
    let default_text = text_field(obj, "default_text", "记录", true, &mut errors);
    let default_source = text_field(obj, "default_source", "记录", false, &mut errors);
    let comparison_type_early = text_field(obj, "comparison_type", "记录", false, &mut Vec::new());
    if !default_source.is_empty() && !DEFAULT_SOURCES.contains(&default_source.as_str()) {
        push(
            &mut errors,
            "E_ERRATA_FIELD",
            format!("default_source 非法：{default_source}（允许 reprint／first_printing／errata_page）"),
        );
    } else if comparison_type_early == "catalog_error" {
        // 目录排印错误：两印同误，`default_text` 是订正后的正确读法，无须等于任一印文本；
        // 仅要求两印文本相同（见后文 catalog_error 分支）。
    } else if default_source == "reprint" {
        match &reprint {
            Some(r) if default_text == r.text => {}
            Some(_) => push(
                &mut errors,
                "E_ERRATA_DEFAULT",
                "default_source=reprint 时 default_text 须等于 reprint.text",
            ),
            None => push(
                &mut errors,
                "E_ERRATA_DEFAULT",
                "default_source=reprint 但缺少 reprint 对象",
            ),
        }
    } else if default_source == "first_printing" && default_text != first.text {
        push(
            &mut errors,
            "E_ERRATA_DEFAULT",
            "default_source=first_printing 时 default_text 须等于 first_printing.text",
        );
    } else if default_source == "errata_page" {
        match &errata_page {
            Some(e) if default_text == e.text => {}
            Some(_) => push(
                &mut errors,
                "E_ERRATA_DEFAULT",
                "default_source=errata_page 时 default_text 须等于 errata_page.text",
            ),
            None => push(
                &mut errors,
                "E_ERRATA_DEFAULT",
                "default_source=errata_page 但缺少 errata_page 对象",
            ),
        }
    }
    let classification = text_field(obj, "classification", "记录", false, &mut errors);
    if !classification.is_empty() && !CLASSIFICATIONS.contains(&classification.as_str()) {
        push(
            &mut errors,
            "E_ERRATA_CLASS",
            format!("classification 非法：{classification}"),
        );
    }
    let annotation_required = bool_field(obj, "annotation_required", &mut errors);
    let disposition = text_field(obj, "disposition", "记录", false, &mut errors);
    if !disposition.is_empty() && !DISPOSITIONS.contains(&disposition.as_str()) {
        push(
            &mut errors,
            "E_ERRATA_CLASS",
            format!("disposition 非法：{disposition}"),
        );
    }
    let status = text_field(obj, "status", "记录", false, &mut errors);
    if !status.is_empty() && !STATUSES.contains(&status.as_str()) {
        push(&mut errors, "E_ERRATA_CLASS", format!("status 非法：{status}"));
    }
    let evidence = match obj.get("evidence") {
        Some(Value::Array(items)) => {
            let mut out = Vec::new();
            for (i, item) in items.iter().enumerate() {
                match item.as_str() {
                    Some(s) if !s.is_empty() => out.push(s.to_string()),
                    _ => push(&mut errors, "E_ERRATA_FIELD", format!("evidence[{i}] 须为非空字符串")),
                }
            }
            if out.is_empty() && items.is_empty() {
                push(&mut errors, "E_ERRATA_FIELD", "evidence 至少须有 1 项");
            }
            out
        }
        _ => {
            push(&mut errors, "E_ERRATA_FIELD", "evidence 缺失或非数组");
            Vec::new()
        }
    };
    let recorded_at = text_field(obj, "recorded_at", "记录", false, &mut errors);
    if !recorded_at.is_empty() && !valid_date(&recorded_at) {
        push(
            &mut errors,
            "E_ERRATA_DATE",
            format!("recorded_at 须为 YYYY-MM-DD：{recorded_at}"),
        );
    }
    let comparison_type = text_field(obj, "comparison_type", "记录", false, &mut errors);
    if !comparison_type.is_empty() && !COMPARISON_TYPES.contains(&comparison_type.as_str()) {
        push(
            &mut errors,
            "E_ERRATA_FIELD",
            format!(
                "comparison_type 非法：{comparison_type}（允许 printing_variant／transcription_error／catalog_error／printed_erratum）"
            ),
        );
    }
    let notes = match obj.get("notes") {
        Some(Value::String(s)) => s.clone(),
        Some(_) => {
            push(&mut errors, "E_ERRATA_FIELD", "notes 须为字符串");
            String::new()
        }
        None => String::new(),
    };

    // 原则一致性：仅实质性差异或残留错误出注；手滑类直改不出注；纯排版仅登记。
    let is_slip = classification.starts_with("slip_");
    match disposition.as_str() {
        "note" => {
            if !annotation_required {
                push(
                    &mut errors,
                    "E_ERRATA_CLASS",
                    "disposition=note 要求 annotation_required=true",
                );
            }
            if !matches!(classification.as_str(), "substantive" | "residual_error") {
                push(
                    &mut errors,
                    "E_ERRATA_CLASS",
                    "仅实质性差异（substantive）或残留错误（residual_error）可出注",
                );
            }
        }
        "direct_correct" => {
            if annotation_required {
                push(&mut errors, "E_ERRATA_CLASS", "disposition=direct_correct 不得要求出注");
            }
            if !is_slip {
                push(
                    &mut errors,
                    "E_ERRATA_CLASS",
                    "disposition=direct_correct 仅适用于手滑类（slip_*）",
                );
            }
        }
        "record_only" => {
            if annotation_required {
                push(&mut errors, "E_ERRATA_CLASS", "disposition=record_only 不得要求出注");
            }
            // 目录排印错误（catalog_error）亦属只登记不出注，允许 slip_typo 搭配 record_only。
            if !matches!(classification.as_str(), "typesetting_only" | "other") && comparison_type != "catalog_error" {
                push(
                    &mut errors,
                    "E_ERRATA_CLASS",
                    "disposition=record_only 仅适用于纯排版（typesetting_only）、其他（other）或目录排印错误（catalog_error）",
                );
            }
        }
        "unresolved" if annotation_required => {
            push(
                &mut errors,
                "E_ERRATA_CLASS",
                "disposition=unresolved 时 annotation_required 须为 false",
            );
        }
        _ => {}
    }
    if (status == "unresolved") != (disposition == "unresolved") {
        push(
            &mut errors,
            "E_ERRATA_CLASS",
            "status=unresolved 与 disposition=unresolved 须同时出现",
        );
    }
    if classification == "other" && notes.is_empty() {
        push(
            &mut errors,
            "E_ERRATA_CLASS",
            "classification=other 时 notes 须说明判定",
        );
    }
    // 差异来源分四类：两印真实异文要求两读法不同；`en/` 转写偏离两印共同读法时两读法相同；
    // 目录排印错误（catalog_error）各印同误，两读法亦相同，分类限排印类；
    // 出版方自印勘误页（printed_erratum）以 errata_page 为第三来源，text 为订正读法。
    match comparison_type.as_str() {
        "printing_variant" => match &reprint {
            Some(r) if classification != "typesetting_only" && classification != "other" && first.text == r.text => {
                push(
                    &mut errors,
                    "E_ERRATA_FIELD",
                    "comparison_type=printing_variant 要求 first_printing.text 与 reprint.text 不同",
                );
            }
            None => push(
                &mut errors,
                "E_ERRATA_FIELD",
                "comparison_type=printing_variant 要求提供 reprint 对象",
            ),
            _ => {}
        },
        "transcription_error"
            if !matches!(
                classification.as_str(),
                "slip_grammar" | "slip_duplication" | "slip_omission" | "slip_typo"
            ) =>
        {
            push(
                &mut errors,
                "E_ERRATA_CLASS",
                "comparison_type=transcription_error 仅适用于手滑类（slip_*）",
            );
        }
        "catalog_error" => {
            if !matches!(classification.as_str(), "slip_typo" | "typesetting_only") {
                push(
                    &mut errors,
                    "E_ERRATA_CLASS",
                    "comparison_type=catalog_error 仅适用于目录排印类（slip_typo／typesetting_only）",
                );
            }
            match &reprint {
                Some(r) if first.text != r.text => push(
                    &mut errors,
                    "E_ERRATA_FIELD",
                    "comparison_type=catalog_error 要求各印同误（first_printing.text 与 reprint.text 相同）",
                ),
                Some(_) => {}
                None => push(
                    &mut errors,
                    "E_ERRATA_FIELD",
                    "comparison_type=catalog_error 要求提供 reprint 对象（各印同误的对照）",
                ),
            }
            if annotation_required {
                push(
                    &mut errors,
                    "E_ERRATA_FIELD",
                    "comparison_type=catalog_error 不作读者可见译注（annotation_required 须为 false）",
                );
            }
        }
        "printed_erratum" => {
            // 出版方自印勘误页（ADR-0166）：必须有 errata_page；不得再要求出注以外的手滑直改
            // ——勘误页本身即读者可见的订正声明，故处置限 direct_correct／note／record_only。
            if errata_page.is_none() {
                push(
                    &mut errors,
                    "E_ERRATA_FIELD",
                    "comparison_type=printed_erratum 要求提供 errata_page 对象",
                );
            }
            if !matches!(
                classification.as_str(),
                "slip_grammar"
                    | "slip_duplication"
                    | "slip_omission"
                    | "slip_typo"
                    | "substantive"
                    | "residual_error"
                    | "typesetting_only"
                    | "other"
            ) {
                push(
                    &mut errors,
                    "E_ERRATA_CLASS",
                    "comparison_type=printed_erratum 的 classification 须为合法差异性质",
                );
            }
        }
        _ => {}
    }

    // 三读链（ADR-0149 条 3）：裁定主体、二读记录与升级状态。三者为**可选**字段
    // （历史条目缺失等同 legacy，见条 3.5），故不能用 `text_field`（后者缺失即报错）。
    let adjudicator = match obj.get("adjudicator") {
        None => "legacy".to_string(),
        Some(Value::String(s)) if ADJUDICATORS.contains(&s.as_str()) => s.clone(),
        Some(Value::String(s)) => {
            push(
                &mut errors,
                "E_ERRATA_FIELD",
                format!("adjudicator 非法：{s}（允许 ai_chain／user／legacy）"),
            );
            s.clone()
        }
        Some(_) => {
            push(&mut errors, "E_ERRATA_FIELD", "记录.adjudicator 须为字符串");
            "legacy".to_string()
        }
    };
    let second_read = obj.get("second_read").map(|v| parse_second_read(v, &mut errors));
    let escalation_given = obj.get("escalation").is_some();
    let escalation = match obj.get("escalation") {
        None => "none".to_string(),
        Some(Value::String(s)) if ESCALATIONS.contains(&s.as_str()) => s.clone(),
        Some(Value::String(s)) => {
            push(
                &mut errors,
                "E_ERRATA_FIELD",
                format!("escalation 非法：{s}（允许 none／to_user_pending／to_user_decided）"),
            );
            s.clone()
        }
        Some(_) => {
            push(&mut errors, "E_ERRATA_FIELD", "记录.escalation 须为字符串");
            "none".to_string()
        }
    };
    if adjudicator == "ai_chain" {
        match &second_read {
            None => push(
                &mut errors,
                "E_ERRATA_READ",
                "adjudicator=ai_chain 要求 second_read 记录（ADR-0149 条 3.2）",
            ),
            Some(read) if disposition != "unresolved" && !read.agrees => push(
                &mut errors,
                "E_ERRATA_READ",
                "adjudicator=ai_chain 且 disposition≠unresolved 时 second_read.agrees 须为 true",
            ),
            Some(_) => {}
        }
    }
    match (disposition.as_str(), adjudicator.as_str()) {
        // ADR-0149 条 3.5：三字段仅在新裁定记录上强制；历史/未填记录的
        // disposition=unresolved 不应因缺 escalation 被误判（存量记录先于本 ADR）。
        _ if !escalation_given => {}
        ("unresolved", _) if escalation != "to_user_pending" => push(
            &mut errors,
            "E_ERRATA_READ",
            "disposition=unresolved 要求 escalation=to_user_pending（ADR-0149 条 3.3）",
        ),
        (_, "user") if escalation != "to_user_decided" => push(
            &mut errors,
            "E_ERRATA_READ",
            "adjudicator=user 要求 escalation=to_user_decided",
        ),
        (disposition, "ai_chain") if disposition != "unresolved" && escalation != "none" => push(
            &mut errors,
            "E_ERRATA_READ",
            "adjudicator=ai_chain 且非 unresolved 要求 escalation=none",
        ),
        _ => {}
    }

    if errors.is_empty() {
        Ok(Record {
            id,
            volume,
            chapter,
            printed_page,
            locator,
            first,
            reprint,
            errata_page,
            default_text,
            default_source,
            classification,
            annotation_required,
            disposition,
            status,
            comparison_type,
            evidence,
            recorded_at,
            notes,
            adjudicator,
            second_read,
            escalation,
        })
    } else {
        Err(errors)
    }
}

fn parse_jsonl(text: &str, outcome: &mut Outcome) -> Vec<Record> {
    let mut records = Vec::new();
    let mut ids = BTreeSet::new();
    for (idx, line) in text.lines().enumerate() {
        if line.trim().is_empty() {
            continue;
        }
        let value: Value = match serde_json::from_str(line) {
            Ok(v) => v,
            Err(err) => {
                outcome.err("E_ERRATA_JSON", format!("第 {} 行不是有效 JSON: {err}", idx + 1));
                continue;
            }
        };
        match parse_record(&value) {
            Ok(record) => {
                if !ids.insert(record.id.clone()) {
                    outcome.err("E_ERRATA_ID", format!("第 {} 行 id 重复：{}", idx + 1, record.id));
                } else {
                    records.push(record);
                }
            }
            Err(problems) => {
                for (code, message) in problems {
                    outcome.err(&code, format!("第 {} 行：{message}", idx + 1));
                }
            }
        }
    }
    records
}

fn read_records(path: &Path, root: &Path, outcome: &mut Outcome) -> Result<Vec<Record>, AppError> {
    let text = fs::read_to_string(path).map_err(|e| AppError::Missing(format!("无法读取 {}: {e}", rel(root, path))))?;
    Ok(parse_jsonl(&text, outcome))
}

fn resolve(root: &Path, path: &Path) -> PathBuf {
    if path.is_absolute() {
        path.to_path_buf()
    } else {
        root.join(path)
    }
}

/// 卷 `volume` 的分片文件名（`errata-volNN.jsonl`，ADR-0148 条 1.1）。
fn shard_name(volume: u8) -> String {
    format!("{}{volume:02}{}", SHARD_STEM.0, SHARD_STEM.1)
}

fn shard_path(dir: &Path, volume: u8) -> PathBuf {
    dir.join(shard_name(volume))
}

/// 一条已校验的分片记录及其原始行文本。
///
/// merge 保留原始行而不重新序列化，保证装配产物与登记行逐字节一致。
#[derive(Debug, Clone)]
struct ShardEntry {
    record: Record,
    line: String,
}

/// 编号是否落在卷 `volume` 的合法号段（ADR-0148 条 2）。
///
/// 历史号 `E-0001–E-0999` 保留原号、不绑定卷；卷 N 新号为 `E-N001–E-N999`
/// （即 `1000N+1..=1000N+999`），故首位数字即卷号，`E-9001` 起不分配。
fn id_in_range(id: &str, volume: u8) -> bool {
    let Some(number) = id.strip_prefix("E-").and_then(|rest| rest.parse::<u32>().ok()) else {
        return false;
    };
    if (1..=999).contains(&number) {
        return true;
    }
    let base = 1000 * u32::from(volume);
    (base + 1..=base + 999).contains(&number)
}

/// 分片文件约定（ADR-0148 条 1.3）：UTF-8 无 BOM、LF、NFC、文件尾单换行；空文件零字节合法。
fn check_shard_format(text: &str, label: &str, outcome: &mut Outcome) {
    if text.is_empty() {
        return;
    }
    if text.starts_with('\u{feff}') {
        outcome.err("E_ERRATA_SHARD_FORMAT", format!("{label} 含 UTF-8 BOM；分片须无 BOM"));
    }
    if text.contains('\r') {
        outcome.err("E_ERRATA_SHARD_FORMAT", format!("{label} 含 CR；分片须为 LF 换行"));
    }
    let normalized: String = text.nfc().collect();
    if normalized != text {
        outcome.err("E_ERRATA_SHARD_FORMAT", format!("{label} 非 NFC 归一化形态"));
    }
    if !text.ends_with('\n') {
        outcome.err("E_ERRATA_SHARD_FORMAT", format!("{label} 文件尾缺单个换行"));
    } else if text.ends_with("\n\n") {
        outcome.err(
            "E_ERRATA_SHARD_FORMAT",
            format!("{label} 文件尾有多余空行；须为单个换行"),
        );
    }
}

/// 读取并校验八分片全集；缺失分片按空处理但记 `E_ERRATA_SHARD_MISSING`（ADR-0148 条 1.1 硬拦静默漏条）。
///
/// 返回全部合法记录（含原始行），并把「实际存在分片数」写入 `data.shards`。
fn collect_shards(dir: &Path, root: &Path, outcome: &mut Outcome) -> Result<Vec<ShardEntry>, AppError> {
    if !dir.is_dir() {
        return Err(AppError::Missing(format!("分片目录不存在: {}", rel(root, dir))));
    }
    let mut entries = Vec::new();
    let mut seen: BTreeSet<String> = BTreeSet::new();
    let mut present = 0usize;
    for volume in 1..=SHARD_VOLUMES {
        let path = shard_path(dir, volume);
        let label = rel(root, &path);
        if !path.is_file() {
            outcome.err(
                "E_ERRATA_SHARD_MISSING",
                format!("{label} 缺失；八分片全集须存在（空文件合法，ADR-0148 条 1.1）"),
            );
            continue;
        }
        present += 1;
        let text = fs::read_to_string(&path).map_err(|e| AppError::Data(format!("无法读取 {label}: {e}")))?;
        check_shard_format(&text, &label, outcome);
        for (idx, line) in text.lines().enumerate() {
            if line.trim().is_empty() {
                continue;
            }
            let value: Value = match serde_json::from_str(line) {
                Ok(v) => v,
                Err(err) => {
                    outcome.err(
                        "E_ERRATA_JSON",
                        format!("{label} 第 {} 行不是有效 JSON: {err}", idx + 1),
                    );
                    continue;
                }
            };
            match parse_record(&value) {
                Ok(record) => {
                    let mut keep = true;
                    if record.volume != volume {
                        outcome.err(
                            "E_ERRATA_SHARD_VOLUME",
                            format!(
                                "{label} 第 {} 行 volume={} 与文件名卷号 {volume} 不符（跨卷记录不得入此分片）",
                                idx + 1,
                                record.volume
                            ),
                        );
                        keep = false;
                    }
                    if !id_in_range(&record.id, volume) {
                        outcome.err(
                            "E_ERRATA_ID_RANGE",
                            format!(
                                "{label} 第 {} 行 id {} 不在卷 {volume} 号段（历史号 E-0001–E-0999 或新号 E-{volume}001–E-{volume}999）",
                                idx + 1,
                                record.id
                            ),
                        );
                        keep = false;
                    }
                    if !seen.insert(record.id.clone()) {
                        outcome.err(
                            "E_ERRATA_ID",
                            format!("{label} 第 {} 行 id 跨分片重复：{}", idx + 1, record.id),
                        );
                        keep = false;
                    }
                    if keep {
                        entries.push(ShardEntry {
                            record,
                            line: line.to_string(),
                        });
                    }
                }
                Err(problems) => {
                    for (code, message) in problems {
                        outcome.err(&code, format!("{label} 第 {} 行：{message}", idx + 1));
                    }
                }
            }
        }
    }
    outcome.data["shards"] = json!(present);
    Ok(entries)
}

/// 按契约 §2 的 `(volume, 印刷页规范序, id)` 合并分片，保留原始行字节。
///
/// 同一输入两次运行字节一致（`id` 全局唯一使排序成为全序）。
fn merged_jsonl(entries: &[ShardEntry]) -> String {
    let mut sorted: Vec<&ShardEntry> = entries.iter().collect();
    sorted.sort_by_key(|entry| sort_key(&entry.record));
    let mut out = String::new();
    for entry in sorted {
        out.push_str(&entry.line);
        out.push('\n');
    }
    out
}

/// 按子命令分派。
pub fn run(what: &ErrataWhat, root: &Path) -> Result<Outcome, AppError> {
    match what {
        ErrataWhat::Check { file, shards } => match shards {
            Some(dir) => check_shards(&resolve(root, dir), root),
            None => {
                let path = resolve(root, file.as_deref().unwrap_or_else(|| Path::new(DEFAULT_INPUT)));
                check_file(&path, root)
            }
        },
        ErrataWhat::Render {
            file,
            out,
            check,
            merge,
        } => {
            let output = resolve(root, out.as_deref().unwrap_or_else(|| Path::new(DEFAULT_OUTPUT)));
            match merge {
                Some(dir) => {
                    let merged = resolve(root, file.as_deref().unwrap_or_else(|| Path::new(DEFAULT_INPUT)));
                    render_merge(&resolve(root, dir), &merged, &output, *check, root)
                }
                None => {
                    let input = resolve(root, file.as_deref().unwrap_or_else(|| Path::new(DEFAULT_INPUT)));
                    render_file(&input, &output, *check, root)
                }
            }
        }
    }
}

fn check_file(path: &Path, root: &Path) -> Result<Outcome, AppError> {
    let mut outcome = Outcome::new(json!({
        "file": rel(root, path),
        "records": 0,
        "note_required": 0,
    }));
    let records = read_records(path, root, &mut outcome)?;
    let note_required = records.iter().filter(|r| r.annotation_required).count();
    outcome.data["records"] = json!(records.len());
    outcome.data["note_required"] = json!(note_required);
    Ok(outcome)
}

/// `errata check --shards`：五谓词（存在性、schema、卷号一致、跨分片唯一与号段、凭证与日期）由既有校验路径承担。
fn check_shards(dir: &Path, root: &Path) -> Result<Outcome, AppError> {
    let mut outcome = Outcome::new(json!({
        "dir": rel(root, dir),
        "shards": 0,
        "records": 0,
        "note_required": 0,
    }));
    let entries = collect_shards(dir, root, &mut outcome)?;
    let note_required = entries.iter().filter(|e| e.record.annotation_required).count();
    outcome.data["records"] = json!(entries.len());
    outcome.data["note_required"] = json!(note_required);
    // 机器契约 `errata.schema.json` 与本模块硬编码常量的一致性核对（ADR-0171）：
    // 历史上两者各自演化，导致 schema 允许的 `catalog_error`+`record_only`+`slip_typo`
    // 被 schema 自身另一分支排除（E-1001 长期不合规而工具全绿）。此检查令两侧不再漂移。
    check_schema_consistency(root, &mut outcome)?;
    Ok(outcome)
}

/// `errata.schema.json` 的相对路径。
const SCHEMA_PATH: &str = "baseline/errata/errata.schema.json";

/// 核对 schema 的枚举／必需字段与本模块常量一致；不一致即 `E_ERRATA_SCHEMA_DRIFT`。
///
/// 只读取判定契约的机读部分（`required`、`properties` 的 `enum`），不实现通用 JSON Schema 求值；
/// 通用求值由审计脚本与 CI 另跑（见 `results/`）。缺失 schema 文件本身即错误，避免静默跳过。
fn check_schema_consistency(root: &Path, outcome: &mut Outcome) -> Result<(), AppError> {
    let path = root.join(SCHEMA_PATH);
    if !path.is_file() {
        outcome.err(
            "E_ERRATA_SCHEMA_MISSING",
            format!("{SCHEMA_PATH} 缺失；记录契约须与工具同源（ADR-0171）"),
        );
        return Ok(());
    }
    let text = fs::read_to_string(&path).map_err(|e| AppError::Data(format!("无法读取 {SCHEMA_PATH}: {e}")))?;
    let schema: Value =
        serde_json::from_str(&text).map_err(|e| AppError::Data(format!("{SCHEMA_PATH} 不是有效 JSON: {e}")))?;
    let mut checks = 0usize;
    let mut schema_required: Vec<&str> = Vec::new();
    if let Some(list) = schema.get("required").and_then(Value::as_array) {
        schema_required = list.iter().filter_map(Value::as_str).collect();
    }
    // 记录顶层必需字段：schema 的 `required` 必须全在 `RECORD_KEYS` 内，且两者集合相等
    // （Rust 侧多出的键会导致 `unknown_keys` 误报，少掉的键会导致漏检）。
    let rust_required: BTreeSet<&str> = RECORD_REQUIRED.iter().copied().collect();
    let schema_set: BTreeSet<&str> = schema_required.iter().copied().collect();
    if rust_required != schema_set {
        let only_rust: Vec<&&str> = rust_required.difference(&schema_set).collect();
        let only_schema: Vec<&&str> = schema_set.difference(&rust_required).collect();
        outcome.err(
            "E_ERRATA_SCHEMA_DRIFT",
            format!("必需字段不一致：仅工具 {only_rust:?}，仅 schema {only_schema:?}"),
        );
    }
    checks += 1;
    // 枚举一致性
    for (key, expected) in [
        ("classification", CLASSIFICATIONS),
        ("disposition", DISPOSITIONS),
        ("status", STATUSES),
        ("default_source", DEFAULT_SOURCES),
        ("comparison_type", COMPARISON_TYPES),
    ] {
        let schema_enum: Vec<&str> = schema
            .get("properties")
            .and_then(|p| p.get(key))
            .and_then(|p| p.get("enum"))
            .and_then(Value::as_array)
            .map(|list| list.iter().filter_map(Value::as_str).collect())
            .unwrap_or_default();
        let rust_set: BTreeSet<&str> = expected.iter().copied().collect();
        let schema_enum_set: BTreeSet<&str> = schema_enum.iter().copied().collect();
        checks += 1;
        if rust_set != schema_enum_set {
            outcome.err(
                "E_ERRATA_SCHEMA_DRIFT",
                format!("枚举 {key} 不一致：工具 {expected:?}，schema {schema_enum:?}"),
            );
        }
    }
    // `printed_erratum` 的 `reprint` 豁免必须两侧一致：schema 若要求 reprint 必填，
    // 则 22 条卷四自印勘误全部不合规（ADR-0166 明确可缺省）。
    let printed_exempt = schema
        .get("allOf")
        .and_then(Value::as_array)
        .map(|branches| {
            branches.iter().all(|branch| {
                let require_reprint = branch
                    .get("if")
                    .and_then(|c| c.get("properties"))
                    .and_then(|p| p.get("comparison_type"))
                    .and_then(|c| c.get("not"))
                    .and_then(|c| c.get("const"))
                    .and_then(Value::as_str)
                    == Some("printed_erratum");
                if !require_reprint {
                    return true;
                }
                branch
                    .get("then")
                    .and_then(|t| t.get("required"))
                    .and_then(Value::as_array)
                    .is_some_and(|list| list.iter().any(|v| v.as_str() == Some("reprint")))
            })
        })
        .unwrap_or(false);
    checks += 1;
    if !printed_exempt {
        outcome.err(
            "E_ERRATA_SCHEMA_DRIFT",
            "schema 未按 ADR-0166 让 printed_erratum 免填 reprint（条件分支缺失或语义不符）",
        );
    }
    outcome.data["schema_checks"] = json!(checks);
    Ok(())
}

fn render_file(input: &Path, output: &Path, check: bool, root: &Path) -> Result<Outcome, AppError> {
    let mut outcome = Outcome::new(json!({
        "file": rel(root, input),
        "out": rel(root, output),
        "records": 0,
        "written": false,
    }));
    let records = read_records(input, root, &mut outcome)?;
    outcome.data["records"] = json!(records.len());
    if outcome.is_ok()
        && let Some(bytes) = sync_markdown(&records, output, check, root, &mut outcome)?
    {
        outcome.data["bytes"] = json!(bytes);
    }
    Ok(outcome)
}

/// `errata render --merge`：合并八分片装配 JSONL，并渲染人读表；`--check` 只比对不写盘。
fn render_merge(dir: &Path, merged: &Path, output: &Path, check: bool, root: &Path) -> Result<Outcome, AppError> {
    let mut outcome = Outcome::new(json!({
        "dir": rel(root, dir),
        "file": rel(root, merged),
        "out": rel(root, output),
        "shards": 0,
        "records": 0,
        "merged": 0,
        "written": false,
    }));
    let entries = collect_shards(dir, root, &mut outcome)?;
    let records: Vec<Record> = entries.iter().map(|entry| entry.record.clone()).collect();
    outcome.data["records"] = json!(records.len());
    outcome.data["merged"] = json!(records.len());
    let content = merged_jsonl(&entries);
    if check {
        match fs::read(merged) {
            Ok(existing) if existing == content.as_bytes() => {
                outcome.data["jsonl_matches"] = json!(true);
            }
            Ok(_) => {
                outcome.err(
                    "E_ERRATA_MERGE_DRIFT",
                    format!(
                        "{} 与八分片合并结果不一致；请运行 thorndike errata render --merge（禁手改）",
                        rel(root, merged)
                    ),
                );
                outcome.data["jsonl_matches"] = json!(false);
            }
            Err(_) => {
                outcome.err(
                    "E_ERRATA_MERGE_MISSING",
                    format!("{} 不存在；请运行 thorndike errata render --merge", rel(root, merged)),
                );
                outcome.data["jsonl_matches"] = json!(false);
            }
        }
        sync_markdown(&records, output, true, root, &mut outcome)?;
        return Ok(outcome);
    }
    if !outcome.is_ok() {
        return Ok(outcome);
    }
    ensure_parent(merged, root)?;
    write_atomic(merged, content.as_bytes())
        .map_err(|e| AppError::Data(format!("写 {} 失败: {e}", rel(root, merged))))?;
    outcome.data["jsonl_bytes"] = json!(content.len());
    outcome.data["written"] = json!(true);
    if let Some(bytes) = sync_markdown(&records, output, false, root, &mut outcome)? {
        outcome.data["md_bytes"] = json!(bytes);
    }
    Ok(outcome)
}

fn ensure_parent(path: &Path, root: &Path) -> Result<(), AppError> {
    if let Some(parent) = path.parent()
        && !parent.as_os_str().is_empty()
    {
        fs::create_dir_all(parent)
            .map_err(|e| AppError::Data(format!("创建输出目录失败 {}: {e}", rel(root, parent))))?;
    }
    Ok(())
}

/// 人读表同步：`check` 比对既有产物（`data.matches`），否则原子写出并置 `data.written`。
///
/// 返回写出的字节数（`check` 模式返回 `None`）。
fn sync_markdown(
    records: &[Record],
    output: &Path,
    check: bool,
    root: &Path,
    outcome: &mut Outcome,
) -> Result<Option<usize>, AppError> {
    let content = render_markdown(records);
    if check {
        match fs::read_to_string(output) {
            Ok(existing) if existing == content => {
                outcome.data["matches"] = json!(true);
            }
            Ok(_) => {
                outcome.err(
                    "E_ERRATA_OUT_DRIFT",
                    format!(
                        "{} 与 JSONL 渲染结果不一致；请运行 thorndike errata render（禁手改）",
                        rel(root, output)
                    ),
                );
                outcome.data["matches"] = json!(false);
            }
            Err(_) => {
                outcome.err(
                    "E_ERRATA_OUT_MISSING",
                    format!("{} 不存在；请运行 thorndike errata render", rel(root, output)),
                );
                outcome.data["matches"] = json!(false);
            }
        }
        return Ok(None);
    }
    ensure_parent(output, root)?;
    write_atomic(output, content.as_bytes())
        .map_err(|e| AppError::Data(format!("写 {} 失败: {e}", rel(root, output))))?;
    outcome.data["written"] = json!(true);
    Ok(Some(content.len()))
}

/// 原子写：同目录唯一临时文件 `create_new` → 写入并 fsync → 读回比对 → rename 替换。
fn write_atomic(out: &Path, bytes: &[u8]) -> std::io::Result<()> {
    let file_name = out.file_name().and_then(|n| n.to_str()).unwrap_or("errata-out");
    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_nanos());
    let tmp = out.with_file_name(format!(".{file_name}.tmp-{}-{stamp}", std::process::id()));
    let mut file = fs::OpenOptions::new().write(true).create_new(true).open(&tmp)?;
    let mut fail: Option<std::io::Error> = None;
    if let Err(err) = file.write_all(bytes) {
        fail = Some(err);
    }
    if fail.is_none()
        && let Err(err) = file.sync_all()
    {
        fail = Some(err);
    }
    drop(file);
    if fail.is_none() {
        match fs::read(&tmp) {
            Ok(back) if back == bytes => {}
            Ok(_) => fail = Some(std::io::Error::other("写入自校验失败：临时文件内容不符")),
            Err(err) => fail = Some(err),
        }
    }
    if fail.is_none()
        && let Err(err) = fs::rename(&tmp, out)
    {
        fail = Some(err);
    }
    if let Some(err) = fail {
        let _ = fs::remove_file(&tmp);
        return Err(err);
    }
    Ok(())
}

fn char_width(ch: char) -> usize {
    let u = ch as u32;
    if u == 0 {
        0
    } else if (0x1100..=0x115F).contains(&u)
        || (0x2E80..=0xA4CF).contains(&u)
        || (0xAC00..=0xD7A3).contains(&u)
        || (0xF900..=0xFAFF).contains(&u)
        || (0xFE30..=0xFE4F).contains(&u)
        || (0xFF00..=0xFF60).contains(&u)
        || (0xFFE0..=0xFFE6).contains(&u)
        || (0x20000..=0x3FFFD).contains(&u)
    {
        2
    } else {
        1
    }
}

fn display_width(text: &str) -> usize {
    text.chars().map(char_width).sum()
}

fn md_plain(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for ch in text.chars() {
        match ch {
            '|' => out.push_str("\\|"),
            '\n' | '\r' => out.push(' '),
            _ => out.push(ch),
        }
    }
    out
}

fn md_code(text: &str) -> String {
    if text.is_empty() {
        return "（空）".to_string();
    }
    let sanitized = md_plain(text);
    let mut longest = 0usize;
    let mut run = 0usize;
    for ch in sanitized.chars() {
        if ch == '`' {
            run += 1;
            longest = longest.max(run);
        } else {
            run = 0;
        }
    }
    let fence = "`".repeat(longest + 1);
    if sanitized.starts_with('`') || sanitized.ends_with('`') {
        format!("{fence} {sanitized} {fence}")
    } else {
        format!("{fence}{sanitized}{fence}")
    }
}

/// 生成符合 MD060 对齐规则的 GFM 表（表头空格紧缩，分隔线宽度按显示宽度对齐）。
fn md_table(headers: &[&str], rows: &[Vec<String>]) -> String {
    let mut out = String::new();
    out.push_str("| ");
    out.push_str(&headers.join(" | "));
    out.push_str(" |\n| ");
    let delimiters: Vec<String> = headers.iter().map(|h| "-".repeat(display_width(h).max(2))).collect();
    out.push_str(&delimiters.join(" | "));
    out.push_str(" |\n");
    for row in rows {
        out.push_str("| ");
        out.push_str(&row.join(" | "));
        out.push_str(" |\n");
    }
    out
}

fn classification_label(code: &str) -> &'static str {
    match code {
        "slip_grammar" => "手滑：语法疏忽",
        "slip_duplication" => "手滑：重复",
        "slip_omission" => "手滑：漏字",
        "slip_typo" => "手滑：拼写／排印",
        "substantive" => "实质性差异",
        "residual_error" => "残留错误",
        "typesetting_only" => "纯排版差异",
        "other" => "其他（见备注）",
        _ => "未知",
    }
}

fn disposition_label(code: &str) -> &'static str {
    match code {
        "direct_correct" => "译文直接改正（不出注）",
        "note" => "出注",
        "record_only" => "仅登记（不出注）",
        "unresolved" => "待裁定",
        _ => "未知",
    }
}

/// 裁定主体标签（ADR-0149 条 3.1）。
fn adjudicator_label(code: &str) -> &'static str {
    match code {
        "ai_chain" => "AI 三读链",
        "user" => "用户裁定",
        "legacy" => "历史条目",
        _ => "未知",
    }
}

/// 升级状态标签（ADR-0149 条 3.3）。
fn escalation_label(code: &str) -> &'static str {
    match code {
        "none" => "无",
        "to_user_pending" => "待交用户",
        "to_user_decided" => "用户已裁",
        _ => "未知",
    }
}

fn status_label(code: &str) -> &'static str {
    match code {
        "recorded" => "已登记",
        "verified" => "已核实",
        "unresolved" => "待裁定",
        _ => "未知",
    }
}

fn comparison_label(code: &str) -> &'static str {
    match code {
        "printing_variant" => "两印异文",
        "transcription_error" => "转写偏离",
        "catalog_error" => "目录排印错误",
        "printed_erratum" => "出版方自印勘误",
        "" => "未标",
        _ => "未知",
    }
}

fn roman_volume(volume: u8) -> &'static str {
    match volume {
        1 => "I",
        2 => "II",
        3 => "III",
        4 => "IV",
        5 => "V",
        6 => "VI",
        7 => "VII",
        8 => "VIII",
        _ => "?",
    }
}

fn sort_key(record: &Record) -> (u8, u8, u32, String, String) {
    match page_label_kind(&record.printed_page) {
        (true, Some(n)) => (record.volume, 0, n, String::new(), record.id.clone()),
        (false, Some(n)) => (record.volume, 1, n, String::new(), record.id.clone()),
        _ => (record.volume, 2, 0, record.printed_page.clone(), record.id.clone()),
    }
}

fn reading_cell(reading: &Reading) -> String {
    format!(
        "{}（{}；{}）",
        md_code(&reading.text),
        md_plain(&reading.edition),
        md_code(&reading.witness)
    )
}

fn render_markdown(records: &[Record]) -> String {
    let mut sorted: Vec<Record> = records.to_vec();
    sorted.sort_by_key(sort_key);
    let mut out = String::new();
    out.push_str("# 全局勘误表\n\n");
    out.push_str(
        "> 本文件由 `thorndike errata render` 从 `baseline/errata/errata.jsonl` 生成，禁止手改。\n\
         > 机器事实源与字段契约见 `baseline/errata/errata.schema.json` 与 `specs/001-critical-en-base-text/contracts/errata-jsonl.md`。\n\n",
    );
    out.push_str("## 内部原则\n\n");
    out.push_str("1. 以重印或再版的为默认正确文本，通常不必专门加注。\n");
    out.push_str("2. 明显的语法疏忽、重复、漏字等“手滑”性质的错误，按翻译通行做法在译文中直接改正，通常不出注。\n");
    out.push_str("3. 仅对影响学术理解的实质性差异或残留错误出注。\n");
    out.push_str("4. 所有差异（手滑、实质性差异、残留错误与纯排版差异）均登记于本表。\n");
    out.push_str("5. **差异来源分四类**：`printing_variant` 为两印（初印与重印／再版）真实异文，按 D-16 取重印读法；`transcription_error` 为两印读法一致而 `en/` 转写偏离，属转写缺陷、按两印共同读法改正；`catalog_error` 为原书目录自身排印错误（各印同误，指向 CONTENTS 页）；`printed_erratum` 为出版方自印勘误页（文末 ERRATA AND ADDENDA），以 `errata_page` 承载订正读法，权威性最高。\n\n");
    out.push_str("## 差异性质与处置判定\n\n");
    let legend_rows = vec![
        vec![
            "`slip_grammar`".to_string(),
            "手滑：语法疏忽".to_string(),
            "译文直接改正".to_string(),
            "否".to_string(),
        ],
        vec![
            "`slip_duplication`".to_string(),
            "手滑：重复".to_string(),
            "译文直接改正".to_string(),
            "否".to_string(),
        ],
        vec![
            "`slip_omission`".to_string(),
            "手滑：漏字".to_string(),
            "译文直接改正".to_string(),
            "否".to_string(),
        ],
        vec![
            "`slip_typo`".to_string(),
            "手滑：拼写／排印".to_string(),
            "译文直接改正".to_string(),
            "否".to_string(),
        ],
        vec![
            "`substantive`".to_string(),
            "实质性差异".to_string(),
            "出注".to_string(),
            "是".to_string(),
        ],
        vec![
            "`residual_error`".to_string(),
            "残留错误".to_string(),
            "出注".to_string(),
            "是".to_string(),
        ],
        vec![
            "`typesetting_only`".to_string(),
            "纯排版差异".to_string(),
            "仅登记".to_string(),
            "否".to_string(),
        ],
        vec![
            "`other`".to_string(),
            "其他（备注说明）".to_string(),
            "待裁定".to_string(),
            "否".to_string(),
        ],
    ];
    out.push_str(&md_table(&["差异性质", "中文名称", "处置", "出注"], &legend_rows));
    out.push('\n');

    out.push_str("## 汇总\n\n");
    let mut summary_rows = Vec::new();
    for volume in 1u8..=8 {
        let rows: Vec<&Record> = sorted.iter().filter(|r| r.volume == volume).collect();
        if rows.is_empty() {
            continue;
        }
        let count = rows.len();
        let notes = rows.iter().filter(|r| r.annotation_required).count();
        let direct = rows.iter().filter(|r| r.disposition == "direct_correct").count();
        let record_only = rows.iter().filter(|r| r.disposition == "record_only").count();
        let unresolved = rows.iter().filter(|r| r.disposition == "unresolved").count();
        let variant = rows.iter().filter(|r| r.comparison_type == "printing_variant").count();
        let trans = rows
            .iter()
            .filter(|r| r.comparison_type == "transcription_error")
            .count();
        summary_rows.push(vec![
            roman_volume(volume).to_string(),
            count.to_string(),
            variant.to_string(),
            trans.to_string(),
            notes.to_string(),
            direct.to_string(),
            record_only.to_string(),
            unresolved.to_string(),
        ]);
    }
    if summary_rows.is_empty() {
        out.push_str("（暂无登记）\n\n");
    } else {
        out.push_str(&md_table(
            &[
                "卷",
                "差异条数",
                "两印异文",
                "转写偏离",
                "需出注",
                "直接改正",
                "仅登记",
                "待裁定",
            ],
            &summary_rows,
        ));
        out.push('\n');
    }

    let headers = [
        "编号",
        "印刷页",
        "章",
        "位置",
        "初印读法（版本）",
        "重印／再版读法（版本）",
        "默认正确文本（来源）",
        "差异性质",
        "差异来源",
        "处置",
        "状态",
        "裁定主体",
        "凭证",
        "登记与备注",
    ];
    for volume in 1u8..=8 {
        let rows: Vec<&Record> = sorted.iter().filter(|r| r.volume == volume).collect();
        if rows.is_empty() {
            continue;
        }
        out.push_str(&format!("## 卷 {}（{}）\n\n", roman_volume(volume), volume));
        let mut cells = Vec::new();
        for record in rows {
            let evidence = record.evidence.join("；");
            let default_source = match record.default_source.as_str() {
                "reprint" => "重印／再版",
                "first_printing" => "初印",
                "errata_page" => "勘误页",
                _ => "初印",
            };
            let mut notes = format!("登记 {}", record.recorded_at);
            if let Some(ep) = &record.errata_page {
                notes.push('；');
                notes.push_str(&format!(
                    "勘误页 {}（{}）",
                    md_code(&ep.witness),
                    md_plain(&ep.scan_page)
                ));
            }
            if !record.notes.is_empty() {
                notes.push('；');
                notes.push_str(&record.notes);
            }
            // 三读链（ADR-0149）：裁定主体与二读一致性、升级状态须在人读表可见。
            let mut chain = adjudicator_label(&record.adjudicator).to_string();
            if let Some(read) = &record.second_read {
                chain.push_str(&format!(
                    "（二读 {} {}：{}；读法 {}）",
                    md_plain(&read.agent),
                    md_plain(&read.model),
                    if read.agrees { "一致" } else { "不一致" },
                    md_code(&read.chosen_reading)
                ));
            }
            if record.escalation != "none" {
                chain.push_str(&format!("〔{}〕", escalation_label(&record.escalation)));
            }
            let reprint_cell = match &record.reprint {
                Some(r) => reading_cell(r),
                None => "（未设重印本；见勘误页）".to_string(),
            };
            cells.push(vec![
                md_code(&record.id),
                md_code(&record.printed_page),
                md_plain(&record.chapter),
                md_plain(&record.locator),
                reading_cell(&record.first),
                reprint_cell,
                format!("{}（{default_source}）", md_code(&record.default_text)),
                classification_label(&record.classification).to_string(),
                comparison_label(&record.comparison_type).to_string(),
                disposition_label(&record.disposition).to_string(),
                status_label(&record.status).to_string(),
                chain,
                md_plain(&evidence),
                md_plain(&notes),
            ]);
        }
        out.push_str(&md_table(&headers, &cells));
        out.push('\n');
    }
    format!("{}\n", out.trim_end_matches('\n'))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn valid_value() -> Value {
        json!({
            "id": "E-0001",
            "volume": 4,
            "chapter": "Chapter",
            "printed_page": "395",
            "locator": "正文",
            "first_printing": {
                "edition": "1934 first printing",
                "witness": "vol4_1934_spread",
                "text": "Paris, 1547"
            },
            "reprint": {
                "edition": "1960 third printing",
                "witness": "vol4_1960_dli",
                "text": "Paris, 1549"
            },
            "default_text": "Paris, 1549",
            "default_source": "reprint",
            "classification": "slip_typo",
            "annotation_required": false,
            "disposition": "direct_correct",
            "status": "recorded",
            "comparison_type": "printing_variant",
            "evidence": ["页图核验"],
            "recorded_at": "2026-12-22",
            "notes": ""
        })
    }

    fn with(mut value: Value, key: &str, new: Value) -> Value {
        value[key] = new;
        value
    }

    fn codes(value: &Value) -> Vec<String> {
        match parse_record(value) {
            Ok(_) => Vec::new(),
            Err(problems) => problems.into_iter().map(|(code, _)| code).collect(),
        }
    }

    #[test]
    fn accepts_valid_record() {
        let record = parse_record(&valid_value()).unwrap();
        assert_eq!(record.id, "E-0001");
        assert_eq!(record.volume, 4);
        assert_eq!(record.default_text, "Paris, 1549");
    }

    #[test]
    fn rejects_bad_id_and_unknown_field() {
        assert!(codes(&with(valid_value(), "id", json!("X-1"))).contains(&"E_ERRATA_ID".to_string()));
        assert!(codes(&with(valid_value(), "oops", json!(1))).contains(&"E_ERRATA_FIELD".to_string()));
    }

    #[test]
    fn enforces_principle_mapping() {
        let slip_note = with(valid_value(), "disposition", json!("note"));
        assert!(codes(&slip_note).contains(&"E_ERRATA_CLASS".to_string()));
        let mut substantive = valid_value();
        substantive["classification"] = json!("substantive");
        assert!(codes(&substantive).contains(&"E_ERRATA_CLASS".to_string()));
    }

    #[test]
    fn rejects_note_for_non_substantive() {
        let mut value = valid_value();
        value["disposition"] = json!("note");
        value["annotation_required"] = json!(true);
        assert!(codes(&value).contains(&"E_ERRATA_CLASS".to_string()));
    }

    #[test]
    fn accepts_substantive_note() {
        let mut value = valid_value();
        value["classification"] = json!("substantive");
        value["disposition"] = json!("note");
        value["annotation_required"] = json!(true);
        assert!(parse_record(&value).is_ok());
    }

    #[test]
    fn rejects_default_text_mismatch() {
        let value = with(valid_value(), "default_text", json!("Paris, 1548"));
        assert!(codes(&value).contains(&"E_ERRATA_DEFAULT".to_string()));
    }

    #[test]
    fn rejects_same_readings_and_bad_date() {
        let mut value = valid_value();
        value["reprint"]["text"] = json!("Paris, 1547");
        assert!(codes(&value).contains(&"E_ERRATA_FIELD".to_string()));
        let dated = with(valid_value(), "recorded_at", json!("2026-13-40"));
        assert!(codes(&dated).contains(&"E_ERRATA_DATE".to_string()));
    }

    #[test]
    fn unresolved_must_match_between_status_and_disposition() {
        let value = with(valid_value(), "status", json!("unresolved"));
        assert!(codes(&value).contains(&"E_ERRATA_CLASS".to_string()));
    }

    #[test]
    fn renders_sorted_deterministic_markdown() {
        let mut a = parse_record(&valid_value()).unwrap();
        let mut b = a.clone();
        a.id = "E-0002".to_string();
        a.printed_page = "10".to_string();
        a.first.text = "a".to_string();
        a.reprint.as_mut().unwrap().text = "b".to_string();
        b.id = "E-0003".to_string();
        b.printed_page = "xii".to_string();
        b.first.text = "c".to_string();
        b.reprint.as_mut().unwrap().text = "d".to_string();
        let first = render_markdown(&[b.clone(), a.clone()]);
        let second = render_markdown(&[a, b]);
        assert_eq!(first, second);
        assert!(first.contains("## 卷 IV（4）"));
        let pos_10 = first.find("E-0002").unwrap();
        let pos_xii = first.find("E-0003").unwrap();
        assert!(pos_10 < pos_xii);
    }

    #[test]
    fn md_code_handles_backticks_and_pipes() {
        assert_eq!(md_code(""), "（空）");
        assert_eq!(md_code("a|b"), "`a\\|b`");
        assert_eq!(md_code("`x`"), "`` `x` ``");
    }

    #[test]
    fn jsonl_parsing_reports_bad_lines_and_duplicates() {
        let mut outcome = Outcome::new(json!({}));
        let text = concat!(
            "{\"id\":\"E-0001\",\"volume\":1,\"chapter\":\"c\",\"printed_page\":\"1\",",
            "\"locator\":\"正文\",\"first_printing\":{\"edition\":\"e\",\"witness\":\"w\",\"text\":\"a\"},",
            "\"reprint\":{\"edition\":\"e\",\"witness\":\"w\",\"text\":\"b\"},\"default_text\":\"b\",",
            "\"default_source\":\"reprint\",\"classification\":\"slip_typo\",\"annotation_required\":false,",
            "\"disposition\":\"direct_correct\",\"status\":\"recorded\",\"comparison_type\":\"printing_variant\",\"evidence\":[\"e\"],",
            "\"recorded_at\":\"2026-12-22\",\"notes\":\"\"}\n",
            "not json\n",
            "{\"id\":\"E-0001\",\"volume\":1,\"chapter\":\"c\",\"printed_page\":\"1\",",
            "\"locator\":\"正文\",\"first_printing\":{\"edition\":\"e\",\"witness\":\"w\",\"text\":\"a\"},",
            "\"reprint\":{\"edition\":\"e\",\"witness\":\"w\",\"text\":\"b\"},\"default_text\":\"b\",",
            "\"default_source\":\"reprint\",\"classification\":\"slip_typo\",\"annotation_required\":false,",
            "\"disposition\":\"direct_correct\",\"status\":\"recorded\",\"comparison_type\":\"printing_variant\",\"evidence\":[\"e\"],",
            "\"recorded_at\":\"2026-12-22\",\"notes\":\"\"}\n",
        );
        let records = parse_jsonl(text, &mut outcome);
        assert_eq!(records.len(), 1, "重复 id 只保留首条");
        assert!(outcome.errors.iter().any(|e| e.code == "E_ERRATA_JSON"));
        assert!(outcome.errors.iter().any(|e| e.code == "E_ERRATA_ID"));
    }

    #[test]
    fn check_and_render_on_temp_files() {
        let root = std::env::temp_dir().join(format!("thorndike-errata-io-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(root.join("baseline/errata")).unwrap();
        let record = valid_value();
        fs::write(
            root.join("baseline/errata/errata.jsonl"),
            format!("{}\n", record).replace('\n', "\n"),
        )
        .unwrap();
        let ok = run(
            &ErrataWhat::Check {
                file: Some(PathBuf::from("baseline/errata/errata.jsonl")),
                shards: None,
            },
            &root,
        )
        .unwrap();
        assert!(ok.is_ok(), "{:?}", ok.errors);
        assert_eq!(ok.data["records"], 1);

        let rendered = run(
            &ErrataWhat::Render {
                file: Some(PathBuf::from("baseline/errata/errata.jsonl")),
                out: Some(PathBuf::from("baseline/errata/errata.md")),
                check: false,
                merge: None,
            },
            &root,
        )
        .unwrap();
        assert!(rendered.is_ok(), "{:?}", rendered.errors);
        assert_eq!(rendered.data["written"], true);
        assert!(root.join("baseline/errata/errata.md").is_file());

        let matches = run(
            &ErrataWhat::Render {
                file: Some(PathBuf::from("baseline/errata/errata.jsonl")),
                out: Some(PathBuf::from("baseline/errata/errata.md")),
                check: true,
                merge: None,
            },
            &root,
        )
        .unwrap();
        assert!(matches.is_ok());
        assert_eq!(matches.data["matches"], true);

        let missing = run(
            &ErrataWhat::Render {
                file: Some(PathBuf::from("baseline/errata/errata.jsonl")),
                out: Some(PathBuf::from("baseline/errata/none.md")),
                check: true,
                merge: None,
            },
            &root,
        )
        .unwrap();
        assert!(missing.errors.iter().any(|e| e.code == "E_ERRATA_OUT_MISSING"));

        fs::write(root.join("baseline/errata/errata.md"), "手改内容").unwrap();
        let drift = run(
            &ErrataWhat::Render {
                file: Some(PathBuf::from("baseline/errata/errata.jsonl")),
                out: Some(PathBuf::from("baseline/errata/errata.md")),
                check: true,
                merge: None,
            },
            &root,
        )
        .unwrap();
        assert!(drift.errors.iter().any(|e| e.code == "E_ERRATA_OUT_DRIFT"));
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn missing_input_file_is_missing_error() {
        let root = std::env::temp_dir().join(format!("thorndike-errata-missing-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(&root).unwrap();
        let err = run(
            &ErrataWhat::Check {
                file: None,
                shards: None,
            },
            &root,
        )
        .unwrap_err();
        assert_eq!(err.exit_code(), 2, "缺输入须 EXIT_INPUT_MISSING");
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn labels_and_roman_volumes_cover_all_variants() {
        for code in [
            "slip_grammar",
            "slip_duplication",
            "slip_omission",
            "slip_typo",
            "substantive",
            "residual_error",
            "typesetting_only",
            "other",
            "bogus",
        ] {
            assert!(!classification_label(code).is_empty());
        }
        for code in ["direct_correct", "note", "record_only", "unresolved", "bogus"] {
            assert!(!disposition_label(code).is_empty());
        }
        for code in ["recorded", "verified", "unresolved", "bogus"] {
            assert!(!status_label(code).is_empty());
        }
        assert_eq!(roman_volume(9), "?");
        assert_eq!(roman_volume(8), "VIII");
        assert_eq!(md_plain("**a** | b"), "**a** \\| b");
    }

    #[test]
    fn validates_more_field_branches() {
        let base = valid_value();
        let mut bad = base.clone();
        bad["volume"] = json!(9);
        assert!(codes(&bad).iter().any(|c| c == "E_ERRATA_FIELD"));
        let mut bad2 = base.clone();
        bad2["first_printing"] = json!("not-object");
        assert!(codes(&bad2).iter().any(|c| c == "E_ERRATA_FIELD"));
        let mut bad3 = base.clone();
        bad3["default_source"] = json!("manuscript");
        assert!(codes(&bad3).iter().any(|c| c == "E_ERRATA_FIELD"));
        let mut bad4 = base.clone();
        bad4["evidence"] = json!([]);
        assert!(codes(&bad4).iter().any(|c| c == "E_ERRATA_FIELD"));
        let mut bad5 = base.clone();
        bad5["classification"] = json!("other");
        bad5["notes"] = json!("");
        assert!(codes(&bad5).iter().any(|c| c == "E_ERRATA_CLASS"));
        let mut bad6 = base.clone();
        bad6["classification"] = json!("typesetting_only");
        bad6["disposition"] = json!("record_only");
        bad6["reprint"]["text"] = json!("same");
        bad6["first_printing"]["text"] = json!("same");
        bad6["default_text"] = json!("same");
        assert!(codes(&bad6).is_empty(), "{:?}", codes(&bad6));
        let mut bad7 = base.clone();
        bad7["status"] = json!("unresolved");
        bad7["disposition"] = json!("note");
        bad7["classification"] = json!("substantive");
        bad7["annotation_required"] = json!(true);
        assert!(codes(&bad7).iter().any(|c| c == "E_ERRATA_CLASS"));
        let mut bad8 = base.clone();
        bad8["recorded_at"] = json!("2026-13-40");
        assert!(codes(&bad8).iter().any(|c| c == "E_ERRATA_DATE"));
    }

    #[test]
    fn comparison_type_rules() {
        // transcription_error：两印同读、仅手滑类；printing_variant：两印须不同。
        let mut same = valid_value();
        same["reprint"]["text"] = json!(same["first_printing"]["text"].as_str().unwrap());
        same["default_text"] = same["first_printing"]["text"].clone();
        same["comparison_type"] = json!("printing_variant");
        assert!(codes(&same).iter().any(|c| c == "E_ERRATA_FIELD"), "{:?}", codes(&same));

        let mut trans = valid_value();
        trans["reprint"]["text"] = trans["first_printing"]["text"].clone();
        trans["default_text"] = trans["first_printing"]["text"].clone();
        trans["comparison_type"] = json!("transcription_error");
        assert!(codes(&trans).is_empty(), "{:?}", codes(&trans));

        let mut bad = valid_value();
        bad["comparison_type"] = json!("substantive_shift");
        assert!(codes(&bad).iter().any(|c| c == "E_ERRATA_FIELD"));

        let mut non_slip = trans.clone();
        non_slip["comparison_type"] = json!("transcription_error");
        non_slip["classification"] = json!("substantive");
        non_slip["disposition"] = json!("note");
        non_slip["annotation_required"] = json!(true);
        assert!(
            codes(&non_slip).iter().any(|c| c == "E_ERRATA_CLASS"),
            "{:?}",
            codes(&non_slip)
        );
    }

    /// ADR-0162：目录排印错误（`catalog_error`）——各印同误、不作译注、仅登记。
    #[test]
    fn catalog_error_accepts_only_typographic_classes() {
        let mut ok = valid_value();
        ok["reprint"]["text"] = ok["first_printing"]["text"].clone();
        ok["default_text"] = json!("11. Neo-Platonism and Its Relations to Astrology and Theurgy");
        ok["comparison_type"] = json!("catalog_error");
        ok["classification"] = json!("slip_typo");
        ok["disposition"] = json!("record_only");
        ok["annotation_required"] = json!(false);
        ok["locator"] = json!("目录页（CONTENTS）");
        ok["notes"] = json!("原印章号 II.，实为第 11 章；各印同误");
        assert!(codes(&ok).is_empty(), "{:?}", codes(&ok));

        // 实质性差异不得标 catalog_error
        let mut substantive = ok.clone();
        substantive["classification"] = json!("substantive");
        assert!(
            codes(&substantive).iter().any(|c| c == "E_ERRATA_CLASS"),
            "{:?}",
            codes(&substantive)
        );

        // 两印读法不同（真异文）不得标 catalog_error
        let mut variant = ok.clone();
        variant["reprint"]["text"] = json!("XI.");
        assert!(
            codes(&variant).iter().any(|c| c == "E_ERRATA_FIELD"),
            "{:?}",
            codes(&variant)
        );

        // 目录误印不向读者出注
        let mut annotated = ok.clone();
        annotated["annotation_required"] = json!(true);
        annotated["disposition"] = json!("note");
        assert!(
            codes(&annotated).iter().any(|c| c == "E_ERRATA_FIELD"),
            "{:?}",
            codes(&annotated)
        );

        assert_eq!(comparison_label("catalog_error"), "目录排印错误");
    }

    /// ADR-0166：出版方自印勘误页（`printed_erratum`）——以 `errata_page` 为第三来源，
    /// `reprint` 可缺省；`default_source=errata_page` 时 `default_text` 须等于勘误页读法。
    #[test]
    fn printed_erratum_uses_errata_page_source() {
        let mut ok = valid_value();
        ok.as_object_mut().unwrap().remove("reprint");
        ok["comparison_type"] = json!("printed_erratum");
        ok["default_source"] = json!("errata_page");
        ok["classification"] = json!("slip_typo");
        ok["disposition"] = json!("direct_correct");
        ok["annotation_required"] = json!(false);
        ok["default_text"] = json!("1549");
        ok["errata_page"] = json!({
            "witness": "vol4_1934_spread",
            "scan_page": "393R",
            "text": "1549"
        });
        ok["notes"] = json!("p. 395, n. 20 For 1547 read 1549");
        assert!(codes(&ok).is_empty(), "{:?}", codes(&ok));

        // 缺 errata_page 即非法
        let mut missing = ok.clone();
        missing.as_object_mut().unwrap().remove("errata_page");
        assert!(
            codes(&missing).iter().any(|c| c == "E_ERRATA_FIELD"),
            "{:?}",
            codes(&missing)
        );

        // default_source=errata_page 但 default_text 不等于勘误页读法
        let mut drift = ok.clone();
        drift["default_text"] = json!("1547");
        assert!(
            codes(&drift).iter().any(|c| c == "E_ERRATA_DEFAULT"),
            "{:?}",
            codes(&drift)
        );

        // default_source=reprint 但无 reprint 对象
        let mut no_reprint = ok.clone();
        no_reprint["default_source"] = json!("reprint");
        assert!(
            codes(&no_reprint).iter().any(|c| c == "E_ERRATA_DEFAULT"),
            "{:?}",
            codes(&no_reprint)
        );

        assert_eq!(comparison_label("printed_erratum"), "出版方自印勘误");
    }

    #[test]
    fn comparison_label_and_summary() {
        for code in ["printing_variant", "transcription_error", "", "x"] {
            assert!(!comparison_label(code).is_empty());
        }
        let mut a = valid_value();
        let r: Record = parse_record(&a).unwrap();
        a["comparison_type"] = json!("transcription_error");
        a["reprint"]["text"] = a["first_printing"]["text"].clone();
        a["default_text"] = a["first_printing"]["text"].clone();
        let b: Record = parse_record(&a).unwrap();
        let md = render_markdown(&[r, b]);
        assert!(md.contains("两印异文"));
        assert!(md.contains("转写偏离"));
        assert!(md.contains("差异来源"));
    }

    // ---- ADR-0148：按卷分片与合并装配 ----

    fn temp_root(tag: &str) -> PathBuf {
        let root = std::env::temp_dir().join(format!("thorndike-errata-{}-{}", tag, std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(root.join(DEFAULT_SHARDS)).unwrap();
        // ADR-0171：`check --shards` 会核对真实 schema 与本模块常量是否同源。
        // 测试根也须带同一份 schema，否则恒报 `E_ERRATA_SCHEMA_MISSING`，测出的是噪声而非被测语义。
        seed_schema(&root);
        root
    }

    /// 把仓库内真实 `errata.schema.json` 复制进测试根。
    fn seed_schema(root: &Path) {
        let src = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../baseline/errata/errata.schema.json");
        let dst_dir = root.join("baseline/errata");
        fs::create_dir_all(&dst_dir).unwrap();
        if src.is_file() {
            fs::copy(&src, dst_dir.join("errata.schema.json")).unwrap();
        }
    }

    fn shards_of(root: &Path) -> PathBuf {
        root.join(DEFAULT_SHARDS)
    }

    /// 一条卷 `volume` 的合法分片记录行（其余字段取 `valid_value`）。
    fn shard_line(id: &str, volume: u8) -> String {
        let mut value = valid_value();
        value["id"] = json!(id);
        value["volume"] = json!(volume);
        format!("{value}\n")
    }

    /// 写入八分片全集：仅卷 1／卷 4 供内容，其余为空文件（零字节，ADR-0148 条 1.1）。
    fn seed_shards(root: &Path, vol1: &[String], vol4: &[String]) {
        let dir = shards_of(root);
        for volume in 1..=SHARD_VOLUMES {
            let body = match volume {
                1 => vol1.concat(),
                4 => vol4.concat(),
                _ => String::new(),
            };
            fs::write(shard_path(&dir, volume), body).unwrap();
        }
    }

    fn check_shards_args() -> ErrataWhat {
        ErrataWhat::Check {
            file: None,
            shards: Some(PathBuf::from(DEFAULT_SHARDS)),
        }
    }

    fn merge_args(check: bool) -> ErrataWhat {
        ErrataWhat::Render {
            file: None,
            out: None,
            check,
            merge: Some(PathBuf::from(DEFAULT_SHARDS)),
        }
    }

    #[test]
    fn shard_naming_and_defaults_match_adr() {
        assert_eq!(DEFAULT_SHARDS, "baseline/errata/shards");
        assert_eq!(SHARD_VOLUMES, 8);
        assert_eq!(shard_name(1), "errata-vol01.jsonl");
        assert_eq!(shard_name(8), "errata-vol08.jsonl");
    }

    #[test]
    fn id_range_covers_legacy_and_own_volume_segment() {
        assert!(id_in_range("E-0001", 4), "历史号不绑定卷");
        assert!(id_in_range("E-0999", 8));
        assert!(id_in_range("E-1001", 1));
        assert!(id_in_range("E-8001", 8));
        assert!(!id_in_range("E-1001", 4), "卷 4 不得用卷 1 号段");
        assert!(!id_in_range("E-9001", 8), "E-9001 起不分配");
        assert!(!id_in_range("E-0000", 1));
        assert!(!id_in_range("X-1", 1));
    }

    #[test]
    /// ADR-0171：schema 与工具常量同源；清空枚举即须报漂移（E-1001 冲突的根因防线）。
    fn schema_drift_in_enum_is_reported() {
        let root = temp_root("schema-drift");
        seed_shards(&root, &[], &[]);
        let schema_path = root.join("baseline/errata/errata.schema.json");
        let mut schema: Value = serde_json::from_str(&fs::read_to_string(&schema_path).unwrap()).unwrap();
        schema["properties"]["disposition"]["enum"] = json!(["direct_correct", "note", "record_only"]);
        fs::write(&schema_path, schema.to_string()).unwrap();
        let outcome = run(&check_shards_args(), &root).unwrap();
        assert!(
            outcome.errors.iter().any(|e| e.code == "E_ERRATA_SCHEMA_DRIFT"),
            "{:?}",
            outcome.errors
        );
        let _ = fs::remove_dir_all(&root);
    }

    /// 缺 schema 文件本身即错误（同源契约不可静默缺失）。
    #[test]
    fn missing_schema_file_is_error() {
        let root = temp_root("schema-missing");
        seed_shards(&root, &[], &[]);
        fs::remove_file(root.join("baseline/errata/errata.schema.json")).unwrap();
        let outcome = run(&check_shards_args(), &root).unwrap();
        assert!(
            outcome.errors.iter().any(|e| e.code == "E_ERRATA_SCHEMA_MISSING"),
            "{:?}",
            outcome.errors
        );
        let _ = fs::remove_dir_all(&root);
    }

    /// ADR-0149 条 3.1／3.5：三字段缺失等同 `legacy`，历史记录不得因此被判非法。
    #[test]
    fn legacy_record_without_chain_fields_is_ok() {
        let value = valid_value();
        let record = parse_record(&value).unwrap();
        assert_eq!(record.adjudicator, "legacy");
        assert_eq!(record.escalation, "none");
        assert!(record.second_read.is_none());
    }

    /// ADR-0149 条 3.2：`ai_chain` 必须带 `second_read`，且非 unresolved 须 `agrees=true`。
    #[test]
    fn ai_chain_requires_second_read_and_agreement() {
        let mut value = valid_value();
        value["adjudicator"] = json!("ai_chain");
        value["escalation"] = json!("none");
        let err = parse_record(&value).unwrap_err();
        assert!(
            err.iter().any(|(code, _)| code == "E_ERRATA_READ"),
            "缺 second_read 须报 E_ERRATA_READ：{err:?}"
        );
        value["second_read"] = json!({
            "agent": "OCR2", "model": "m", "chosen_reading": "Paris, 1547", "agrees": false
        });
        let err = parse_record(&value).unwrap_err();
        assert!(
            err.iter()
                .any(|(code, msg)| code == "E_ERRATA_READ" && msg.contains("agrees")),
            "agrees=false 须被拒：{err:?}"
        );
        value["second_read"]["agrees"] = json!(true);
        let record = parse_record(&value).unwrap();
        assert_eq!(record.adjudicator, "ai_chain");
        assert!(record.second_read.as_ref().is_some_and(|r| r.agrees));
    }

    /// ADR-0149 条 3.3：`disposition=unresolved` 须 `escalation=to_user_pending`。
    #[test]
    fn unresolved_requires_pending_escalation() {
        let mut value = valid_value();
        value["disposition"] = json!("unresolved");
        value["status"] = json!("unresolved");
        value["escalation"] = json!("none");
        let err = parse_record(&value).unwrap_err();
        assert!(
            err.iter()
                .any(|(code, msg)| code == "E_ERRATA_READ" && msg.contains("to_user_pending")),
            "{err:?}"
        );
        value["escalation"] = json!("to_user_pending");
        assert!(parse_record(&value).is_ok());
    }

    /// ADR-0149 条 3.3：`adjudicator=user` 须 `to_user_decided`。
    #[test]
    fn user_adjudication_requires_decided_escalation() {
        let mut value = valid_value();
        value["adjudicator"] = json!("user");
        value["escalation"] = json!("to_user_pending");
        let err = parse_record(&value).unwrap_err();
        assert!(
            err.iter()
                .any(|(code, msg)| code == "E_ERRATA_READ" && msg.contains("to_user_decided")),
            "{err:?}"
        );
        value["escalation"] = json!("to_user_decided");
        assert!(parse_record(&value).is_ok());
    }

    /// 人读表须体现裁定主体与二读一致性（否则三字段只是存量数据，无人可见）。
    #[test]
    fn markdown_shows_adjudicator_and_second_read() {
        let mut value = valid_value();
        value["adjudicator"] = json!("ai_chain");
        value["second_read"] = json!({
            "agent": "OCR3", "model": "m2", "chosen_reading": "Paris, 1547", "agrees": true
        });
        let record = parse_record(&value).unwrap();
        let md = render_markdown(&[record]);
        assert!(md.contains("裁定主体"), "表头须含裁定主体：{md}");
        assert!(md.contains("AI 三读链"), "{md}");
        assert!(md.contains("OCR3"), "二读代理须可见：{md}");
        assert!(md.contains("一致"), "{md}");
    }

    #[test]
    fn shard_volume_mismatch_is_error() {
        let root = temp_root("vol-mismatch");
        seed_shards(&root, &[shard_line("E-4001", 4)], &[]);
        let outcome = run(&check_shards_args(), &root).unwrap();
        assert_eq!(outcome.data["shards"], 8);
        assert_eq!(outcome.data["records"], 0);
        assert_eq!(outcome.exit_code(), 1);
        assert!(
            outcome.errors.iter().any(|e| e.code == "E_ERRATA_SHARD_VOLUME"),
            "{:?}",
            outcome.errors
        );
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn shard_id_out_of_range_is_error() {
        let root = temp_root("id-range");
        seed_shards(&root, &[shard_line("E-2001", 1)], &[]);
        let outcome = run(&check_shards_args(), &root).unwrap();
        assert_eq!(outcome.data["records"], 0);
        assert!(
            outcome.errors.iter().any(|e| e.code == "E_ERRATA_ID_RANGE"),
            "{:?}",
            outcome.errors
        );
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn shard_id_duplicate_across_shards_is_error() {
        let root = temp_root("id-dup");
        seed_shards(&root, &[shard_line("E-0009", 1)], &[shard_line("E-0009", 4)]);
        let outcome = run(&check_shards_args(), &root).unwrap();
        assert_eq!(outcome.data["records"], 1, "跨分片重复只保留首见条");
        assert!(
            outcome.errors.iter().any(|e| e.code == "E_ERRATA_ID"),
            "{:?}",
            outcome.errors
        );
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn shard_format_and_schema_violations_are_errors() {
        let root = temp_root("shard-fmt");
        seed_shards(&root, &[], &[]);
        let dir = shards_of(&root);
        let crlf = shard_line("E-1001", 1).replace('\n', "\r\n");
        fs::write(shard_path(&dir, 1), crlf).unwrap();
        let format = run(&check_shards_args(), &root).unwrap();
        assert!(
            format.errors.iter().any(|e| e.code == "E_ERRATA_SHARD_FORMAT"),
            "{:?}",
            format.errors
        );
        let mut value = valid_value();
        value["id"] = json!("E-1002");
        value["volume"] = json!(1);
        value["evidence"] = json!([]);
        fs::write(shard_path(&dir, 1), format!("{value}\n")).unwrap();
        let schema = run(&check_shards_args(), &root).unwrap();
        assert!(
            schema.errors.iter().any(|e| e.code == "E_ERRATA_FIELD"),
            "{:?}",
            schema.errors
        );
        assert!(schema.errors.iter().any(|e| e.message.contains("errata-vol01.jsonl")));
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn shards_check_requires_all_eight_files() {
        let root = temp_root("shards-present");
        let dir = shards_of(&root);
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        fs::write(shard_path(&dir, 1), shard_line("E-1001", 1)).unwrap();
        fs::write(shard_path(&dir, 4), shard_line("E-0001", 4)).unwrap();
        let outcome = run(&check_shards_args(), &root).unwrap();
        assert_eq!(outcome.data["shards"], 2);
        assert_eq!(outcome.data["records"], 2);
        assert_eq!(
            outcome
                .errors
                .iter()
                .filter(|e| e.code == "E_ERRATA_SHARD_MISSING")
                .count(),
            6,
            "六个缺失分片各记一条"
        );
        assert_eq!(outcome.exit_code(), 1);
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn missing_shards_dir_is_input_missing() {
        let root = temp_root("no-dir");
        let _ = fs::remove_dir_all(shards_of(&root));
        let err = run(&check_shards_args(), &root).unwrap_err();
        assert_eq!(err.exit_code(), 2);
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn merge_is_deterministic_and_check_matches() {
        let root = temp_root("merge-det");
        let vol1 = [shard_line("E-1001", 1), shard_line("E-1002", 1)];
        seed_shards(&root, &vol1, &[shard_line("E-0001", 4)]);

        let first = run(&merge_args(false), &root).unwrap();
        assert!(first.is_ok(), "{:?}", first.errors);
        assert_eq!(first.data["merged"], 3);
        assert_eq!(first.data["shards"], 8);
        assert_eq!(first.data["written"], true);
        let bytes_one = fs::read(root.join(DEFAULT_INPUT)).unwrap();

        let second = run(&merge_args(false), &root).unwrap();
        assert!(second.is_ok(), "{:?}", second.errors);
        let bytes_two = fs::read(root.join(DEFAULT_INPUT)).unwrap();
        assert_eq!(bytes_one, bytes_two, "同一输入两次 merge 须字节一致");

        let text = String::from_utf8(bytes_one.clone()).unwrap();
        assert!(text.ends_with('\n'), "文件尾单个换行");
        let expected = format!("{}{}", vol1.concat(), shard_line("E-0001", 4));
        assert_eq!(text, expected, "按卷序合并、保留分片行原字节");
        assert!(
            text.find("E-1001").unwrap() < text.find("E-0001").unwrap(),
            "卷 I 先于卷 IV"
        );

        let checked = run(&merge_args(true), &root).unwrap();
        assert!(checked.is_ok(), "{:?}", checked.errors);
        assert_eq!(checked.data["jsonl_matches"], true);
        assert_eq!(checked.data["matches"], true, "人读表亦一致");

        fs::write(root.join(DEFAULT_INPUT), "{\"id\":\"E-9999\"}\n").unwrap();
        let drift = run(&merge_args(true), &root).unwrap();
        assert!(
            drift.errors.iter().any(|e| e.code == "E_ERRATA_MERGE_DRIFT"),
            "{:?}",
            drift.errors
        );
        assert_eq!(drift.data["jsonl_matches"], false);
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn merge_missing_shard_is_empty_but_reported() {
        let root = temp_root("merge-missing");
        seed_shards(&root, &[shard_line("E-1001", 1)], &[shard_line("E-0001", 4)]);
        assert!(run(&merge_args(false), &root).unwrap().is_ok());
        fs::remove_file(shard_path(&shards_of(&root), 3)).unwrap();

        let outcome = run(&merge_args(true), &root).unwrap();
        assert_eq!(outcome.data["merged"], 2, "缺分片按空处理，记录集不变");
        assert_eq!(outcome.data["shards"], 7);
        assert_eq!(outcome.exit_code(), 1);
        assert!(
            outcome.errors.iter().any(|e| e.code == "E_ERRATA_SHARD_MISSING"),
            "{:?}",
            outcome.errors
        );
        assert_eq!(outcome.data["jsonl_matches"], true, "记录集不变时装配产物仍一致");
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn cli_accepts_bare_shards_and_merge_flags() {
        use crate::cli::{Cli, Command};
        use clap::Parser;

        let cli = Cli::try_parse_from(["thorndike", "errata", "check", "--shards"]).unwrap();
        match cli.command {
            Command::Errata {
                what:
                    ErrataWhat::Check {
                        file,
                        shards: Some(dir),
                    },
            } => {
                assert_eq!(dir, PathBuf::from(DEFAULT_SHARDS), "裸 --shards 取默认分片目录");
                assert!(file.is_none());
            }
            other => panic!("unexpected: {other:?}"),
        }

        let cli = Cli::try_parse_from(["thorndike", "errata", "render", "--merge", "--check"]).unwrap();
        match cli.command {
            Command::Errata {
                what:
                    ErrataWhat::Render {
                        merge: Some(dir),
                        check: true,
                        ..
                    },
            } => assert_eq!(dir, PathBuf::from(DEFAULT_SHARDS), "裸 --merge 取默认分片目录"),
            other => panic!("unexpected: {other:?}"),
        }
    }

    #[test]
    fn calendar_dates_reject_impossible_days_and_respect_leaps() {
        assert!(valid_date("2026-02-28"));
        assert!(!valid_date("2026-02-29"));
        assert!(valid_date("2024-02-29"));
        assert!(!valid_date("2025-02-29"));
        assert!(valid_date("2000-02-29"));
        assert!(!valid_date("1900-02-29"));
        assert!(!valid_date("2026-04-31"));
        assert!(!valid_date("2026-13-01"));
        assert!(!valid_date("2026-00-10"));
        assert!(!valid_date("2026-01-00"));
        assert!(valid_date("2026-12-31"));
        assert!(!valid_date("2026-1-01"));
        assert!(!valid_date("26-01-01"));
        assert!(!valid_date(""));
    }

    #[test]
    fn record_with_impossible_calendar_date_is_rejected() {
        let bad = with(valid_value(), "recorded_at", json!("2026-02-31"));
        let problems = parse_record(&bad).unwrap_err();
        assert!(
            problems.iter().any(|(code, _)| code.as_str() == "E_ERRATA_DATE"),
            "{problems:?}"
        );
        let ok = with(valid_value(), "recorded_at", json!("2024-02-29"));
        assert!(parse_record(&ok).is_ok());
    }
}
