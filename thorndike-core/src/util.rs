//! 通用工具：路径遍历、哈希、罗马数字与引号判定。

use std::collections::BTreeSet;
use std::fs;
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use serde_json::Value;
use sha2::{Digest, Sha256};

use crate::outcome::AppError;

static TMP_SEQ: AtomicU64 = AtomicU64::new(0);

/// 遍历时跳过的目录名（版本库、构建产物、外部依赖、底本与运行态）。
const SKIP_DIRS: &[&str] = &[".git", "target", "node_modules", "_sources", ".mimosa"];

/// 收集目录下指定扩展名的全部文件（递归、确定性跳过无关目录）。
///
/// 不跟随符号链接：目录项先以 [`fs::symlink_metadata`] 判定，符号链接一律跳过；
/// 递归目录前再以 canonicalize 复核仍在起始目录内并去重，避免链接把遍历
/// 引到仓库外或形成环。
pub fn collect_files(dir: &Path, ext: &str, out: &mut Vec<PathBuf>) {
    let Ok(metadata) = fs::symlink_metadata(dir) else {
        return;
    };
    if !metadata.is_dir() || metadata.file_type().is_symlink() {
        return;
    }
    let Ok(start) = fs::canonicalize(dir) else {
        return;
    };
    let mut visited = BTreeSet::new();
    visited.insert(start.clone());
    collect_dir(dir, ext, out, &start, &mut visited);
}

/// 递归收集实现：保持调用方给定的路径形态，边界判定使用 canonical path。
fn collect_dir(dir: &Path, ext: &str, out: &mut Vec<PathBuf>, start: &Path, visited: &mut BTreeSet<PathBuf>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    let mut entries: Vec<_> = entries.flatten().collect();
    entries.sort_by_key(std::fs::DirEntry::file_name);
    for entry in entries {
        let path = entry.path();
        let name = entry.file_name();
        let name_str = name.to_string_lossy();
        if SKIP_DIRS.contains(&name_str.as_ref()) {
            continue;
        }
        let Ok(metadata) = fs::symlink_metadata(&path) else {
            continue;
        };
        if metadata.file_type().is_symlink() {
            continue;
        }
        if metadata.is_dir() {
            let Ok(canonical) = fs::canonicalize(&path) else {
                continue;
            };
            if canonical.starts_with(start) && visited.insert(canonical) {
                collect_dir(&path, ext, out, start, visited);
            }
        } else if metadata.is_file() && path.extension().and_then(|s| s.to_str()) == Some(ext) {
            out.push(path);
        }
    }
}

/// 返回相对于仓库根目录的斜杠路径（便于跨平台输出稳定）。
#[must_use]
pub fn rel(root: &Path, path: &Path) -> String {
    path.strip_prefix(root)
        .unwrap_or(path)
        .to_string_lossy()
        .replace('\\', "/")
}

/// 读取 UTF-8 文本文件并区分退出码：`NotFound` 映射为输入缺失（2），非 UTF-8、权限或目录读取等映射为数据错误（3）。
pub fn read_text(path: &Path, label: &str) -> Result<String, AppError> {
    fs::read_to_string(path).map_err(|err| {
        if err.kind() == io::ErrorKind::NotFound {
            AppError::Missing(format!("缺少输入文件 {label}: {err}"))
        } else {
            AppError::Data(format!("无法读取文本文件 {label}: {err}"))
        }
    })
}

/// 原子替换写文件：同目录 `create_new` 唯一临时文件 → 写入并 fsync → 读回比对 → rename。
///
/// 不预先删除目标文件，也不跟随目标符号链接写入其指向的文件；失败时尽力清理临时文件并保留原目标。
pub fn write_atomic(out: &Path, bytes: &[u8]) -> io::Result<()> {
    let file_name = out.file_name().and_then(|n| n.to_str()).unwrap_or("output");
    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_nanos());
    let mut attempts = 0u32;
    let (tmp, mut file) = loop {
        let seq = TMP_SEQ.fetch_add(1, Ordering::Relaxed);
        let tmp = out.with_file_name(format!(".{file_name}.tmp-{}-{stamp}-{seq}", std::process::id()));
        match fs::OpenOptions::new().write(true).create_new(true).open(&tmp) {
            Ok(file) => break (tmp, file),
            Err(err) if err.kind() == io::ErrorKind::AlreadyExists && attempts < 16 => {
                attempts += 1;
            }
            Err(err) => return Err(err),
        }
    };
    let mut fail: Option<io::Error> = None;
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
            Ok(_) => fail = Some(io::Error::other("写入自校验失败：临时文件内容不符")),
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

