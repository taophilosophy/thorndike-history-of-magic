//! `fb2`：俄语出版译本 FB2 → GitBook Markdown 转换与段落清单（001-J1）。
//!
//! 源登记 `baseline/ru-sources.json`（FB2 置于 `_sources/`，不入版控）；
//! 生成 `ru/` 参考译本 Markdown（仓库根，按 D-17 公开入库）与
//! `baseline/ru-paragraphs.jsonl` 段落清单；转换保真 1:1（每个正文 `<p>`
//! 对应一个稳定 `para_id` 与文本哈希，标题／边注／脚注另记）。
//!
//! 内部边界：工具只做解析、转换、计数守恒与确定性渲染；不作学术裁定，不替代人工校读。

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

use clap::Subcommand;
use roxmltree::{Document, Node};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

use crate::outcome::{AppError, Outcome};
use crate::util::{read_text, rel};

/// 校验登记表中的相对路径：拒绝绝对路径、盘符、反斜杠、控制字符与 `..`/`.`/空段。
fn safe_registry_path(value: &str, label: &str) -> Result<(), AppError> {
    if value.is_empty() {
        return Err(AppError::Data(format!("{label} 不得为空")));
    }
    let bytes = value.as_bytes();
    if value.starts_with('/') || value.starts_with('\\') {
        return Err(AppError::Data(format!("{label} 不得为绝对路径: {value}")));
    }
    if value.contains('\\') {
        return Err(AppError::Data(format!("{label} 不得含反斜杠: {value}")));
    }
    if value.chars().any(char::is_control) {
        return Err(AppError::Data(format!("{label} 含控制字符: {value}")));
    }
    if bytes.len() >= 2 && bytes[0].is_ascii_alphabetic() && bytes[1] == b':' {
        return Err(AppError::Data(format!("{label} 不得含盘符: {value}")));
    }
    for segment in value.split('/') {
        if segment.is_empty() || segment == "." || segment == ".." {
            return Err(AppError::Data(format!("{label} 路径段非法（{segment:?}）: {value}")));
        }
    }
    Ok(())
}

/// 章文件与前置页文件名须为纯文件名（不得含目录分隔符），防止借 `../` 写出目标目录。
fn safe_bare_filename(value: &str, label: &str) -> Result<(), AppError> {
    safe_registry_path(value, label)?;
    if value.contains('/') {
        return Err(AppError::Data(format!("{label} 须为纯文件名（不得含 /）: {value}")));
    }
    Ok(())
}

const FB2_NS: &str = "http://www.gribuser.ru/xml/fictionbook/2.0";
const REGISTRY_PATH: &str = "baseline/ru-sources.json";

/// `thorndike fb2` 子命令。
#[derive(Debug, Clone, PartialEq, Eq, Subcommand)]
pub enum Fb2What {
    /// 校验单个 FB2：良构、命名空间、元数据、章节与段落统计
    Check {
        /// FB2 文件（相对 `--root` 或绝对路径）
        file: PathBuf,
    },
    /// 按 `baseline/ru-sources.json` 渲染 `ru/` 与段落清单（`--check` 只读比对）
    Render {
        /// 源登记 JSON（缺省 `baseline/ru-sources.json`）
        #[arg(long)]
        registry: Option<PathBuf>,
        /// 仅校验既有输出与渲染结果一致，不写盘
        #[arg(long)]
        check: bool,
    },
}

#[derive(Debug, Clone)]
struct ChapterSpec {
    chapter: u32,
    file: String,
    /// 卷内子目录（ADR-0161：如 `Book_I_The_Roman_Empire`）；空串表示卷根。
    dir: String,
}

#[derive(Debug, Clone)]
struct BookSpec {
    book: u32,
    volume: u32,
    source: String,
    sha256: String,
    bytes: u64,
    author: String,
    book_title: String,
    translator: String,
    publisher: String,
    place: String,
    year: String,
    isbn: String,
    foreword_file: String,
    foreword_label: String,
    chapters: Vec<ChapterSpec>,
}

#[derive(Debug, Clone)]
struct Registry {
    generated_at: String,
    volume_dir: String,
    front_matter_file: String,
    manifest_file: String,
    books: Vec<BookSpec>,
}

#[derive(Debug, Clone)]
struct Block {
    kind: &'static str,
    plain: String,
    margin_note: Option<String>,
    note_id: Option<String>,
}

#[derive(Debug, Clone)]
struct RenderedFile {
    path: String,
    chapter: u32,
    content: String,
    blocks: Vec<Block>,
}

#[derive(Debug, Clone)]
struct BookRendered {
    book: u32,
    files: Vec<RenderedFile>,
}

fn resolve(root: &Path, path: &Path) -> PathBuf {
    if path.is_absolute() {
        path.to_path_buf()
    } else {
        root.join(path)
    }
}

fn required_str(obj: &serde_json::Map<String, Value>, key: &str, label: &str) -> Result<String, AppError> {
    obj.get(key)
        .and_then(Value::as_str)
        .map(ToString::to_string)
        .ok_or_else(|| AppError::Data(format!("{label} 缺少字符串字段 {key}")))
}

fn optional_str(obj: &serde_json::Map<String, Value>, key: &str) -> String {
    obj.get(key).and_then(Value::as_str).unwrap_or_default().to_string()
}

fn load_registry(path: &Path, root: &Path) -> Result<Registry, AppError> {
    let text = read_text(path, &rel(root, path))?;
    let doc: Value =
        serde_json::from_str(&text).map_err(|e| AppError::Data(format!("{} 不是有效 JSON: {e}", rel(root, path))))?;
    let obj = doc
        .as_object()
        .ok_or_else(|| AppError::Data("ru-sources.json 根须为对象".to_string()))?;
    if required_str(obj, "schema", "ru-sources.json")? != "thorndike-ru-sources/v1" {
        return Err(AppError::Data(
            "ru-sources.json schema 须为 thorndike-ru-sources/v1".to_string(),
        ));
    }
    let mut books = Vec::new();
    let arr = obj
        .get("books")
        .and_then(Value::as_array)
        .ok_or_else(|| AppError::Data("ru-sources.json 缺少 books 数组".to_string()))?;
    for item in arr {
        let b = item
            .as_object()
            .ok_or_else(|| AppError::Data("books[] 须为对象".to_string()))?;
        let book = b.get("book").and_then(Value::as_u64).unwrap_or(0) as u32;
        let volume = b.get("volume").and_then(Value::as_u64).unwrap_or(0) as u32;
        let bytes = b.get("bytes").and_then(Value::as_u64).unwrap_or(0);
        let chapters_arr = b
            .get("chapters")
            .and_then(Value::as_array)
            .ok_or_else(|| AppError::Data(format!("books[book={book}] 缺少 chapters 数组")))?;
        let mut chapters = Vec::new();
        for ch in chapters_arr {
            let c = ch
                .as_object()
                .ok_or_else(|| AppError::Data("chapters[] 须为对象".to_string()))?;
            let _ = required_str(c, "title_en", "chapters[]")?;
            let file = required_str(c, "file", "chapters[]")?;
            safe_bare_filename(&file, "chapters[].file")?;
            let dir = c.get("dir").and_then(Value::as_str).unwrap_or("").to_string();
            if !dir.is_empty() {
                safe_registry_path(&dir, "chapters[].dir")?;
            }
            chapters.push(ChapterSpec {
                chapter: c.get("chapter").and_then(Value::as_u64).unwrap_or(0) as u32,
                file,
                dir,
            });
        }
        let source = required_str(b, "source", &format!("books[book={book}]"))?;
        let foreword_file = required_str(b, "foreword_file", &format!("books[book={book}]"))?;
        safe_registry_path(&source, "books[].source")?;
        safe_bare_filename(&foreword_file, "books[].foreword_file")?;
        books.push(BookSpec {
            book,
            volume,
            source,
            sha256: required_str(b, "sha256", &format!("books[book={book}]"))?,
            bytes,
            author: required_str(b, "author", &format!("books[book={book}]"))?,
            book_title: required_str(b, "book_title", &format!("books[book={book}]"))?,
            translator: required_str(b, "translator", &format!("books[book={book}]"))?,
            publisher: required_str(b, "publisher", &format!("books[book={book}]"))?,
            place: required_str(b, "place", &format!("books[book={book}]"))?,
            year: required_str(b, "year", &format!("books[book={book}]"))?,
            isbn: optional_str(b, "isbn"),
            foreword_file,
            foreword_label: required_str(b, "foreword_label", &format!("books[book={book}]"))?,
            chapters,
        });
    }
    let output_dir = required_str(obj, "output_dir", "ru-sources.json")?;
    let volume_dir = required_str(obj, "volume_dir", "ru-sources.json")?;
    let front_matter_file = required_str(obj, "front_matter_file", "ru-sources.json")?;
    let summary_file = required_str(obj, "summary_file", "ru-sources.json")?;
    let manifest_file = required_str(obj, "manifest_file", "ru-sources.json")?;
    safe_registry_path(&output_dir, "output_dir")?;
    safe_registry_path(&volume_dir, "volume_dir")?;
    safe_bare_filename(&front_matter_file, "front_matter_file")?;
    safe_registry_path(&summary_file, "summary_file")?;
    safe_registry_path(&manifest_file, "manifest_file")?;
    let volume_prefix = format!("{output_dir}/");
    if !volume_dir.starts_with(&volume_prefix) || !summary_file.starts_with(&volume_prefix) {
        return Err(AppError::Data(
            "volume_dir 与 summary_file 必须位于 output_dir 之下".to_string(),
        ));
    }
    Ok(Registry {
        generated_at: required_str(obj, "generated_at", "ru-sources.json")?,
        volume_dir,
        front_matter_file,
        manifest_file,
        books,
    })
}

