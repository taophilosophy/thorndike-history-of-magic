#![forbid(unsafe_code)]

use clap::{Parser, Subcommand};
use regex::Regex;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::collections::BTreeSet;
use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

#[derive(Parser)]
#[command(name = "thorndike", version, about = "《魔法与实验科学史》翻译项目检查与工具内核")]
struct Cli {
    /// 输出 JSON 信封
    #[arg(long, global = true)]
    json: bool,

    /// 仓库根目录
    #[arg(long, global = true, default_value = ".")]
    root: PathBuf,

    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// 判据检查
    Check {
        #[command(subcommand)]
        what: CheckWhat,
    },
}

#[derive(Subcommand)]
enum CheckWhat {
    /// 核对底本 PDF 的 SHA-256 与大小
    Sources,
    /// 核对 zh/SUMMARY.md 链接与 H1
    Summary,
    /// 检查 zh/ 中的引号体例
    Quotes,
    /// 检查叙事/规则/规格文件体积
    DocSize,
    /// 检查根目录白名单
    Junk,
    /// 检查页锚点与页码脚注配对
    Pages,
    /// 运行全部检查
    All,
}

#[derive(Debug)]
enum AppError {
    Missing(String),
    Data(String),
}

impl AppError {
    fn exit_code(&self) -> u8 {
        match self {
            AppError::Missing(_) => 2,
            AppError::Data(_) => 3,
        }
    }
    fn message(&self) -> &str {
        match self {
            AppError::Missing(s) | AppError::Data(s) => s,
        }
    }
}

#[derive(Clone)]
struct Finding {
    level: &'static str,
    code: String,
    message: String,
}

impl Finding {
    fn error(code: &str, message: impl Into<String>) -> Self {
        Self {
            level: "error",
            code: code.to_string(),
            message: message.into(),
        }
    }
    fn warn(code: &str, message: impl Into<String>) -> Self {
        Self {
            level: "warn",
            code: code.to_string(),
            message: message.into(),
        }
    }
    fn to_json(&self) -> Value {
        json!({"level": self.level, "code": self.code, "message": self.message})
    }
}

struct Outcome {
    errors: Vec<Finding>,
    warnings: Vec<Finding>,
    data: Value,
}

impl Outcome {
    fn new(data: Value) -> Self {
        Self {
            errors: Vec::new(),
            warnings: Vec::new(),
            data,
        }
    }
    fn err(&mut self, code: &str, message: impl Into<String>) {
        self.errors.push(Finding::error(code, message));
    }
    fn warn(&mut self, code: &str, message: impl Into<String>) {
        self.warnings.push(Finding::warn(code, message));
    }
    fn merge(&mut self, other: Outcome) {
        self.errors.extend(other.errors);
        self.warnings.extend(other.warnings);
    }
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    let root = cli.root;
    match run(&cli.command, &root) {
        Ok(outcome) => {
            let ok = outcome.errors.is_empty();
            let code = if ok { 0u8 } else { 1u8 };
            if cli.json {
                let payload = json!({
                    "tool": "thorndike",
                    "ok": ok,
                    "exit_code": code,
                    "warnings": outcome.warnings.iter().map(Finding::to_json).collect::<Vec<_>>(),
                    "errors": outcome.errors.iter().map(Finding::to_json).collect::<Vec<_>>(),
                    "data": outcome.data,
                });
                println!(
                    "{}",
                    serde_json::to_string_pretty(&payload).unwrap_or_else(|_| "{}".to_string())
                );
            } else {
                if ok {
                    println!("ok");
                } else {
                    println!("fail");
                }
                for e in &outcome.errors {
                    println!("error [{}]: {}", e.code, e.message);
                }
                for w in &outcome.warnings {
                    println!("warn  [{}]: {}", w.code, w.message);
                }
            }
            ExitCode::from(code)
        }
        Err(err) => {
            if cli.json {
                let payload = json!({
                    "tool": "thorndike",
                    "ok": false,
                    "exit_code": err.exit_code(),
                    "warnings": [],
                    "errors": [{"level": "error", "code": "E_INPUT", "message": err.message()}],
                    "data": {}
                });
                println!(
                    "{}",
                    serde_json::to_string_pretty(&payload).unwrap_or_else(|_| "{}".to_string())
                );
            } else {
                eprintln!("error: {}", err.message());
            }
            ExitCode::from(err.exit_code())
        }
    }
}