fn normalized_existing_or_parent(path: &Path) -> PathBuf {
    if let Ok(canonical) = fs::canonicalize(path) {
        return canonical;
    }
    if let Some(parent) = path.parent()
        && let Some(name) = path.file_name()
        && let Ok(canonical_parent) = fs::canonicalize(parent)
    {
        return canonical_parent.join(name);
    }
    path.components().collect()
}

/// 判断两个路径是否指向同一文件（先 canonicalize 处理符号链接与 `..`，不存在时按父目录 canonicalize 归一）。
///
/// 用于写盘前拒绝 `--out` 与输入源文件指向同一位置。
#[must_use]
pub fn same_file(a: &Path, b: &Path) -> bool {
    if let (Ok(ca), Ok(cb)) = (fs::canonicalize(a), fs::canonicalize(b)) {
        return ca == cb;
    }
    let na = normalized_existing_or_parent(a);
    let nb = normalized_existing_or_parent(b);
    #[cfg(windows)]
    {
        na.to_string_lossy().eq_ignore_ascii_case(&nb.to_string_lossy())
    }
    #[cfg(not(windows))]
    {
        na == nb
    }
}

/// 读取 JSON 对象中的字符串字段（缺失或非字符串时为空串）。
#[must_use]
pub fn json_str(value: &Value, key: &str) -> String {
    value.get(key).and_then(Value::as_str).unwrap_or_default().to_string()
}

/// 读取 JSON 对象中的无符号整数字段（缺失或类型不符时为 0）。
#[must_use]
pub fn json_u64(value: &Value, key: &str) -> u64 {
    value.get(key).and_then(Value::as_u64).unwrap_or_default()
}

/// 流式计算文件 SHA-256 与字节数。
pub fn sha256_file(path: &Path) -> std::io::Result<(String, u64)> {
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
        use std::fmt::Write as _;
        let _ = write!(hex, "{b:02x}");
    }
    Ok((hex, total))
}

/// 计算内存字节的 SHA-256 与字节数。
#[must_use]
pub fn sha256_bytes(bytes: &[u8]) -> (String, u64) {
    let mut hasher = Sha256::new();
    hasher.update(bytes);
    let digest = hasher.finalize();
    let mut hex = String::with_capacity(digest.len() * 2);
    for b in digest {
        use std::fmt::Write as _;
        let _ = write!(hex, "{b:02x}");
    }
    (hex, bytes.len() as u64)
}

/// 罗马数字转整数（仅接受小写/大写 `i v x l c d m`，溢出返回 `None`）。
#[must_use]
pub fn roman_to_int(value: &str) -> Option<u32> {
    let mut total = 0u32;
    let mut prev = 0u32;
    for ch in value.chars().rev() {
        let current = match ch.to_ascii_lowercase() {
            'i' => 1,
            'v' => 5,
            'x' => 10,
            'l' => 50,
            'c' => 100,
            'd' => 500,
            'm' => 1000,
            _ => return None,
        };
        if current < prev {
            total = total.checked_sub(current)?;
        } else {
            total = total.checked_add(current)?;
            prev = current;
        }
    }
    Some(total)
}

/// 判断页标签是阿拉伯数字还是罗马数字，并给出可比较的数值。
#[must_use]
pub fn page_label_kind(label: &str) -> (bool, Option<u32>) {
    if let Ok(num) = label.parse::<u32>() {
        (true, Some(num))
    } else {
        (false, roman_to_int(label))
    }
}

/// 是否为构成单词的字符（用于撇号与引号区分）。
#[must_use]
pub fn is_word_char(ch: char) -> bool {
    ch.is_alphanumeric() && (ch as u32) < 0x3000
}