fn sha256_hex(bytes: &[u8]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(bytes);
    let digest = hasher.finalize();
    let mut out = String::with_capacity(digest.len() * 2);
    for byte in digest {
        use std::fmt::Write as _;
        let _ = write!(out, "{byte:02x}");
    }
    out
}

fn collapse_ws(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let mut in_space = false;
    for ch in input.chars() {
        if ch.is_whitespace() || ch == '\u{00a0}' {
            if !out.is_empty() && !in_space {
                out.push(' ');
                in_space = true;
            }
        } else {
            out.push(ch);
            in_space = false;
        }
    }
    out.trim().to_string()
}

fn escape_md_text(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for ch in text.chars() {
        match ch {
            '\\' | '*' | '_' | '`' | '[' | ']' => {
                out.push('\\');
                out.push(ch);
            }
            _ => out.push(ch),
        }
    }
    out
}

fn node_tag<'a, 'input>(node: Node<'a, 'input>) -> &'input str {
    node.tag_name().name()
}

fn element_children<'a, 'input>(node: Node<'a, 'input>) -> impl Iterator<Item = Node<'a, 'input>> {
    node.children().filter(|c| c.is_element())
}

fn href_of(node: Node<'_, '_>) -> String {
    node.attributes()
        .find(|attr| attr.name() == "href")
        .map(|attr| attr.value().to_string())
        .unwrap_or_default()
}

struct InlineCtx {
    refs: Vec<String>,
}

fn inline_md(node: Node<'_, '_>, ctx: &mut InlineCtx) -> String {
    let mut raw = String::new();
    for child in node.children() {
        if child.is_text() {
            if let Some(text) = child.text() {
                raw.push_str(&escape_md_text(text));
            }
        } else if child.is_element() {
            let tag = node_tag(child);
            match tag {
                "emphasis" => {
                    let inner = collapse_ws(&inline_plain(child));
                    if inner.is_empty() {
                        continue;
                    }
                    raw.push('*');
                    raw.push_str(&escape_md_text(&inner));
                    raw.push('*');
                }
                "strong" => {
                    let inner = collapse_ws(&inline_plain(child));
                    if inner.is_empty() {
                        continue;
                    }
                    raw.push_str("**");
                    raw.push_str(&escape_md_text(&inner));
                    raw.push_str("**");
                }
                "a" => {
                    let href = href_of(child);
                    let inner = collapse_ws(&inline_plain(child));
                    if child.attribute("type") == Some("note") {
                        let id = href.strip_prefix('#').unwrap_or(&href).to_string();
                        if !id.is_empty() {
                            if !ctx.refs.contains(&id) {
                                ctx.refs.push(id.clone());
                            }
                            raw.push_str(&format!("[^{id}]"));
                        } else if !inner.is_empty() {
                            raw.push_str(&inner);
                        }
                    } else if href.starts_with("http://") || href.starts_with("https://") {
                        raw.push_str(&format!("[{inner}]({href})"));
                    } else if !inner.is_empty() {
                        raw.push_str(&inner);
                    }
                }
                "code" => {
                    let inner = inline_plain(child);
                    raw.push('`');
                    raw.push_str(&inner);
                    raw.push('`');
                }
                "image" => {}
                _ => {
                    raw.push_str(&inline_md(child, ctx));
                }
            }
        }
    }
    raw
}

fn inline_plain(node: Node<'_, '_>) -> String {
    let mut out = String::new();
    for child in node.children() {
        if child.is_text() {
            if let Some(text) = child.text() {
                out.push_str(text);
            }
        } else if child.is_element() {
            out.push_str(&inline_plain(child));
        }
    }
    out
}

fn normalize_inline(raw: &str) -> String {
    collapse_ws(raw)
}

fn title_text(title: Node<'_, '_>) -> String {
    let parts: Vec<String> = element_children(title)
        .filter(|c| node_tag(*c) == "p" || node_tag(*c) == "subtitle")
        .map(|c| collapse_ws(&inline_plain(c)))
        .filter(|s| !s.is_empty())
        .collect();
    if parts.is_empty() {
        collapse_ws(&inline_plain(title))
    } else {
        parts.join(" ")
    }
}

fn count_content_p(node: Node<'_, '_>) -> usize {
    let mut total = 0usize;
    for child in element_children(node) {
        let tag = node_tag(child);
        if tag == "title" {
            continue;
        }
        if tag == "p" {
            total += 1;
        } else {
            total += count_content_p(child);
        }
    }
    total
}

struct Renderer {
    errors: Vec<String>,
    images: usize,
}

impl Renderer {
    fn render_p(&mut self, node: Node<'_, '_>, ctx: &mut InlineCtx) -> (String, String) {
        let md = normalize_inline(&inline_md(node, ctx));
        let plain = collapse_ws(&inline_plain(node));
        (md, plain)
    }

    fn render_epigraph(&mut self, node: Node<'_, '_>, ctx: &mut InlineCtx, blocks: &mut Vec<Block>) -> String {
        let mut lines = Vec::new();
        for child in element_children(node) {
            match node_tag(child) {
                "p" => {
                    let (md, plain) = self.render_p(child, ctx);
                    if !md.is_empty() {
                        lines.push(format!("> {md}"));
                        blocks.push(Block {
                            kind: "epigraph",
                            plain,
                            margin_note: None,
                            note_id: None,
                        });
                    }
                }
                "text-author" => {
                    let text = collapse_ws(&inline_md(child, ctx));
                    if !text.is_empty() {
                        lines.push(format!("> {text}"));
                    }
                }
                "empty-line" => {}
                _ => {
                    let text = collapse_ws(&inline_md(child, ctx));
                    if !text.is_empty() {
                        lines.push(format!("> {text}"));
                    }
                }
            }
        }
        lines.join("\n")
    }