fn run(command: &Command, root: &Path) -> Result<Outcome, AppError> {
    match command {
        Command::Check { what } => match what {
            CheckWhat::Sources => check_sources(root),
            CheckWhat::Summary => check_summary(root),
            CheckWhat::Quotes => check_quotes(root),
            CheckWhat::DocSize => check_doc_size(root),
            CheckWhat::Junk => check_junk(root),
            CheckWhat::Pages => check_pages(root),
            CheckWhat::All => {
                let mut all = Outcome::new(json!({}));
                let mut data = serde_json::Map::new();
                for (name, res) in [
                    ("sources", check_sources(root)),
                    ("summary", check_summary(root)),
                    ("quotes", check_quotes(root)),
                    ("doc-size", check_doc_size(root)),
                    ("junk", check_junk(root)),
                    ("pages", check_pages(root)),
                ] {
                    match res {
                        Ok(o) => {
                            data.insert(name.to_string(), o.data.clone());
                            all.merge(o);
                        }
                        Err(e) => all.err("E_CHECK", format!("{name}: {}", e.message())),
                    }
                }
                all.data = Value::Object(data);
                Ok(all)
            }
        },
    }
}

fn sha256_file(path: &Path) -> std::io::Result<(String, u64)> {
    let mut file = fs::File::open(path)?;
    let mut hasher = Sha256::new();
    let mut buf = [0u8; 64 * 1024];
    let mut total = 0u64;
    loop {
        let n = file.read(&mut buf)?;
        if n == 0 {
            break;
        }
        hasher.update(&buf[..n]);
        total += n as u64;
    }
    let digest = hasher.finalize();
    let mut hex = String::with_capacity(digest.len() * 2);
    for b in digest {
        hex.push_str(&format!("{b:02x}"));
    }
    Ok((hex, total))
}

fn collect_files(dir: &Path, ext: &str, out: &mut Vec<PathBuf>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        let name = entry.file_name();
        let name_str = name.to_string_lossy();
        if matches!(
            name_str.as_ref(),
            ".git" | "target" | "node_modules" | "_sources" | ".mimosa"
        ) {
            continue;
        }
        if path.is_dir() {
            collect_files(&path, ext, out);
        } else if path.extension().and_then(|s| s.to_str()) == Some(ext) {
            out.push(path);
        }
    }
}

fn rel(root: &Path, path: &Path) -> String {
    path.strip_prefix(root)
        .unwrap_or(path)
        .to_string_lossy()
        .replace('\\', "/")
}

fn json_str(value: &Value, key: &str) -> String {
    value.get(key).and_then(Value::as_str).unwrap_or_default().to_string()
}

fn json_u64(value: &Value, key: &str) -> u64 {
    value.get(key).and_then(Value::as_u64).unwrap_or_default()
}

