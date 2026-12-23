//! 原子写工具：同目录唯一临时文件 `create_new` → 写入并 `fsync` → 读回校验 → `rename`。
//!
//! 用于替代可预测临时文件名与跟随符号链接的 `fs::write`；失败时保留目标原状态并清理临时文件。

use std::fs;
use std::io::{self, Write};
use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering};

static SEQ: AtomicU64 = AtomicU64::new(0);

/// 原子替换写文件；父目录不存在时创建。
pub fn write_atomic(path: &Path, bytes: &[u8]) -> io::Result<()> {
    if let Some(parent) = path.parent()
        && !parent.as_os_str().is_empty()
    {
        fs::create_dir_all(parent)?;
    }
    let file_name = path.file_name().and_then(|n| n.to_str()).unwrap_or("file");
    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_nanos());
    let mut attempts = 0u32;
    let (tmp, mut file) = loop {
        let seq = SEQ.fetch_add(1, Ordering::Relaxed);
        let tmp = path.with_file_name(format!(".{file_name}.tmp-{}-{stamp}-{seq}", std::process::id()));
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
        && let Err(err) = fs::rename(&tmp, path)
    {
        fail = Some(err);
    }
    if let Some(err) = fail {
        let _ = fs::remove_file(&tmp);
        return Err(err);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_dir(tag: &str) -> std::path::PathBuf {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |d| d.as_nanos());
        let dir = std::env::temp_dir().join(format!("sep-atomic-{tag}-{}-{nanos}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        dir
    }

    #[test]
    fn writes_and_replaces_existing_content() {
        let dir = temp_dir("replace");
        let path = dir.join("doc.txt");
        write_atomic(&path, b"one").unwrap();
        assert_eq!(fs::read(&path).unwrap(), b"one");
        write_atomic(&path, b"two").unwrap();
        assert_eq!(fs::read(&path).unwrap(), b"two");
        let leftovers: Vec<_> = fs::read_dir(&dir)
            .unwrap()
            .flatten()
            .filter(|e| e.file_name().to_string_lossy().contains(".tmp-"))
            .collect();
        assert!(leftovers.is_empty(), "{leftovers:?}");
        let _ = fs::remove_dir_all(&dir);
    }

    #[cfg(unix)]
    #[test]
    fn replaces_target_without_following_symlink() {
        let dir = temp_dir("symlink");
        fs::create_dir_all(&dir).unwrap();
        let victim = dir.join("victim.txt");
        fs::write(&victim, b"keep").unwrap();
        let target = dir.join("target.txt");
        std::os::unix::fs::symlink(&victim, &target).unwrap();
        write_atomic(&target, b"new").unwrap();
        assert_eq!(fs::read(&victim).unwrap(), b"keep");
        assert_eq!(fs::read(&target).unwrap(), b"new");
        assert!(!fs::symlink_metadata(&target).unwrap().file_type().is_symlink());
        let _ = fs::remove_dir_all(&dir);
    }
}