    fn render_poem(&mut self, node: Node<'_, '_>, ctx: &mut InlineCtx, blocks: &mut Vec<Block>) -> String {
        let mut out_lines = Vec::new();
        for child in element_children(node) {
            match node_tag(child) {
                "stanza" => {
                    let mut lines = Vec::new();
                    let mut plain_lines = Vec::new();
                    for v in element_children(child) {
                        if node_tag(v) == "v" {
                            let text = collapse_ws(&inline_md(v, ctx));
                            if !text.is_empty() {
                                lines.push(format!("> {text}"));
                                plain_lines.push(collapse_ws(&inline_plain(v)));
                            }
                        } else if node_tag(v) == "title" {
                            let text = collapse_ws(&inline_plain(v));
                            if !text.is_empty() {
                                lines.push(format!("> *{text}*"));
                            }
                        }
                    }
                    if !lines.is_empty() {
                        let md = lines.join("\n");
                        out_lines.push(md.clone());
                        blocks.push(Block {
                            kind: "poem",
                            plain: plain_lines.join("\n"),
                            margin_note: None,
                            note_id: None,
                        });
                    }
                }
                "title" => {
                    let text = collapse_ws(&inline_md(child, ctx));
                    if !text.is_empty() {
                        out_lines.push(format!("> *{text}*"));
                    }
                }
                "text-author" => {
                    let text = collapse_ws(&inline_md(child, ctx));
                    if !text.is_empty() {
                        out_lines.push(format!("> {text}"));
                    }
                }
                _ => {}
            }
        }
        out_lines.join("\n\n")
    }

    fn render_section_body(
        &mut self,
        node: Node<'_, '_>,
        level: usize,
        ctx: &mut InlineCtx,
        blocks: &mut Vec<Block>,
        out: &mut Vec<String>,
    ) {
        let mut pending_margin: Option<String> = None;
        for child in element_children(node) {
            match node_tag(child) {
                "title" => {}
                "subtitle" => {
                    if let Some(prev) = pending_margin.take() {
                        out.push(format!("**{prev}**"));
                    }
                    let text = collapse_ws(&inline_plain(child));
                    if !text.is_empty() {
                        pending_margin = Some(text);
                    }
                }
                "p" => {
                    let (md, plain) = self.render_p(child, ctx);
                    if md.is_empty() {
                        continue;
                    }
                    let margin = pending_margin.take();
                    let rendered = match &margin {
                        Some(m) => format!("**{m}** {md}"),
                        None => md,
                    };
                    out.push(rendered.clone());
                    blocks.push(Block {
                        kind: "paragraph",
                        plain,
                        margin_note: margin,
                        note_id: None,
                    });
                }
                "epigraph" => {
                    if let Some(prev) = pending_margin.take() {
                        out.push(format!("**{prev}**"));
                    }
                    let md = self.render_epigraph(child, ctx, blocks);
                    if !md.is_empty() {
                        out.push(md);
                    }
                }
                "poem" => {
                    if let Some(prev) = pending_margin.take() {
                        out.push(format!("**{prev}**"));
                    }
                    let md = self.render_poem(child, ctx, blocks);
                    if !md.is_empty() {
                        out.push(md);
                    }
                }
                "section" => {
                    if let Some(prev) = pending_margin.take() {
                        out.push(format!("**{prev}**"));
                    }
                    if let Some(title) = element_children(child).find(|c| node_tag(*c) == "title") {
                        let text = title_text(title);
                        if !text.is_empty() {
                            let hashes = "#".repeat(level.min(6));
                            out.push(format!("{hashes} {text}"));
                        }
                    }
                    self.render_section_body(child, level + 1, ctx, blocks, out);
                }
                "empty-line" => {}
                "image" => {
                    self.images += 1;
                }
                "table" => {
                    let text = collapse_ws(&inline_plain(child));
                    if !text.is_empty() {
                        self.errors.push(format!("暂不支持 table 元素：{text}"));
                    }
                }
                other => {
                    // 未知块级元素：若含非空文本则拒绝，避免静默丢字。
                    let text = collapse_ws(&inline_plain(child));
                    if !text.is_empty() {
                        self.errors.push(format!("未支持的块级元素 <{other}>：{text}"));
                    }
                }
            }
        }
        if let Some(prev) = pending_margin.take() {
            out.push(format!("**{prev}**"));
        }
    }
}

fn chapter_number_from_title(title: &str) -> Option<u32> {
    let trimmed = title.trim_start();
    let digits: String = trimmed.chars().take_while(char::is_ascii_digit).collect();
    if digits.is_empty() {
        return None;
    }
    let rest = trimmed[digits.len()..].trim_start();
    if rest.starts_with('.') {
        digits.parse().ok()
    } else {
        None
    }
}

struct ChapterFound<'a> {
    number: u32,
    section: Node<'a, 'a>,
    title: String,
}

struct BookDoc<'a> {
    chapters: Vec<ChapterFound<'a>>,
    foreword: Option<(Node<'a, 'a>, Option<String>)>,
}

fn split_notes<'a>(root: Node<'a, 'a>) -> BTreeMap<String, Vec<Node<'a, 'a>>> {
    let mut notes = BTreeMap::new();
    for body in element_children(root).filter(|c| node_tag(*c) == "body") {
        if body.attribute("name") == Some("notes") {
            for sec in element_children(body).filter(|c| node_tag(*c) == "section") {
                if let Some(id) = sec.attribute("id") {
                    let ps: Vec<Node<'a, 'a>> = element_children(sec).filter(|c| node_tag(*c) == "p").collect();
                    notes.insert(id.to_string(), ps);
                }
            }
        }
    }
    notes
}

fn find_chapters<'a>(root: Node<'a, 'a>) -> Result<BookDoc<'a>, String> {
    let main = element_children(root)
        .find(|c| node_tag(*c) == "body" && c.attribute("name").is_none())
        .ok_or_else(|| "缺少主 body".to_string())?;
    let mut chapters = Vec::new();
    let mut foreword = None;
    let mut order = Vec::new();

    fn visit<'a>(
        node: Node<'a, 'a>,
        chapters: &mut Vec<ChapterFound<'a>>,
        foreword: &mut Option<(Node<'a, 'a>, Option<String>)>,
        order: &mut Vec<u32>,
    ) {
        for sec in element_children(node).filter(|c| node_tag(*c) == "section") {
            let title = element_children(sec)
                .find(|c| node_tag(*c) == "title")
                .map(title_text)
                .unwrap_or_default();
            if let Some(number) = chapter_number_from_title(&title) {
                chapters.push(ChapterFound {
                    number,
                    section: sec,
                    title: title.clone(),
                });
                order.push(number);
            } else if title.to_uppercase().contains("ПРЕДИСЛОВИЕ") {
                if foreword.is_none() {
                    *foreword = Some((sec, Some(title.clone())));
                }
                order.push(0);
            } else {
                visit(sec, chapters, foreword, order);
            }
        }
    }

    visit(main, &mut chapters, &mut foreword, &mut order);
    Ok(BookDoc { chapters, foreword })
}

fn join_parts(parts: &[String]) -> String {
    let mut out = String::new();
    for (i, part) in parts.iter().enumerate() {
        if i > 0 {
            let prev = parts[i - 1].trim_end();
            let prev_last = prev.lines().last().unwrap_or("");
            if part.starts_with('>') && prev_last.starts_with('>') {
                out.push_str("\n>\n");
            } else {
                out.push_str("\n\n");
            }
        }
        out.push_str(part);
    }
    out
}

