//! 通用工具：路径遍历、哈希、罗马数字与引号判定。

use std::collections::BTreeSet;
use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};

use serde_json::Value;
use sha2::{Digest, Sha256};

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
}
