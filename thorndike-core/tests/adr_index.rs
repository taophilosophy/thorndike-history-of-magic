//! ADR 状态与索引一致性机检（全仓审计 D-07，2026-12-30）。
//!
//! 为什么会话外还有这份测试：`thorndike check repo` 的九项门禁不校验 `rules/adr/`，
//! 而 ADR 头部状态历史上出现三套写法（`已采纳`／`accepted`／`已批（…）`），
//! ADR-0093 甚至出现“头部 `superseded`、索引 `accepted`”互斥。把校验收编成集成测试，
//! 随 `cargo test` 在 CI 实拦，且不新增 CLI 面（避免与并行会话争用 `cli.rs`）。
//!
//! 判据（与 `rules/adr/README.md` 的“机读规范”一致）：
//! 1. 每个 `rules/adr/NNNN-*.md` 首个 `状态` 行须可归一到 `proposed`／`accepted`／`superseded`；
//! 2. 索引表每行的编号↔文件↔状态与文件本体一致；
//! 3. 索引行与磁盘文件一一对应，编号唯一。

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

fn adr_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("crate 位于仓库根下")
        .join("rules")
        .join("adr")
}

/// 把任意历史写法归一到标准词；返回 `None` 表示无法识别。
fn canonical_status(raw: &str) -> Option<&'static str> {
    let s = raw.trim().trim_start_matches(['*', ' ', '\u{3000}']);
    let head: String = s
        .chars()
        .take_while(|c| !matches!(c, '（' | '(' | '｜' | '|' | '\u{3000}' | ' '))
        .collect();
    let head = head.trim_end_matches(['：', ':']).to_lowercase();
    match head.as_str() {
        "accepted" | "已采纳" | "已批" => Some("accepted"),
        "superseded" | "已被取代" => Some("superseded"),
        "proposed" | "提议" => Some("proposed"),
        _ => None,
    }
}

/// 从文件头若干行提取 `状态` 值。兼容四种历史行式：
/// 1. `状态：accepted | 日期：…`（0001 等）；
/// 2. `日期：… ｜ 状态：已采纳 ｜ 关联：…`（0006 等，状态在行中）；
/// 3. `accepted | 2026-10-31`（0020 等，裸模板行，无标签）；
/// 4. `状态：**accepted（已裁定…）** | 日期：…`（0017 等，值带强调标记）。
fn header_status(text: &str) -> Option<String> {
    let lines: Vec<&str> = text.lines().take(14).collect();
    for line in &lines {
        let Some(pos) = line.find("状态") else {
            continue;
        };
        // “状态”之后的标签装饰：`：`、`**`、空格、全角空格、分隔竖线。
        let rest: String = line[pos + "状态".len()..]
            .trim_start_matches(['*', ':', '：', ' ', '　', '｜', '|'])
            .to_string();
        let value: String = rest.chars().take_while(|c| !matches!(c, '｜' | '|')).collect();
        let value = value.trim().trim_end_matches(['*', ' ']);
        if !value.is_empty() && canonical_status(value).is_some() {
            return Some(value.to_string());
        }
    }
    // 裸模板行（0020 等）：H1 之后的第 1–2 行若以标准词开头并带分隔符，视为状态行。
    for line in lines.iter().skip(1).take(2) {
        let cell = line.trim().trim_start_matches(['*', ' ', '　']);
        if !(cell.contains('|') || cell.contains('｜')) {
            continue;
        }
        let first = cell.split(['|', '｜']).next().unwrap_or("").trim();
        if !first.is_empty() && canonical_status(first).is_some() {
            return Some(first.to_string());
        }
    }
    None
}

struct AdrFile {
    number: String,
    status: &'static str,
}

fn load_adr_files(dir: &Path) -> Vec<(String, AdrFile)> {
    let mut out = Vec::new();
    for entry in fs::read_dir(dir).expect("读取 rules/adr") {
        let path = entry.expect("目录项").path();
        let Some(name) = path.file_name().and_then(|n| n.to_str()) else {
            continue;
        };
        if !name.ends_with(".md") || name == "README.md" {
            continue;
        }
        let Some(number) = name.split('-').next() else {
            continue;
        };
        if number.len() != 4 || !number.chars().all(|c| c.is_ascii_digit()) {
            continue;
        }
        let text = fs::read_to_string(&path).expect("读 ADR");
        let raw = header_status(&text).unwrap_or_else(|| panic!("{name} 头部缺少 `状态` 行（前 10 行内）"));
        let status = canonical_status(&raw)
            .unwrap_or_else(|| panic!("{name} 状态 `{raw}` 无法归一到 proposed/accepted/superseded"));
        out.push((
            name.to_string(),
            AdrFile {
                number: number.to_string(),
                status,
            },
        ));
    }
    out
}