/// 章文件在卷内的相对路径（含子目录；ADR-0161）。
fn chapter_rel_path(spec: &ChapterSpec) -> String {
    if spec.dir.is_empty() {
        spec.file.clone()
    } else {
        format!("{}/{}", spec.dir, spec.file)
    }
}

/// 章文件相对仓库根的完整路径。
fn chapter_path(volume_dir: &str, spec: &ChapterSpec) -> String {
    format!("{volume_dir}/{}", chapter_rel_path(spec))
}

impl BookSpec {
    /// 前言文件在卷内的相对路径。
    ///
    /// 前言属**本编目录**，不属任何章目录：取首个带子目录的章，用其 `dir` 去掉末段
    /// 得到「编目录」，再拼 `foreword_file`。示例：章
    /// `dir=Book_I_The_Roman_Empire/02_Plinys_Natural_History`
    /// → 前言落 `Book_I_The_Roman_Empire/00_Foreword.md`。
    ///
    /// 修正前此处直接返回 `format!("{}/{}", first.dir, self.foreword_file)`，把前言落进
    /// **章目录**；ADR-0168 曾据此误删该错路径文件而未修生成器，`fb2 render --check` 因此长期红。
    fn foreword_path(&self) -> String {
        match self.chapters.iter().find(|c| !c.dir.is_empty()) {
            Some(first) => {
                let book_dir = first
                    .dir
                    .rsplit_once('/')
                    .map_or(first.dir.as_str(), |(parent, _)| parent);
                format!("{book_dir}/{}", self.foreword_file)
            }
            None => self.foreword_file.clone(),
        }
    }
}

fn render_book(spec: &BookSpec, text: &str, volume_dir: &str) -> Result<BookRendered, String> {
    let doc = Document::parse(text).map_err(|e| format!("FB2 解析失败: {e}"))?;
    let root = doc.root_element();
    if node_tag(root) != "FictionBook" || root.tag_name().namespace() != Some(FB2_NS) {
        return Err("根元素须为 FictionBook 且位于 FB2 命名空间".to_string());
    }
    let notes = split_notes(root);
    let found = find_chapters(root)?;
    let mut errors = Vec::new();
    let mut rendered_files = Vec::new();

    // 章节号与登记核对。
    let expected: BTreeSet<u32> = spec.chapters.iter().map(|c| c.chapter).collect();
    let discovered: BTreeSet<u32> = found.chapters.iter().map(|c| c.number).collect();
    if expected != discovered {
        return Err(format!(
            "book {} 章节号与登记不一致：登记 {:?}，FB2 {:?}",
            spec.book, expected, discovered
        ));
    }

    // 逐章渲染。
    let mut by_number: BTreeMap<u32, &ChapterFound<'_>> = BTreeMap::new();
    for ch in &found.chapters {
        if by_number.insert(ch.number, ch).is_some() {
            errors.push(format!("第 {} 章在 FB2 中重复出现（章节号须唯一）", ch.number));
        }
    }
    for spec_ch in &spec.chapters {
        let ch = by_number
            .get(&spec_ch.chapter)
            .ok_or_else(|| format!("缺少第 {} 章", spec_ch.chapter))?;
        let mut ctx = InlineCtx { refs: Vec::new() };
        let mut blocks = Vec::new();
        let mut parts = vec![format!("# {}", ch.title)];
        let mut renderer = Renderer {
            errors: Vec::new(),
            images: 0,
        };
        renderer.render_section_body(ch.section, 2, &mut ctx, &mut blocks, &mut parts);
        errors.extend(renderer.errors);
        let source_p = count_content_p(ch.section);
        let rendered_p = blocks
            .iter()
            .filter(|b| b.kind == "paragraph" || b.kind == "epigraph")
            .count();
        if source_p != rendered_p {
            errors.push(format!(
                "第 {} 章段落计数不守恒：FB2 {source_p}，渲染 {rendered_p}",
                spec_ch.chapter
            ));
        }
        append_notes(&mut parts, &mut blocks, &ctx.refs, &notes, &mut errors);
        let content = join_parts(&parts) + "\n";
        rendered_files.push(RenderedFile {
            path: chapter_path(volume_dir, spec_ch),
            chapter: spec_ch.chapter,
            content,
            blocks,
        });
    }

    // 前置页（Foreword）：紧随登记的 foreword_file；无 foreword 则报错。
    let (fw_node, fw_title) = found
        .foreword
        .ok_or_else(|| format!("book {} 未找到 ПРЕДИСЛОВИЕ", spec.book))?;
    let mut ctx = InlineCtx { refs: Vec::new() };
    let mut blocks = Vec::new();
    let mut parts = vec![format!("# {}", fw_title.as_deref().unwrap_or(&spec.foreword_label))];
    let mut renderer = Renderer {
        errors: Vec::new(),
        images: 0,
    };
    renderer.render_section_body(fw_node, 2, &mut ctx, &mut blocks, &mut parts);
    errors.extend(renderer.errors);
    let source_p = count_content_p(fw_node);
    let rendered_p = blocks
        .iter()
        .filter(|b| b.kind == "paragraph" || b.kind == "epigraph")
        .count();
    if source_p != rendered_p {
        errors.push(format!(
            "book {} 前言段落计数不守恒：FB2 {source_p}，渲染 {rendered_p}",
            spec.book
        ));
    }
    append_notes(&mut parts, &mut blocks, &ctx.refs, &notes, &mut errors);
    let fw_content = join_parts(&parts) + "\n";
    rendered_files.push(RenderedFile {
        path: format!("{}/{}", volume_dir, spec.foreword_path()),
        chapter: 0,
        content: fw_content,
        blocks,
    });

    if !errors.is_empty() {
        return Err(format!("book {} 渲染错误：{}", spec.book, errors.join("；")));
    }

    Ok(BookRendered {
        book: spec.book,
        files: rendered_files,
    })
}

fn append_notes(
    parts: &mut Vec<String>,
    blocks: &mut Vec<Block>,
    refs: &[String],
    notes: &BTreeMap<String, Vec<Node<'_, '_>>>,
    errors: &mut Vec<String>,
) {
    if refs.is_empty() {
        return;
    }
    let mut defs = Vec::new();
    let mut visited: BTreeSet<String> = BTreeSet::new();
    collect_note_defs(refs, notes, errors, &mut visited, &mut defs, blocks);
    if !defs.is_empty() {
        parts.push(defs.join("\n\n"));
    }
}

fn collect_note_defs(
    refs: &[String],
    notes: &BTreeMap<String, Vec<Node<'_, '_>>>,
    errors: &mut Vec<String>,
    visited: &mut BTreeSet<String>,
    defs: &mut Vec<String>,
    blocks: &mut Vec<Block>,
) {
    for id in refs {
        if !visited.insert(id.clone()) {
            continue;
        }
        let Some(paras) = notes.get(id) else {
            errors.push(format!(
                "正文引用的脚注 {id} 在 <notes> 中无定义（契约 ru-fb2.md §3 要求渲染失败）"
            ));
            continue;
        };
        let mut ctx = InlineCtx { refs: Vec::new() };
        let mut rendered = Vec::new();
        for p in paras {
            let md = normalize_inline(&inline_md(*p, &mut ctx));
            let plain = collapse_ws(&inline_plain(*p));
            rendered.push((md, plain.clone()));
            blocks.push(Block {
                kind: "note",
                plain,
                margin_note: None,
                note_id: Some(id.clone()),
            });
        }
        if rendered.is_empty() {
            errors.push(format!("脚注 {id} 的 <notes> 条目无正文段落"));
            continue;
        }
        let mut def = format!("[^{id}]: {}", rendered[0].0);
        for (md, _) in rendered.iter().skip(1) {
            def.push_str("\n\n    ");
            def.push_str(md);
        }
        defs.push(def);
        let nested = std::mem::take(&mut ctx.refs);
        if !nested.is_empty() {
            collect_note_defs(&nested, notes, errors, visited, defs, blocks);
        }
    }
}