fn check_sources(root: &Path) -> Result<Outcome, AppError> {
    let path = root.join("baseline/sources.json");
    let text =
        fs::read_to_string(&path).map_err(|e| AppError::Missing(format!("无法读取 {}: {e}", rel(root, &path))))?;
    let doc: Value =
        serde_json::from_str(&text).map_err(|e| AppError::Data(format!("{} 不是有效 JSON: {e}", rel(root, &path))))?;
    let volumes = doc
        .get("volumes")
        .and_then(Value::as_array)
        .ok_or_else(|| AppError::Data("sources.json 缺少 volumes 数组".to_string()))?;

    let mut outcome = Outcome::new(json!({"checked": 0, "volumes": []}));
    let mut details = Vec::new();
    for vol in volumes {
        let volume = json_u64(vol, "volume");
        let witness = vol.get("witness").cloned().unwrap_or(Value::Null);
        let file = json_str(&witness, "file");
        let expected = json_str(&witness, "sha256");
        let expected_bytes = json_u64(&witness, "bytes");
        let pdf_pages = json_u64(&witness, "pdf_pages");
        let full = if Path::new(&file).is_absolute() {
            PathBuf::from(&file)
        } else {
            root.join(&file)
        };
        let mut detail = json!({
            "volume": volume,
            "file": file,
            "expected_sha256": expected,
            "expected_bytes": expected_bytes,
            "pdf_pages": pdf_pages,
        });
        if !full.exists() {
            outcome.err("E_SOURCE_MISSING", format!("第 {volume} 卷底本缺失: {file}"));
            detail["ok"] = json!(false);
            details.push(detail);
            continue;
        }
        match sha256_file(&full) {
            Ok((actual, bytes)) => {
                let mut ok = true;
                if actual != expected {
                    outcome.err(
                        "E_SOURCE_SHA256",
                        format!("第 {volume} 卷 SHA-256 不符: 期望 {expected}，实际 {actual}"),
                    );
                    ok = false;
                }
                if expected_bytes != 0 && bytes != expected_bytes {
                    outcome.err(
                        "E_SOURCE_BYTES",
                        format!("第 {volume} 卷字节数不符: 期望 {expected_bytes}，实际 {bytes}"),
                    );
                    ok = false;
                }
                detail["actual_sha256"] = json!(actual);
                detail["actual_bytes"] = json!(bytes);
                detail["ok"] = json!(ok);
                details.push(detail);
            }
            Err(e) => {
                outcome.err("E_SOURCE_READ", format!("第 {volume} 卷读取失败: {e}"));
                detail["ok"] = json!(false);
                details.push(detail);
            }
        }
    }
    outcome.data["checked"] = json!(volumes.len());
    outcome.data["volumes"] = json!(details);
    Ok(outcome)
}

fn first_h1(text: &str) -> Option<String> {
    let mut lines = text.lines();
    let first = lines.next()?;
    let mut rest: Vec<&str> = Vec::new();
    if first.trim() == "---" {
        let mut in_fm = true;
        for line in lines.by_ref() {
            if line.trim() == "---" && in_fm {
                in_fm = false;
                continue;
            }
            if !in_fm {
                rest.push(line);
            }
        }
    } else {
        rest.push(first);
        rest.extend(lines);
    }
    rest.into_iter()
        .find(|line| !line.trim().is_empty())
        .and_then(|line| line.strip_prefix("# ").map(|s| s.trim().to_string()))
}

fn check_summary(root: &Path) -> Result<Outcome, AppError> {
    let path = root.join("zh/SUMMARY.md");
    let text =
        fs::read_to_string(&path).map_err(|e| AppError::Missing(format!("无法读取 {}: {e}", rel(root, &path))))?;
    let link_re = Regex::new(r"^\s*\*\s+\[(.+?)\]\(([^)]+)\)\s*$").map_err(|e| AppError::Data(e.to_string()))?;
    let zh_dir = root.join("zh");
    let mut outcome = Outcome::new(json!({"links": 0, "checked": 0}));
    let mut links = 0usize;
    let mut checked = 0usize;
    let mut seen = BTreeSet::new();
    for (idx, line) in text.lines().enumerate() {
        let Some(cap) = link_re.captures(line) else {
            continue;
        };
        links += 1;
        let title = cap[1].trim().to_string();
        let target = cap[2].trim().to_string();
        if target.starts_with("http://") || target.starts_with("https://") {
            outcome.warn("W_SUMMARY_EXTERNAL", format!("第 {} 行外链: {target}", idx + 1));
            continue;
        }
        if !seen.insert(target.clone()) {
            outcome.warn("W_SUMMARY_DUP", format!("第 {} 行重复路径: {target}", idx + 1));
        }
        let resolved = zh_dir.join(&target);
        if !resolved.exists() {
            outcome.err(
                "E_SUMMARY_MISSING",
                format!("第 {} 行链接目标不存在: {target}", idx + 1),
            );
            continue;
        }
        checked += 1;
        let is_readme = target.starts_with("../") || target.ends_with("README.md");
        if !is_readme && target.ends_with(".md") {
            match fs::read_to_string(&resolved) {
                Ok(content) => match first_h1(&content) {
                    Some(h1) if h1 == title => {}
                    Some(h1) => outcome.err(
                        "E_SUMMARY_H1",
                        format!("第 {} 行 H1 不一致: 目录“{title}”，文件“{h1}”（{target}）", idx + 1),
                    ),
                    None => outcome.err(
                        "E_SUMMARY_H1_MISSING",
                        format!("第 {} 行目标缺少 H1: {target}", idx + 1),
                    ),
                },
                Err(e) => outcome.err("E_SUMMARY_READ", format!("{target}: {e}")),
            }
        }
    }
    outcome.data["links"] = json!(links);
    outcome.data["checked"] = json!(checked);
    Ok(outcome)
}