/// 解析索引表：`| [NNNN](file) | 标题 | 状态 |`。
fn parse_index(text: &str) -> BTreeMap<String, (String, String)> {
    let mut rows = BTreeMap::new();
    for line in text.lines() {
        let line = line.trim();
        if !line.starts_with('|') || !line.contains("](") {
            continue;
        }
        let cells: Vec<&str> = line.trim_matches('|').split('|').collect();
        if cells.len() < 3 {
            continue;
        }
        let link_cell = cells[0].trim();
        let Some(open) = link_cell.find('[') else {
            continue;
        };
        let Some(close) = link_cell.find(']') else {
            continue;
        };
        let id = &link_cell[open + 1..close];
        if id.len() != 4 || !id.chars().all(|c| c.is_ascii_digit()) {
            continue;
        }
        let Some(lp) = link_cell.find('(') else {
            continue;
        };
        let Some(rp) = link_cell.rfind(')') else {
            continue;
        };
        let file = link_cell[lp + 1..rp].trim().to_string();
        let status = canonical_status(cells[2])
            .unwrap_or_else(|| panic!("索引行 {id} 的状态 `{}` 无法归一", cells[2].trim()))
            .to_string();
        rows.insert(id.to_string(), (file, status));
    }
    rows
}

#[test]
fn every_adr_header_and_index_row_agree() {
    let dir = adr_dir();
    let files = load_adr_files(&dir);
    assert!(
        files.len() >= 160,
        "ADR 数量异常：{}（rules/adr 可能不在预期位置）",
        files.len()
    );
    let index_text = fs::read_to_string(dir.join("README.md")).expect("读 rules/adr/README.md");
    let index = parse_index(&index_text);
    assert!(!index.is_empty(), "索引表未解析到任何行");

    let mut problems = Vec::new();
    let mut file_numbers = BTreeMap::new();
    for (name, adr) in &files {
        if let Some(prev) = file_numbers.insert(adr.number.clone(), name.clone()) {
            problems.push(format!("编号 {} 重复：{prev} 与 {name}", adr.number));
        }
        match index.get(&adr.number) {
            None => problems.push(format!("{name}（{}）在索引表中没有行", adr.number)),
            Some((file, status)) => {
                if file != name {
                    problems.push(format!("索引行 {} 指向 `{file}`，但磁盘文件为 `{name}`", adr.number));
                }
                if status != adr.status {
                    problems.push(format!(
                        "ADR {} 头部状态 `{}` 与索引 `{status}` 不一致（{name}）",
                        adr.number, adr.status
                    ));
                }
            }
        }
    }
    for (number, (file, _)) in &index {
        if !files.iter().any(|(name, _)| name == file) {
            problems.push(format!("索引行 {number} 指向的 `{file}` 不存在"));
        }
    }

    assert!(
        problems.is_empty(),
        "ADR 状态/索引一致性失败（{} 项）：\n{}",
        problems.len(),
        problems.join("\n")
    );
}

#[test]
fn readme_documents_machine_readable_mapping() {
    let dir = adr_dir();
    let text = fs::read_to_string(dir.join("README.md")).expect("读 rules/adr/README.md");
    for token in ["proposed", "accepted", "superseded", "机读规范"] {
        assert!(text.contains(token), "README 缺少 `{token}` 的状态规范说明");
    }
}

#[test]
fn canonical_status_covers_historical_spellings() {
    let cases = [
        ("accepted", "accepted"),
        ("已采纳", "accepted"),
        ("已批（2026-12-24）", "accepted"),
        ("accepted（双评强制部分被 ADR-0103 取代）", "accepted"),
        ("**accepted（已裁定，2026-11-13 收口）**", "accepted"),
        ("superseded（0082，2026-11-25：…）", "superseded"),
        ("proposed", "proposed"),
    ];
    for (raw, want) in cases {
        assert_eq!(canonical_status(raw), Some(want), "raw = {raw}");
    }
    assert_eq!(canonical_status("待定"), None);
}