fn md_table(headers: &[&str], rows: &[Vec<String>]) -> String {
    fn width(s: &str) -> usize {
        s.chars()
            .map(|ch| {
                let u = ch as u32;
                if (0x1100..=0x115F).contains(&u)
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
            })
            .sum()
    }
    fn cell(text: &str) -> String {
        text.replace('|', "\\|").replace(['\n', '\r'], " ")
    }
    let escaped_headers: Vec<String> = headers.iter().map(|h| cell(h)).collect();
    let mut out = String::new();
    out.push_str("| ");
    out.push_str(&escaped_headers.join(" | "));
    out.push_str(" |\n| ");
    let delimiters: Vec<String> = escaped_headers.iter().map(|h| "-".repeat(width(h).max(2))).collect();
    out.push_str(&delimiters.join(" | "));
    out.push_str(" |\n");
    for row in rows {
        out.push_str("| ");
        let cells: Vec<String> = row.iter().map(|c| cell(c)).collect();
        out.push_str(&cells.join(" | "));
        out.push_str(" |\n");
    }
    out
}

fn render_front_matter(reg: &Registry) -> String {
    let mut out = String::new();
    out.push_str(
        "# A History of Magic and Experimental Science, Volume I: During the First Thirteen Centuries of Our Era\n\n",
    );
    out.push_str("> 俄语出版译本（参考对照，非文字基准）\n");
    out.push_str(
        "> 本目录由 `thorndike fb2 render` 自 `baseline/ru-sources.json` 与 `_sources/*.fb2` 生成，禁手改。\n",
    );
    out.push_str(&format!("> 源登记更新日期：{}；俄译本仅覆盖原书卷 I 的 Book I（第 1–12 章）与 Book II（第 13–23 章）；卷 I 第 24–34 章与本项目卷 II–VIII 无俄译文本。\n\n", reg.generated_at));
    let mut headers: Vec<String> = vec!["项目".to_string()];
    for book in &reg.books {
        headers.push(format!("Книга {}", book.book));
    }
    let header_refs: Vec<&str> = headers.iter().map(String::as_str).collect();
    let fields = [
        ("俄文书名", "book_title"),
        ("作者", "author"),
        ("译者", "translator"),
        ("出版者", "publisher"),
        ("出版地", "place"),
        ("出版年", "year"),
        ("ISBN", "isbn"),
        ("映射本项目卷", "volume"),
        ("源文件", "source"),
        ("SHA-256", "sha256"),
        ("字节数", "bytes"),
        ("覆盖章节", "chapters"),
    ];
    let mut rows = Vec::new();
    for (label, key) in fields {
        let mut cells = vec![label.to_string()];
        for book in &reg.books {
            let value = match key {
                "book_title" => book.book_title.clone(),
                "author" => book.author.clone(),
                "translator" => book.translator.clone(),
                "publisher" => book.publisher.clone(),
                "place" => book.place.clone(),
                "year" => book.year.clone(),
                "isbn" => {
                    if book.isbn.is_empty() {
                        "—".to_string()
                    } else {
                        book.isbn.clone()
                    }
                }
                "volume" => format!("卷 {}", book.volume),
                "source" => format!("`{}`", book.source),
                "sha256" => format!("`{}`", book.sha256),
                "bytes" => book.bytes.to_string(),
                "chapters" => {
                    let first = book.chapters.first().map_or(0, |c| c.chapter);
                    let last = book.chapters.last().map_or(0, |c| c.chapter);
                    format!("第 {first}–{last} 章（{} 章）", book.chapters.len())
                }
                _ => String::new(),
            };
            cells.push(value);
        }
        rows.push(cells);
    }
    out.push_str(&md_table(&header_refs, &rows));
    out.push('\n');
    out.push_str("## 使用说明\n\n");
    out.push_str("* 俄译本仅作翻译阶段的交叉对照参考，不作为文字基准或异文裁定依据（ADR-0146）；文字基准与勘误仍依 `en/` 与 `baseline/errata/`。\n");
    out.push_str("* 段落清单与 1:1 守恒见 `baseline/ru-paragraphs.jsonl`；英俄对齐账见 `baseline/ru-en-alignment.jsonl`（随 `en/` 转写推进补全）。\n");
    out
}

fn build_manifest(books: &[BookRendered]) -> String {
    let mut records = Vec::new();
    for rendered in books {
        for file in &rendered.files {
            let file_sha = sha256_hex(file.content.as_bytes());
            let mut ordinal = 0usize;
            for block in &file.blocks {
                ordinal += 1;
                let para_id = format!("ru-b{}-c{:02}-p{:04}", rendered.book, file.chapter, ordinal);
                let record = json!({
                    "para_id": para_id,
                    "book": rendered.book,
                    "chapter": file.chapter,
                    "file": file.path,
                    "ordinal": ordinal,
                    "kind": block.kind,
                    "margin_note": block.margin_note,
                    "note_id": block.note_id,
                    "text_sha256": sha256_hex(block.plain.as_bytes()),
                    "chars": block.plain.chars().count(),
                    "file_sha256": file_sha,
                });
                records.push(record);
            }
        }
    }
    let mut sortable: Vec<(u32, u32, u64, Value)> = records
        .into_iter()
        .map(|value| {
            let book = value.get("book").and_then(Value::as_u64).unwrap_or(0) as u32;
            let chapter = value.get("chapter").and_then(Value::as_u64).unwrap_or(0) as u32;
            let ordinal = value.get("ordinal").and_then(Value::as_u64).unwrap_or(0);
            (book, chapter, ordinal, value)
        })
        .collect();
    sortable.sort_by_key(|(book, chapter, ordinal, _)| (*book, *chapter, *ordinal));
    let lines: Vec<String> = sortable
        .into_iter()
        .map(|(_, _, _, value)| serde_json::to_string(&value).unwrap_or_else(|_| "{}".to_string()))
        .collect();
    lines.join("\n") + "\n"
}

fn render_all(reg: &Registry, root: &Path) -> Result<(Vec<(String, String)>, String), AppError> {
    let mut rendered_books = Vec::new();
    let mut files: BTreeMap<String, String> = BTreeMap::new();
    for spec in &reg.books {
        let path = resolve(root, Path::new(&spec.source));
        let bytes = fs::read(&path).map_err(|e| AppError::Missing(format!("无法读取 {}: {e}", rel(root, &path))))?;
        if bytes.len() as u64 != spec.bytes {
            return Err(AppError::Data(format!(
                "{} 字节数不符：登记 {}，实际 {}",
                spec.source,
                spec.bytes,
                bytes.len()
            )));
        }
        let digest = sha256_hex(&bytes);
        if digest != spec.sha256 {
            return Err(AppError::Data(format!(
                "{} SHA-256 不符：登记 {}，实际 {}",
                spec.source, spec.sha256, digest
            )));
        }
        let text = String::from_utf8(bytes).map_err(|e| AppError::Data(format!("{} 非 UTF-8: {e}", spec.source)))?;
        let rendered = render_book(spec, &text, &reg.volume_dir).map_err(AppError::Data)?;
        for file in &rendered.files {
            if files.insert(file.path.clone(), file.content.clone()).is_some() {
                return Err(AppError::Data(format!(
                    "生成文件路径重复（会静默覆盖前一份）：{}",
                    file.path
                )));
            }
        }
        rendered_books.push(rendered);
    }
    let front_path = format!("{}/{}", reg.volume_dir, reg.front_matter_file);
    if files.insert(front_path.clone(), render_front_matter(reg)).is_some() {
        return Err(AppError::Data(format!("生成文件路径重复：{front_path}")));
    }
    // `ru/SUMMARY.md` 自 ADR-0161 起由 `baseline/toc.json` 生成（ADR-0167 起改为
    // `thorndike summary build`，1:1 复刻原书目录，含编／节标题／提要／页码尾缀）；本工具不再写 SUMMARY，避免覆盖。
    let manifest = build_manifest(&rendered_books);
    Ok((files.into_iter().collect(), manifest))
}