fn is_word_char(ch: char) -> bool {
    ch.is_alphanumeric() && (ch as u32) < 0x3000
}

fn is_apostrophe(chars: &[char], i: usize) -> bool {
    if i == 0 || i + 1 >= chars.len() {
        return false;
    }
    is_word_char(chars[i - 1]) && is_word_char(chars[i + 1])
}

fn count_quote_marks(text: &str, mark: char) -> usize {
    let chars: Vec<char> = text.chars().collect();
    let mut count = 0usize;
    for (i, &ch) in chars.iter().enumerate() {
        if ch != mark {
            continue;
        }
        if matches!(mark, '\'' | '’') && is_apostrophe(&chars, i) {
            continue;
        }
        count += 1;
    }
    count
}

fn check_quotes(root: &Path) -> Result<Outcome, AppError> {
    let zh_dir = root.join("zh");
    if !zh_dir.exists() {
        return Err(AppError::Missing("zh/ 目录不存在".to_string()));
    }
    let mut files = Vec::new();
    collect_files(&zh_dir, "md", &mut files);
    files.sort();
    let mut outcome = Outcome::new(json!({"files": files.len(), "issues": 0}));
    let mut issues = 0usize;
    for file in &files {
        let Ok(text) = fs::read_to_string(file) else {
            outcome.err("E_QUOTE_READ", format!("读取失败: {}", rel(root, file)));
            continue;
        };
        let mut in_fence = false;
        for (lineno, line) in text.lines().enumerate() {
            if line.trim_start().starts_with("```") {
                in_fence = !in_fence;
                continue;
            }
            if in_fence {
                continue;
            }
            let chars: Vec<char> = line.chars().collect();
            for (i, &ch) in chars.iter().enumerate() {
                let bad = match ch {
                    '「' | '」' | '『' | '』' | '＂' | '"' => Some("禁止的引号字符"),
                    '\'' => {
                        if is_apostrophe(&chars, i) {
                            None
                        } else {
                            Some("直单引号")
                        }
                    }
                    _ => None,
                };
                if let Some(reason) = bad {
                    issues += 1;
                    outcome.err(
                        "E_QUOTE",
                        format!("{}:{}: {reason} “{ch}”", rel(root, file), lineno + 1),
                    );
                }
            }
            let opens = line.chars().filter(|&c| c == '“').count();
            let closes = line.chars().filter(|&c| c == '”').count();
            let s_opens = line.chars().filter(|&c| c == '‘').count();
            let s_closes = line.chars().filter(|&c| c == '’').count();
            if opens != closes || s_opens != s_closes {
                // 引号可跨行，改在文件末尾汇总；此处不报。
            }
        }
        let d_open = count_quote_marks(&text, '“');
        let d_close = count_quote_marks(&text, '”');
        if d_open != d_close {
            issues += 1;
            outcome.err(
                "E_QUOTE_PAIR",
                format!("{}: 双引号不成对（“={d_open}，”={d_close}）", rel(root, file)),
            );
        }
        let s_open = count_quote_marks(&text, '‘');
        let s_close = count_quote_marks(&text, '’');
        if s_open != s_close {
            issues += 1;
            outcome.err(
                "E_QUOTE_PAIR",
                format!("{}: 单引号不成对（‘={s_open}，’={s_close}）", rel(root, file)),
            );
        }
    }
    outcome.data["issues"] = json!(issues);
    Ok(outcome)
}