/// 判断给定位置的 `'`/`’` 是否为词内撇号（如 `l’Afrique`、`Thorndike’s`）。
#[must_use]
pub fn is_apostrophe(chars: &[char], i: usize) -> bool {
    if i == 0 || i + 1 >= chars.len() {
        return false;
    }
    is_word_char(chars[i - 1]) && is_word_char(chars[i + 1])
}

/// 统计指定引号标记数量，忽略词内撇号。
#[must_use]
pub fn count_quote_marks(text: &str, mark: char) -> usize {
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

/// 按规范化页标签排序（数字优先，其后罗马数字）。
pub fn sort_page_labels(labels: &BTreeSet<String>) -> Vec<String> {
    let mut v: Vec<String> = labels.iter().cloned().collect();
    v.sort_by_key(|label| match page_label_kind(label) {
        (true, Some(n)) => (0u8, n),
        (false, Some(n)) => (1u8, n),
        _ => (2u8, 0),
    });
    v
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    fn temp_dir(tag: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("thorndike-util-{tag}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn collect_files_recurses_and_skips_excluded_dirs() {
        let dir = temp_dir("collect");
        fs::create_dir_all(dir.join("sub/deep")).unwrap();
        fs::create_dir_all(dir.join(".git")).unwrap();
        fs::create_dir_all(dir.join("target")).unwrap();
        for (path, content) in [
            ("a.md", "a"),
            ("b.txt", "b"),
            ("sub/c.md", "c"),
            ("sub/deep/d.md", "d"),
            (".git/e.md", "e"),
            ("target/f.md", "f"),
        ] {
            fs::write(dir.join(path), content).unwrap();
        }
        let mut files = Vec::new();
        collect_files(&dir, "md", &mut files);
        let rels: Vec<String> = files
            .iter()
            .map(|path| path.strip_prefix(&dir).unwrap().to_string_lossy().replace('\\', "/"))
            .collect();
        assert_eq!(rels, ["a.md", "sub/c.md", "sub/deep/d.md"]);
        let _ = fs::remove_dir_all(&dir);
    }

    #[cfg(unix)]
    #[test]
    fn collect_files_skips_symlinked_files_dirs_and_loops() {
        use std::os::unix::fs::symlink;
        let root = temp_dir("symlink");
        let outside = temp_dir("symlink-outside");
        fs::write(root.join("real.md"), "").unwrap();
        fs::write(outside.join("outside.md"), "").unwrap();
        symlink(outside.join("outside.md"), root.join("file-link.md")).unwrap();
        symlink(&outside, root.join("dir-link")).unwrap();
        symlink(&root, root.join("loop")).unwrap();
        let mut files = Vec::new();
        collect_files(&root, "md", &mut files);
        assert_eq!(files, vec![root.join("real.md")]);
        let mut linked_start = Vec::new();
        collect_files(&root.join("dir-link"), "md", &mut linked_start);
        assert!(linked_start.is_empty());
        let _ = fs::remove_dir_all(&root);
        let _ = fs::remove_dir_all(&outside);
    }

    #[cfg(windows)]
    #[test]
    fn collect_files_skips_symlinked_file_when_privilege_allows() {
        let root = temp_dir("symlink");
        let outside = temp_dir("symlink-outside");
        fs::write(root.join("real.md"), "").unwrap();
        fs::write(outside.join("outside.md"), "").unwrap();
        // Windows 普通账户默认无创建符号链接的特权；不可创建时跳过本测试。
        if std::os::windows::fs::symlink_file(outside.join("outside.md"), root.join("file-link.md")).is_err() {
            let _ = fs::remove_dir_all(&root);
            let _ = fs::remove_dir_all(&outside);
            return;
        }
        let mut files = Vec::new();
        collect_files(&root, "md", &mut files);
        assert_eq!(files, vec![root.join("real.md")]);
        let _ = fs::remove_dir_all(&root);
        let _ = fs::remove_dir_all(&outside);
    }

    #[test]
    fn romans_convert_and_reject_invalid() {
        assert_eq!(roman_to_int("xii"), Some(12));
        assert_eq!(roman_to_int("xiv"), Some(14));
        assert_eq!(roman_to_int("ix"), Some(9));
        assert_eq!(roman_to_int("abc"), None);
        assert_eq!(roman_to_int(""), Some(0));
    }

    #[test]
    fn page_labels_discriminate_numeric_and_roman() {
        assert_eq!(page_label_kind("12"), (true, Some(12)));
        assert_eq!(page_label_kind("xii"), (false, Some(12)));
        assert_eq!(page_label_kind("scan"), (false, None));
    }

    #[test]
    fn apostrophe_inside_word_is_not_a_quote_mark() {
        assert!(is_apostrophe(&['l', '’', 'A'], 1));
        assert!(is_apostrophe(&['s', '\'', 's'], 1));
        assert!(!is_apostrophe(&['。', '’', '中'], 1));
        assert!(!is_apostrophe(&['’', 'a'], 0));
    }

    #[test]
    fn quote_counts_ignore_apostrophes() {
        assert_eq!(count_quote_marks("l’Afrique et Thorndike’s book", '’'), 0);
        assert_eq!(count_quote_marks("‘引文’与“双引号”", '’'), 1);
        assert_eq!(count_quote_marks("“引号”", '“'), 1);
    }

    #[test]
    fn sort_page_labels_orders_numeric_before_roman() {
        let set: BTreeSet<String> = ["xii", "2", "1", "xi"].into_iter().map(String::from).collect();
        assert_eq!(sort_page_labels(&set), vec!["1", "2", "xi", "xii"]);
    }

    #[test]
    fn json_helpers_default_safely() {
        let v = serde_json::json!({"s": "x", "n": 3});
        assert_eq!(json_str(&v, "s"), "x");
        assert_eq!(json_str(&v, "missing"), "");
        assert_eq!(json_u64(&v, "n"), 3);
        assert_eq!(json_u64(&v, "s"), 0);
    }

    #[test]
    fn read_text_distinguishes_missing_from_invalid_utf8() {
        let dir = temp_dir("read-text");
        let missing = read_text(&dir.join("absent.md"), "absent.md").unwrap_err();
        assert_eq!(missing.exit_code(), 2);
        let bad = dir.join("bad.md");
        fs::write(&bad, [0xff, 0xfe, 0xfd]).unwrap();
        let err = read_text(&bad, "bad.md").unwrap_err();
        assert_eq!(err.exit_code(), 3);
        fs::write(&bad, "中文 ok").unwrap();
        assert_eq!(read_text(&bad, "bad.md").unwrap(), "中文 ok");
        let dir_err = read_text(&dir, "dir-as-file").unwrap_err();
        assert_eq!(dir_err.exit_code(), 3);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn write_atomic_replaces_and_cleans_up_on_failure() {
        let dir = temp_dir("write-atomic");
        let target = dir.join("out.jsonl");
        write_atomic(&target, b"first\n").unwrap();
        write_atomic(&target, b"second\n").unwrap();
        assert_eq!(fs::read_to_string(&target).unwrap(), "second\n");
        let leftover: Vec<_> = fs::read_dir(&dir)
            .unwrap()
            .flatten()
            .filter(|e| e.file_name().to_string_lossy().contains(".tmp-"))
            .collect();
        assert!(leftover.is_empty(), "{leftover:?}");

        let missing_parent = dir.join("no-such-dir").join("out.jsonl");
        assert!(write_atomic(&missing_parent, b"x").is_err());

        let existing_dir_target = dir.join("adir");
        fs::create_dir_all(&existing_dir_target).unwrap();
        assert!(write_atomic(&existing_dir_target, b"x").is_err());
        let leftover: Vec<_> = fs::read_dir(&dir)
            .unwrap()
            .flatten()
            .filter(|e| e.file_name().to_string_lossy().contains(".tmp-"))
            .collect();
        assert!(leftover.is_empty(), "{leftover:?}");
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn same_file_detects_aliases_and_distinct_paths() {
        let dir = temp_dir("same-file");
        let a = dir.join("a.pdf");
        fs::write(&a, b"pdf").unwrap();
        fs::create_dir_all(dir.join("sub")).unwrap();
        assert!(same_file(&a, &dir.join("./a.pdf")));
        assert!(same_file(&a, &dir.join("sub/../a.pdf")));
        assert!(!same_file(&a, &dir.join("b.pdf")));
        assert!(same_file(&dir.join("b.pdf"), &dir.join("./b.pdf")));
        let _ = fs::remove_dir_all(&dir);
    }
}