fn check_single(file: &Path, root: &Path) -> Result<Outcome, AppError> {
    let mut outcome = Outcome::new(json!({
        "file": rel(root, file),
        "chapters": 0,
        "sections": 0,
        "content_paragraphs": 0,
        "notes": 0,
    }));
    let text = read_text(file, &rel(root, file))?;
    let doc = Document::parse(&text).map_err(|e| AppError::Data(format!("FB2 解析失败: {e}")))?;
    let root_el = doc.root_element();
    if node_tag(root_el) != "FictionBook" || root_el.tag_name().namespace() != Some(FB2_NS) {
        outcome.err("E_FB2_ROOT", "根元素须为 FictionBook 且位于 FB2 命名空间");
    }
    let notes = split_notes(root_el);
    let found = find_chapters(root_el);
    match &found {
        Ok(doc) => {
            let content_p: usize = doc.chapters.iter().map(|c| count_content_p(c.section)).sum();
            outcome.data["chapters"] = json!(doc.chapters.len());
            outcome.data["content_paragraphs"] = json!(content_p);
            outcome.data["notes"] = json!(notes.len());
        }
        Err(msg) => outcome.err("E_FB2_STRUCT", msg.clone()),
    }
    Ok(outcome)
}

fn render_cmd(reg_path: &Path, check: bool, root: &Path) -> Result<Outcome, AppError> {
    let reg = load_registry(reg_path, root)?;
    let mut outcome = Outcome::new(json!({
        "registry": rel(root, reg_path),
        "files": 0,
        "paragraphs": 0,
        "written": false,
    }));
    let (files, manifest) = render_all(&reg, root)?;
    outcome.data["files"] = json!(files.len());
    outcome.data["paragraphs"] = json!(manifest.lines().filter(|l| !l.trim().is_empty()).count());
    if check {
        let mut mismatches = Vec::new();
        for (rel_path, content) in &files {
            let path = root.join(rel_path);
            match fs::read_to_string(&path) {
                Ok(existing) if existing == *content => {}
                _ => mismatches.push(rel_path.clone()),
            }
        }
        let manifest_path = root.join(&reg.manifest_file);
        match fs::read_to_string(&manifest_path) {
            Ok(existing) if existing == manifest => {}
            _ => mismatches.push(reg.manifest_file.clone()),
        }
        if mismatches.is_empty() {
            outcome.data["matches"] = json!(true);
        } else {
            outcome.data["matches"] = json!(false);
            outcome.data["mismatches"] = json!(mismatches);
            outcome.err(
                "E_FB2_DRIFT",
                format!("{} 个生成文件与渲染结果不一致", mismatches.len()),
            );
        }
        return Ok(outcome);
    }
    for (rel_path, content) in &files {
        let path = root.join(rel_path);
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)
                .map_err(|e| AppError::Data(format!("创建目录失败 {}: {e}", rel(root, parent))))?;
        }
        crate::util::write_atomic(&path, content.as_bytes())
            .map_err(|e| AppError::Data(format!("写 {} 失败: {e}", rel_path)))?;
    }
    let manifest_path = root.join(&reg.manifest_file);
    if let Some(parent) = manifest_path.parent() {
        fs::create_dir_all(parent).map_err(|e| AppError::Data(format!("创建目录失败 {}: {e}", rel(root, parent))))?;
    }
    crate::util::write_atomic(&manifest_path, manifest.as_bytes())
        .map_err(|e| AppError::Data(format!("写 {} 失败: {e}", reg.manifest_file)))?;
    outcome.data["written"] = json!(true);
    Ok(outcome)
}