fn check_doc_size(root: &Path) -> Result<Outcome, AppError> {
    let mut files = Vec::new();
    for dir in ["rules", "specs"] {
        collect_files(&root.join(dir), "md", &mut files);
    }
    for name in ["README.md", "AGENTS.md", "RIGHTS.md"] {
        let p = root.join(name);
        if p.exists() {
            files.push(p);
        }
    }
    files.sort();
    let mut outcome = Outcome::new(json!({"files": files.len(), "issues": 0}));
    let mut issues = 0usize;
    for file in &files {
        let relpath = rel(root, file);
        if relpath.starts_with("rules/adr/") || relpath.starts_with("rules/reference/") {
            continue;
        }
        let Ok(text) = fs::read_to_string(file) else {
            outcome.err("E_SIZE_READ", format!("读取失败: {relpath}"));
            continue;
        };
        let lines = text.lines().count();
        let bytes = text.len();
        let rule_file = relpath.starts_with("rules/")
            && file
                .file_name()
                .and_then(|s| s.to_str())
                .is_some_and(|n| n.chars().next().is_some_and(|c| c.is_ascii_digit()));
        let (line_limit, byte_limit) = if rule_file {
            (300, 30 * 1024)
        } else {
            (1000, 100 * 1024)
        };
        if lines > line_limit || bytes > byte_limit {
            issues += 1;
            outcome.err(
                "E_DOC_SIZE",
                format!("{relpath}: {lines} 行 / {bytes} 字节，超限（{line_limit} 行 / {byte_limit} 字节）"),
            );
        }
    }
    outcome.data["issues"] = json!(issues);
    Ok(outcome)
}

fn check_junk(root: &Path) -> Result<Outcome, AppError> {
    let allowed: BTreeSet<&str> = [
        ".git",
        ".gitattributes",
        ".gitignore",
        ".gitbook.yaml",
        ".editorconfig",
        ".markdownlint-cli2.jsonc",
        ".autocorrectrc",
        ".specify",
        ".mimosa",
        ".github",
        ".zcode",
        ".secrets",
        "README.md",
        "AGENTS.md",
        "RIGHTS.md",
        "NOTICE",
        "LICENSE",
        "rules",
        "specs",
        "baseline",
        "zh",
        "en",
        "tasks",
        "journal",
        "_sources",
        "thorndike-core",
        "Cargo.toml",
        "Cargo.lock",
        "rust-toolchain.toml",
        "rustfmt.toml",
        "clippy.toml",
        "deny.toml",
        "CHANGELOG.md",
        "GOVERNANCE.md",
        "CITATION.cff",
        "DEPENDENCIES.md",
        "REUSE.toml",
        "LICENSES",
        "target",
        "state",
        "script",
    ]
    .into_iter()
    .collect();
    let entries = fs::read_dir(root).map_err(|e| AppError::Missing(format!("无法读取根目录: {e}")))?;
    let mut outcome = Outcome::new(json!({"entries": 0, "unknown": 0}));
    let mut count = 0usize;
    let mut unknown = 0usize;
    let mut names = Vec::new();
    for entry in entries.flatten() {
        count += 1;
        let name = entry.file_name().to_string_lossy().to_string();
        names.push(name.clone());
        if !allowed.contains(name.as_str()) {
            unknown += 1;
            outcome.err("E_JUNK", format!("根目录出现未登记条目: {name}"));
        }
    }
    names.sort();
    outcome.data["entries"] = json!(count);
    outcome.data["unknown"] = json!(unknown);
    outcome.data["names"] = json!(names);
    Ok(outcome)
}