/// 按子命令分派。
pub fn run(what: &Fb2What, root: &Path) -> Result<Outcome, AppError> {
    match what {
        Fb2What::Check { file } => {
            let path = resolve(root, file);
            check_single(&path, root)
        }
        Fb2What::Render { registry, check } => {
            let reg_path = resolve(root, registry.as_deref().unwrap_or_else(|| Path::new(REGISTRY_PATH)));
            // `--check` 且**显式登记未提供**时，登记缺失视为「本项目无俄译对照」→ 跳过而非报错。
            // 理由：`check all`／`check repo` 要能跑在无俄译的最小夹具与裁剪环境里；
            // 但如果用户显式给了 `--registry`，缺文件仍是错误（E_INPUT）。
            if *check && registry.is_none() && !reg_path.exists() {
                let mut outcome = Outcome::new(json!({
                    "registry": REGISTRY_PATH,
                    "skipped": true,
                    "reason": "未登记俄语译本，跳过 FB2 生成物比对",
                }));
                outcome.data["written"] = json!(false);
                return Ok(outcome);
            }
            // ADR-0173：注册表在位但本地源 FB2 不在位（CI 无 `_sources/1.fb2`／`2.fb2`，
            // 且按权利口径不入库）时，显式跳过并告警，而非以 E_INPUT 让 check repo／CI 变红。
            // 源在位时仍由 render_cmd 做完整字节数／SHA-256／渲染比对；显式 --registry 不受此豁免。
            if *check && registry.is_none() {
                let reg = load_registry(&reg_path, root)?;
                let missing: Vec<String> = reg
                    .books
                    .iter()
                    .map(|b| b.source.as_str())
                    .filter(|s| !resolve(root, Path::new(s)).is_file())
                    .map(ToString::to_string)
                    .collect();
                if !missing.is_empty() {
                    let mut outcome = Outcome::new(json!({
                        "registry": rel(root, &reg_path),
                        "skipped": true,
                        "reason": "本地源 FB2 缺失，跳过 FB2 生成物比对",
                        "missing_sources": missing,
                    }));
                    outcome.data["written"] = json!(false);
                    outcome.warn(
                        "W_FB2_SOURCE_MISSING",
                        "登记源 FB2 不在本地；跳过 FB2 生成物比对（本地 _sources/ 在位时执行完整比对）",
                    );
                    return Ok(outcome);
                }
            }
            render_cmd(&reg_path, *check, root)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn chapter_spec(chapter: u32, dir: &str, file: &str) -> ChapterSpec {
        ChapterSpec {
            chapter,
            file: file.to_string(),
            dir: dir.to_string(),
        }
    }

    fn book_spec(chapters: Vec<ChapterSpec>) -> BookSpec {
        BookSpec {
            book: 1,
            volume: 1,
            source: String::new(),
            sha256: String::new(),
            bytes: 0,
            author: String::new(),
            book_title: String::new(),
            translator: String::new(),
            publisher: String::new(),
            place: String::new(),
            year: String::new(),
            isbn: String::new(),
            foreword_file: "00_Foreword.md".to_string(),
            foreword_label: String::new(),
            chapters,
        }
    }

    /// 回归（ADR-0168 误删事故）：前言必须落**编目录**，不得落章子目录。
    /// 原实现返回 `Book_I_The_Roman_Empire/02_Plinys_Natural_History/00_Foreword.md`。
    #[test]
    fn foreword_goes_to_book_dir_not_chapter_subdir() {
        let spec = book_spec(vec![
            chapter_spec(1, "", "01_Introduction.md"),
            chapter_spec(
                2,
                "Book_I_The_Roman_Empire/02_Plinys_Natural_History",
                "00_Plinys_Natural_History.md",
            ),
            chapter_spec(3, "Book_I_The_Roman_Empire", "03_Seneca.md"),
        ]);
        assert_eq!(spec.foreword_path(), "Book_I_The_Roman_Empire/00_Foreword.md");
    }

    /// 章目录只有一层时，前言落该层。
    #[test]
    fn foreword_goes_to_single_level_dir() {
        let spec = book_spec(vec![chapter_spec(
            13,
            "Book_II_Early_Christian_Thought",
            "13_The_Book_of_Enoch.md",
        )]);
        assert_eq!(spec.foreword_path(), "Book_II_Early_Christian_Thought/00_Foreword.md");
    }

    /// 全部章都在卷根时，前言落卷根（不臆造编目录）。
    #[test]
    fn foreword_falls_back_to_volume_root() {
        let spec = book_spec(vec![chapter_spec(1, "", "01_Introduction.md")]);
        assert_eq!(spec.foreword_path(), "00_Foreword.md");
    }

    fn sample_fb2() -> String {
        r##"<?xml version="1.0" encoding="UTF-8"?>
<FictionBook xmlns="http://www.gribuser.ru/xml/fictionbook/2.0" xmlns:l="http://www.w3.org/1999/xlink">
  <description>
    <title-info>
      <book-title>Test Book</book-title>
      <lang>ru</lang>
    </title-info>
    <publish-info><publisher>Pub</publisher><city>City</city><year>2018</year><isbn>123</isbn></publish-info>
  </description>
  <body>
    <title><p>Test Book</p></title>
    <section>
      <title><p>ПРЕДИСЛОВИЕ</p></title>
      <p>Предисловие.</p>
    </section>
    <section>
      <title><p>1. ВВЕДЕНИЕ</p></title>
      <epigraph><p>«Цитата»</p><text-author>Автор</text-author></epigraph>
      <subtitle><emphasis>Цель</emphasis></subtitle>
      <p>Первый абзац с <emphasis>курсивом</emphasis> и сноской<a type="note" l:href="#n_1">[1]</a>.</p>
      <p>Второй абзац.</p>
      <section>
        <title><p>Подраздел</p></title>
        <p>Третий абзац.</p>
      </section>
    </section>
  </body>
  <body name="notes">
    <section id="n_1">
      <title><p>1</p></title>
      <p>Текст сноски.</p>
    </section>
  </body>
</FictionBook>
"##
        .to_string()
    }

    fn temp_root(tag: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("thorndike-fb2-{tag}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(dir.join("_sources")).unwrap();
        fs::create_dir_all(dir.join("baseline")).unwrap();
        dir
    }

    #[test]
    fn parses_inline_and_counts() {
        let text = sample_fb2();
        let doc = Document::parse(&text).unwrap();
        let found = find_chapters(doc.root_element()).unwrap();
        assert_eq!(found.chapters.len(), 1);
        assert_eq!(found.chapters[0].number, 1);
        assert_eq!(count_content_p(found.chapters[0].section), 4);
        assert!(found.foreword.is_some());
    }

    #[test]
    fn collapses_whitespace_and_wraps_inline() {
        assert_eq!(collapse_ws("  a \n\u{00a0} b  "), "a b");
        let text = sample_fb2();
        let doc = Document::parse(&text).unwrap();
        let found = find_chapters(doc.root_element()).unwrap();
        let sec = found.chapters[0].section;
        let p = element_children(sec).find(|c| node_tag(*c) == "p").unwrap();
        let mut ctx = InlineCtx { refs: Vec::new() };
        let md = normalize_inline(&inline_md(p, &mut ctx));
        assert!(md.contains("*курсивом*"));
        assert!(md.contains("[^n_1]"));
        assert_eq!(ctx.refs, vec!["n_1".to_string()]);
    }

    #[test]
    fn renders_book_with_manifest_and_notes() {
        let text = sample_fb2();
        let spec = BookSpec {
            book: 1,
            volume: 1,
            source: "_sources/1.fb2".to_string(),
            sha256: sha256_hex(text.as_bytes()),
            bytes: text.len() as u64,
            author: "A".to_string(),
            book_title: "T".to_string(),
            translator: "Tr".to_string(),
            publisher: "P".to_string(),
            place: "M".to_string(),
            year: "2018".to_string(),
            isbn: String::new(),
            foreword_file: "Book_I_Foreword.md".to_string(),
            foreword_label: "ПРЕДИСЛОВИЕ".to_string(),
            chapters: vec![ChapterSpec {
                chapter: 1,
                file: "01_Introduction.md".to_string(),
                dir: String::new(),
            }],
        };
        let rendered = render_book(&spec, &text, "ru/Vol").unwrap();
        assert_eq!(rendered.files.len(), 2);
        let ch = rendered.files.iter().find(|f| f.chapter == 1).unwrap();
        assert!(ch.content.contains("# 1. ВВЕДЕНИЕ"));
        assert!(ch.content.contains("## Подраздел"));
        assert!(ch.content.contains("**Цель** Первый абзац"));
        assert!(ch.content.contains("[^n_1]: Текст сноски."));
        assert!(ch.content.contains("> «Цитата»"));
        let note_blocks = ch.blocks.iter().filter(|b| b.kind == "note").count();
        assert_eq!(note_blocks, 1);
    }

    #[test]
    fn render_command_writes_and_checks_drift() {
        let root = temp_root("render");
        let text = sample_fb2();
        fs::write(root.join("_sources/1.fb2"), &text).unwrap();
        let reg = json!({
            "schema": "thorndike-ru-sources/v1",
            "generated_at": "2026-12-22",
            "output_dir": "ru",
            "volume_dir": "ru/Volume_I_Test",
            "front_matter_file": "00_Front_Matter.md",
            "summary_file": "ru/SUMMARY.md",
            "manifest_file": "baseline/ru-paragraphs.jsonl",
            "books": [{
                "book": 1,
                "volume": 1,
                "source": "_sources/1.fb2",
                "sha256": sha256_hex(text.as_bytes()),
                "bytes": text.len(),
                "author": "A",
                "book_title": "T",
                "translator": "Tr",
                "publisher": "P",
                "place": "M",
                "year": "2018",
                "isbn": "",
                "foreword_file": "Book_I_Foreword.md",
                "foreword_label": "ПРЕДИСЛОВИЕ",
                "chapters": [{"chapter": 1, "file": "01_Introduction.md", "title_en": "Introduction"}]
            }]
        });
        fs::write(root.join("baseline/ru-sources.json"), reg.to_string()).unwrap();
        let out = run(
            &Fb2What::Render {
                registry: None,
                check: false,
            },
            &root,
        )
        .unwrap();
        assert!(out.is_ok(), "{:?}", out.errors);
        let checked = run(
            &Fb2What::Render {
                registry: None,
                check: true,
            },
            &root,
        )
        .unwrap();
        assert!(checked.is_ok(), "{:?}", checked.errors);
        fs::write(root.join("ru/Volume_I_Test/01_Introduction.md"), "tampered").unwrap();
        let drift = run(
            &Fb2What::Render {
                registry: None,
                check: true,
            },
            &root,
        )
        .unwrap();
        assert!(drift.errors.iter().any(|e| e.code == "E_FB2_DRIFT"));
        let single = run(
            &Fb2What::Check {
                file: PathBuf::from("_sources/1.fb2"),
            },
            &root,
        )
        .unwrap();
        assert!(single.is_ok(), "{:?}", single.errors);
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn render_check_skips_when_source_missing_without_writing() {
        let root = temp_root("missing-source");
        let text = sample_fb2();
        let reg = json!({
            "schema": "thorndike-ru-sources/v1",
            "generated_at": "2026-12-22",
            "output_dir": "ru",
            "volume_dir": "ru/Volume_I_Test",
            "front_matter_file": "00_Front_Matter.md",
            "summary_file": "ru/SUMMARY.md",
            "manifest_file": "baseline/ru-paragraphs.jsonl",
            "books": [{
                "book": 1,
                "volume": 1,
                "source": "_sources/1.fb2",
                "sha256": sha256_hex(text.as_bytes()),
                "bytes": text.len(),
                "author": "A",
                "book_title": "T",
                "translator": "Tr",
                "publisher": "P",
                "place": "M",
                "year": "2018",
                "isbn": "",
                "foreword_file": "Book_I_Foreword.md",
                "foreword_label": "ПРЕДИСЛОВИЕ",
                "chapters": [{"chapter": 1, "file": "01_Introduction.md", "title_en": "Introduction"}]
            }]
        });
        fs::write(root.join("baseline/ru-sources.json"), reg.to_string()).unwrap();
        let skipped = run(
            &Fb2What::Render {
                registry: None,
                check: true,
            },
            &root,
        )
        .unwrap();
        assert!(skipped.is_ok(), "{:?}", skipped.errors);
        assert_eq!(skipped.data["skipped"], true);
        assert_eq!(skipped.data["written"], false);
        assert_eq!(skipped.data["missing_sources"][0], "_sources/1.fb2");
        assert!(skipped.warnings.iter().any(|w| w.code == "W_FB2_SOURCE_MISSING"));
        // 显式 --registry 不受缺源豁免：仍为 E_INPUT
        let explicit = run(
            &Fb2What::Render {
                registry: Some(PathBuf::from("baseline/ru-sources.json")),
                check: true,
            },
            &root,
        );
        assert!(matches!(explicit, Err(crate::outcome::AppError::Missing(_))));
        // 源补回后恢复完整比对
        fs::write(root.join("_sources/1.fb2"), &text).unwrap();
        let full = run(
            &Fb2What::Render {
                registry: None,
                check: false,
            },
            &root,
        )
        .unwrap();
        assert!(full.is_ok(), "{:?}", full.errors);
        let checked = run(
            &Fb2What::Render {
                registry: None,
                check: true,
            },
            &root,
        )
        .unwrap();
        assert!(checked.is_ok(), "{:?}", checked.errors);
        assert_eq!(checked.data["matches"], true);
        assert!(checked.data.get("skipped").is_none());
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn rejects_mismatched_hash() {
        let root = temp_root("hash");
        fs::write(root.join("_sources/1.fb2"), sample_fb2()).unwrap();
        let reg = json!({
            "schema": "thorndike-ru-sources/v1",
            "generated_at": "2026-12-22",
            "output_dir": "ru",
            "volume_dir": "ru/Volume_I_Test",
            "front_matter_file": "00_Front_Matter.md",
            "summary_file": "ru/SUMMARY.md",
            "manifest_file": "baseline/ru-paragraphs.jsonl",
            "books": [{
                "book": 1, "volume": 1, "source": "_sources/1.fb2",
                "sha256": "deadbeef", "bytes": 1,
                "author": "A", "book_title": "T", "translator": "Tr",
                "publisher": "P", "place": "M", "year": "2018", "isbn": "",
                "foreword_file": "Book_I_Foreword.md", "foreword_label": "ПРЕДИСЛОВИЕ",
                "chapters": [{"chapter": 1, "file": "01_Introduction.md", "title_en": "Introduction"}]
            }]
        });
        fs::write(root.join("baseline/ru-sources.json"), reg.to_string()).unwrap();
        let err = run(
            &Fb2What::Render {
                registry: None,
                check: false,
            },
            &root,
        )
        .unwrap_err();
        assert_eq!(err.exit_code(), 3);
    }

    #[test]
    fn chapter_number_rules() {
        assert_eq!(chapter_number_from_title("1. ВВЕДЕНИЕ"), Some(1));
        assert_eq!(chapter_number_from_title("  23. Конец"), Some(23));
        assert_eq!(chapter_number_from_title("ВВЕДЕНИЕ"), None);
        assert_eq!(chapter_number_from_title("1 ВВЕДЕНИЕ"), None);
    }

    #[test]
    fn escape_and_collapse_helpers() {
        assert_eq!(collapse_ws("a\u{00a0}\n  b"), "a b");
        assert_eq!(escape_md_text("a*b_c`d[e]"), "a\\*b\\_c\\`d\\[e\\]");
        assert_eq!(escape_md_text("plain"), "plain");
    }

    #[test]
    fn missing_and_bad_inputs_fail_closed() {
        let root = temp_root("missing");
        let err = run(
            &Fb2What::Check {
                file: PathBuf::from("_sources/none.fb2"),
            },
            &root,
        )
        .unwrap_err();
        assert_eq!(err.exit_code(), 2);
        fs::write(root.join("_sources/bad.fb2"), "<not-fb2/>").unwrap();
        let bad = run(
            &Fb2What::Check {
                file: PathBuf::from("_sources/bad.fb2"),
            },
            &root,
        )
        .unwrap();
        assert!(bad.errors.iter().any(|e| e.code == "E_FB2_ROOT"));
        let err2 = run(
            &Fb2What::Render {
                registry: None,
                check: false,
            },
            &root,
        )
        .unwrap_err();
        assert_eq!(err2.exit_code(), 2, "缺 registry 须 fail-closed");
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn front_matter_and_summary_list_books() {
        let reg = Registry {
            generated_at: "2026-12-22".to_string(),
            volume_dir: "ru/Volume_I_Test".to_string(),
            front_matter_file: "00_Front_Matter.md".to_string(),
            manifest_file: "baseline/ru-paragraphs.jsonl".to_string(),
            books: vec![BookSpec {
                book: 1,
                volume: 1,
                source: "_sources/1.fb2".to_string(),
                sha256: "x".to_string(),
                bytes: 1,
                author: "A".to_string(),
                book_title: "T".to_string(),
                translator: "Tr".to_string(),
                publisher: "P".to_string(),
                place: "M".to_string(),
                year: "2018".to_string(),
                isbn: "123".to_string(),
                foreword_file: "Book_I_Foreword.md".to_string(),
                foreword_label: "ПРЕДИСЛОВИЕ".to_string(),
                chapters: vec![ChapterSpec {
                    chapter: 1,
                    file: "01_Intro.md".to_string(),
                    dir: String::new(),
                }],
            }],
        };
        let front = render_front_matter(&reg);
        assert!(front.contains("First Thirteen Centuries"));
        assert!(front.contains("Книга 1"));
        assert!(front.contains("1.fb2"));
        // ADR-0161／0167：SUMMARY 不再由 fb2 render 生成（改由 `thorndike summary build` 自 toc.json 生成 1:1 目录）。
        let rendered_books = [BookRendered {
            book: 1,
            files: vec![RenderedFile {
                path: "ru/Volume_I_Test/01_Intro.md".to_string(),
                chapter: 1,
                content: "# 1. ВВЕДЕНИЕ\n".to_string(),
                blocks: vec![Block {
                    kind: "paragraph",
                    plain: "Текст.".to_string(),
                    margin_note: None,
                    note_id: None,
                }],
            }],
        }];
        let manifest = build_manifest(&rendered_books);
        assert!(manifest.contains("ru-b1-c01-p0001"));
    }
}