fn check_pages(root: &Path) -> Result<Outcome, AppError> {
    let en_dir = root.join("en");
    let zh_dir = root.join("zh");
    let mut en_files = Vec::new();
    collect_files(&en_dir, "md", &mut en_files);
    en_files.sort();
    let marker_re = Regex::new(r"<!--\s*p\.([A-Za-z0-9-]+)\s*-->").map_err(|e| AppError::Data(e.to_string()))?;
    let def_re = Regex::new(r"(?m)^\[\^pg([A-Za-z0-9-]+)\]:\s*原书第\s*([^\s。]+)\s*页。\s*$")
        .map_err(|e| AppError::Data(e.to_string()))?;
    let ref_re = Regex::new(r"\[\^pg([A-Za-z0-9-]+)\]").map_err(|e| AppError::Data(e.to_string()))?;

    let mut outcome = Outcome::new(json!({"en_files": en_files.len(), "markers": 0, "translated_markers": 0}));
    let mut total_markers = 0usize;
    let mut translated = 0usize;
    for en_file in &en_files {
        let rel_en = rel(root, en_file);
        let Ok(en_text) = fs::read_to_string(en_file) else {
            outcome.err("E_PAGES_READ", format!("读取失败: {rel_en}"));
            continue;
        };
        let en_markers: BTreeSet<String> = marker_re.captures_iter(&en_text).map(|c| c[1].to_string()).collect();
        total_markers += en_markers.len();
        let rel_zh = rel_en.strip_prefix("en/").unwrap_or(&rel_en);
        let zh_file = zh_dir.join(rel_zh);
        if !zh_file.exists() {
            if !en_markers.is_empty() {
                outcome.warn("W_PAGES_NO_ZH", format!("缺少中文镜像文件: zh/{rel_zh}"));
            }
            continue;
        }
        let Ok(zh_text) = fs::read_to_string(&zh_file) else {
            outcome.err("E_PAGES_READ", format!("读取失败: zh/{rel_zh}"));
            continue;
        };
        let mut refs = BTreeSet::new();
        let mut defs = BTreeSet::new();
        for line in zh_text.lines() {
            if let Some(cap) = def_re.captures(line) {
                let key = cap[1].to_string();
                let value = cap[2].to_string();
                if key != value {
                    outcome.err(
                        "E_PAGES_DEF",
                        format!("zh/{rel_zh}: 脚注 pg{key} 的页码文本为“{value}”"),
                    );
                }
                defs.insert(key);
            } else {
                for cap in ref_re.captures_iter(line) {
                    refs.insert(cap[1].to_string());
                }
            }
        }
        for r in &refs {
            if !defs.contains(r) {
                outcome.err("E_PAGES_REF", format!("zh/{rel_zh}: 脚注引用 [^pg{r}] 无定义"));
            }
        }
        for d in &defs {
            if !refs.contains(d) {
                outcome.err("E_PAGES_DEF", format!("zh/{rel_zh}: 脚注定义 [^pg{d}] 无引用"));
            }
        }
        if refs.is_empty() && defs.is_empty() {
            if !en_markers.is_empty() {
                outcome.warn(
                    "W_PAGES_PENDING",
                    format!("zh/{rel_zh}: 尚未转写页码脚注（en 有 {} 个页锚点）", en_markers.len()),
                );
            }
            continue;
        }
        translated += refs.len();
        if refs != en_markers {
            let missing: Vec<_> = en_markers.difference(&refs).cloned().collect();
            let extra: Vec<_> = refs.difference(&en_markers).cloned().collect();
            outcome.err(
                "E_PAGES_SET",
                format!("zh/{rel_zh}: 页脚注集合与 en 页锚点不一致；缺 {missing:?}，多 {extra:?}"),
            );
        }
    }
    outcome.data["markers"] = json!(total_markers);
    outcome.data["translated_markers"] = json!(translated);
    Ok(outcome)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn apostrophe_inside_word_is_not_a_quote_mark() {
        assert!(is_apostrophe(&['l', '’', 'A'], 1));
        assert!(is_apostrophe(&['s', '\'', 's'], 1));
        assert!(!is_apostrophe(&['。', '’', '中'], 1));
    }

    #[test]
    fn quote_counts_ignore_apostrophes() {
        assert_eq!(count_quote_marks("l’Afrique et Thorndike’s book", '’'), 0);
        assert_eq!(count_quote_marks("‘引文’与“双引号”", '’'), 1);
        assert_eq!(count_quote_marks("“引号”", '“'), 1);
    }

    #[test]
    fn first_h1_skips_front_matter() {
        let text = "---\ntitle: x\n---\n\n# 第一章 导论 Introduction\n";
        assert_eq!(first_h1(text).as_deref(), Some("第一章 导论 Introduction"));
    }

    #[test]
    fn first_h1_requires_leading_heading() {
        let text = "正文\n\n# 标题\n";
        assert_eq!(first_h1(text), None);
    }
}
