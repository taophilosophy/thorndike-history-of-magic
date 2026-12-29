//! 双机同步护栏（ADR-0028；自 `tools/sync_guard.py` 迁移）。
//!
//! `pull`：fetch + rebase origin/main，拉后核对判弃；`status`：未推送提交自查。
//! 退出码：0 正常；2 非判弃性丢失；3 rebase 冲突；4 git 异常／前置不满足。

use crate::{Diagnostic, EXIT_OK, Envelope};
use serde_json::json;
use std::collections::HashMap;
use std::path::Path;
use std::process::Command;

const EXIT_LOST: i32 = 2;
const EXIT_CONFLICT: i32 = 3;
const EXIT_GIT: i32 = 4;

fn git(root: &Path, args: &[&str]) -> Result<String, String> {
    let out = Command::new("git")
        .args(args)
        .current_dir(root)
        .output()
        .map_err(|e| format!("git 不可用：{e}"))?;
    if !out.status.success() {
        return Err(String::from_utf8_lossy(&out.stderr).trim().to_string());
    }
    Ok(String::from_utf8_lossy(&out.stdout).to_string())
}

fn parse_oneline(text: &str) -> Vec<(String, String)> {
    let mut out = Vec::new();
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        let (sha, subject) = line.split_once(' ').unwrap_or((line, ""));
        out.push((sha.trim().to_string(), subject.to_string()));
    }
    out
}

fn parse_cherry(text: &str) -> HashMap<String, String> {
    let mut flags = HashMap::new();
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        let (flag, sha) = line.split_once(' ').unwrap_or((line, ""));
        flags.insert(sha.trim().to_string(), flag.to_string());
    }
    flags
}

struct Classified {
    lost: Vec<(String, String)>,
    dropped: Vec<(String, String)>,
    extra: Vec<String>,
    /// 以 patch-id 匹配、但提交标题被改写（rebase 冲突解决后 patch 内容变化）的提交。
    rewritten: Vec<(String, String)>,
}

/// 判弃／丢失判定（2026-12-30 全仓审计 C-11）。
///
/// 旧实现按 **subject 多重集**差判：相同标题但实际补丁不同的提交会被误判为“仍在后段”，
/// 反向也会把被改写标题的原提交误判为丢失。现以 `git patch-id --stable` 为主判据：
/// 1. `flag == "-"` 的提交（patch 已等价存在于上游）→ `dropped`（预期判弃）；
/// 2. `flag == "+"` 的提交优先按 patch-id 在 rebase 后提交集中配对（消耗式匹配）；
/// 3. patch-id 不可得（合并提交／取 diff 失败）或内容被冲突解决改写时，回退按标题配对，
///    记入 `rewritten` 供人工复核，不直接判为丢失；
/// 4. 两者都配不上 → `lost`（事故）。
fn classify(
    pre: &[(String, String, String)],
    post: &[(String, String)],
    pre_patch: &HashMap<String, String>,
    post_patch: &HashMap<String, String>,
) -> Classified {
    let mut consumed = vec![false; post.len()];
    let mut lost = Vec::new();
    let mut rewritten = Vec::new();
    let mut dropped = Vec::new();
    for (flag, sha, subject) in pre {
        if flag == "-" {
            dropped.push((sha.clone(), subject.clone()));
            continue;
        }
        let mut matched = false;
        if let Some(pid) = pre_patch.get(sha) {
            for (i, (post_sha, _)) in post.iter().enumerate() {
                if consumed[i] {
                    continue;
                }
                if post_patch.get(post_sha) == Some(pid) {
                    consumed[i] = true;
                    matched = true;
                    break;
                }
            }
        }
        if matched {
            continue;
        }
        // 回退：patch-id 不可得或内容被改写时按标题配对。
        let fallback = post
            .iter()
            .enumerate()
            .position(|(i, (_, post_subject))| !consumed[i] && post_subject == subject);
        match fallback {
            Some(i) => {
                consumed[i] = true;
                rewritten.push((sha.clone(), subject.clone()));
            }
            None => lost.push((sha.clone(), subject.clone())),
        }
    }
    let mut extra: Vec<String> = post
        .iter()
        .enumerate()
        .filter(|(i, _)| !consumed[*i])
        .map(|(_, (_, subject))| subject.clone())
        .collect();
    extra.sort();
    Classified {
        lost,
        dropped,
        extra,
        rewritten,
    }
}

/// 计算单个提交的稳定 patch-id（`git patch-id --stable`）；合并提交或取 diff 失败返回 `None`。
fn patch_id(root: &Path, sha: &str) -> Option<String> {
    let diff = Command::new("git")
        .args(["show", "--format=", "--patch", "--no-color", sha])
        .current_dir(root)
        .output()
        .ok()?;
    if !diff.status.success() || diff.stdout.is_empty() {
        return None;
    }
    let mut child = Command::new("git")
        .args(["patch-id", "--stable"])
        .current_dir(root)
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .spawn()
        .ok()?;
    {
        use std::io::Write;
        let stdin = child.stdin.as_mut()?;
        if stdin.write_all(&diff.stdout).is_err() {
            return None;
        }
    }
    let out = child.wait_with_output().ok()?;
    if !out.status.success() {
        return None;
    }
    let text = String::from_utf8_lossy(&out.stdout);
    let pid = text.split_whitespace().next()?.to_string();
    if pid.is_empty() { None } else { Some(pid) }
}

fn patch_ids(root: &Path, shas: &[String]) -> HashMap<String, String> {
    let mut map = HashMap::new();
    for sha in shas {
        if let Some(pid) = patch_id(root, sha) {
            map.insert(sha.clone(), pid);
        }
    }
    map
}

/// rebase 是否在进行中。`root.join(".git")` 对 linked worktree 不成立（`.git` 是文件），
/// 故统一走 `git rev-parse --git-path rebase-merge|rebase-apply` 取真实路径。
fn rebase_in_progress(root: &Path) -> bool {
    for name in ["rebase-merge", "rebase-apply"] {
        let Ok(out) = git(root, &["rev-parse", "--git-path", name]) else {
            continue;
        };
        let rel = out.trim();
        if rel.is_empty() {
            continue;
        }
        let path = Path::new(rel);
        let abs = if path.is_absolute() {
            path.to_path_buf()
        } else {
            root.join(path)
        };
        if abs.exists() {
            return true;
        }
    }
    false
}

fn envelope(code: i32, action: &str, message: String, data: serde_json::Value) -> Envelope {
    let mut env = Envelope::new("sync", code).with_data(json!({
        "action": action,
        "message": message,
        "detail": data,
    }));
    if code != EXIT_OK {
        env = env.with_errors(vec![Diagnostic::error("E_SYNC", message)]);
    }
    env
}

pub fn pull(root: &Path) -> Envelope {
    if let Err(err) = git(root, &["fetch", "origin"]) {
        return envelope(EXIT_GIT, "pull", format!("fetch 失败：{err}"), json!({}));
    }
    let pre_head = match git(root, &["rev-parse", "HEAD"]) {
        Ok(v) => v.trim().to_string(),
        Err(err) => return envelope(EXIT_GIT, "pull", format!("rev-parse 失败：{err}"), json!({})),
    };
    let log = match git(root, &["log", "--format=%H %s", "origin/main..HEAD"]) {
        Ok(v) => v,
        Err(err) => return envelope(EXIT_GIT, "pull", format!("log 失败：{err}"), json!({})),
    };
    let pre = parse_oneline(&log);
    if pre.is_empty() {
        let tip = match git(root, &["rev-parse", "origin/main"]) {
            Ok(v) => v.trim().to_string(),
            Err(err) => {
                return envelope(EXIT_GIT, "pull", format!("rev-parse 失败：{err}"), json!({}));
            }
        };
        if pre_head == tip {
            return envelope(EXIT_OK, "pull", "本地与远端一致，已是最新。".to_string(), json!({}));
        }
        return match git(root, &["merge", "--ff-only", "origin/main"]) {
            Ok(_) => envelope(EXIT_OK, "pull", "fast-forward 完成。".to_string(), json!({})),
            Err(err) => envelope(
                EXIT_GIT,
                "pull",
                format!("fast-forward 失败（工作区改动可能与之相撞）：{err}"),
                json!({}),
            ),
        };
    }
    let cherry = match git(root, &["cherry", "origin/main", "HEAD"]) {
        Ok(v) => v,
        Err(err) => return envelope(EXIT_GIT, "pull", format!("cherry 失败：{err}"), json!({})),
    };
    let flags = parse_cherry(&cherry);
    let pre_flagged: Vec<(String, String, String)> = pre
        .iter()
        .map(|(sha, subject)| {
            (
                flags.get(sha).cloned().unwrap_or_else(|| "+".to_string()),
                sha.clone(),
                subject.clone(),
            )
        })
        .collect();
    let rebase = git(root, &["rebase", "origin/main"]);
    if rebase.is_err() || rebase_in_progress(root) {
        if rebase_in_progress(root) {
            return envelope(
                EXIT_CONFLICT,
                "pull",
                "rebase 停台（冲突）：人工解决后 git rebase --continue；放弃则 git rebase --abort。".to_string(),
                json!({}),
            );
        }
        return envelope(
            EXIT_GIT,
            "pull",
            format!("rebase 前置不满足：{}", rebase.err().unwrap_or_default()),
            json!({}),
        );
    }
    let log2 = match git(root, &["log", "--format=%H %s", "origin/main..HEAD"]) {
        Ok(v) => v,
        Err(err) => return envelope(EXIT_GIT, "pull", format!("log 失败：{err}"), json!({})),
    };
    let post = parse_oneline(&log2);
    let pre_shas: Vec<String> = pre_flagged.iter().map(|(_, sha, _)| sha.clone()).collect();
    let pre_patch = patch_ids(root, &pre_shas);
    let post_shas: Vec<String> = post.iter().map(|(sha, _)| sha.clone()).collect();
    let post_patch = patch_ids(root, &post_shas);
    let Classified {
        lost,
        dropped,
        extra,
        rewritten,
    } = classify(&pre_flagged, &post, &pre_patch, &post_patch);
    let head = git(root, &["rev-parse", "--short", "HEAD"])
        .map(|v| v.trim().to_string())
        .unwrap_or_default();
    let mut parts = Vec::new();
    if !dropped.is_empty() {
        parts.push(format!("判弃 {} 件（patch-identical，内容已在远程）", dropped.len()));
    }
    if !extra.is_empty() {
        parts.push(format!("rebase 后多出 {} 件", extra.len()));
    }
    if !rewritten.is_empty() {
        parts.push(format!(
            "待复核 {} 件（patch-id 不可得或内容被冲突解决改写，按标题配对）",
            rewritten.len()
        ));
    }
    if !lost.is_empty() {
        parts.push("事故：非 patch-identical 提交被判弃！先 git reflog 核对，确认后 git reset --hard 回到 rebase 前，再按 rules/06 上报，禁止静默。".to_string());
    }
    let message = if parts.is_empty() {
        format!("同步完成：放行 {} 件，HEAD={head}。", pre.len() - dropped.len())
    } else {
        parts.join("；")
    };
    let code = if lost.is_empty() { EXIT_OK } else { EXIT_LOST };
    envelope(
        code,
        "pull",
        message,
        json!({
            "pre_head": pre_head,
            "head": head,
            "lost": lost,
            "dropped": dropped,
            "extra": extra,
            "rewritten": rewritten,
        }),
    )
}

pub fn status(root: &Path) -> Envelope {
    let fetch_warning = git(root, &["fetch", "origin"]).err();
    let log = match git(root, &["log", "--oneline", "origin/main..HEAD"]) {
        Ok(v) => v,
        Err(err) => return envelope(EXIT_GIT, "status", format!("log 失败：{err}"), json!({})),
    };
    let items = parse_oneline(&log);
    let message = if items.is_empty() {
        "收工判据满足：origin/main..main 为空（ADR-0059）。".to_string()
    } else {
        format!(
            "存在未推送提交 {} 件：提交即推（ADR-0059）；收工以 `git log origin/main..main` 为空为准。",
            items.len()
        )
    };
    let mut env = envelope(
        EXIT_OK,
        "status",
        message,
        json!({
            "count": items.len(),
            "items": items,
            "fetch_warning": fetch_warning,
        }),
    );
    if let Some(w) = fetch_warning {
        env = env.with_warnings(vec![Diagnostic::warn(
            "W_SYNC_FETCH",
            format!("fetch 不可达（{w}），按本地 origin/main 引用计。"),
        )]);
    }
    env
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_oneline_basic() {
        let text = "abc123 固定第一条\ndef456 第二条 带空格\n";
        assert_eq!(
            parse_oneline(text),
            vec![
                ("abc123".to_string(), "固定第一条".to_string()),
                ("def456".to_string(), "第二条 带空格".to_string())
            ]
        );
    }

    #[test]
    fn parse_oneline_blank_and_empty() {
        assert_eq!(
            parse_oneline("\n  \nxyz789 唯一\n"),
            vec![("xyz789".to_string(), "唯一".to_string())]
        );
        assert!(parse_oneline("").is_empty());
    }

    #[test]
    fn parse_cherry_flags() {
        let flags = parse_cherry("- 1111111\n+ 2222222\n");
        assert_eq!(flags.get("1111111").map(String::as_str), Some("-"));
        assert_eq!(flags.get("2222222").map(String::as_str), Some("+"));
        assert!(parse_cherry("").is_empty());
    }

    fn pre(items: &[(&str, &str, &str)]) -> Vec<(String, String, String)> {
        items
            .iter()
            .map(|(f, s, t)| (f.to_string(), s.to_string(), t.to_string()))
            .collect()
    }

    fn post(items: &[(&str, &str)]) -> Vec<(String, String)> {
        items.iter().map(|(s, t)| (s.to_string(), t.to_string())).collect()
    }

    fn pids(items: &[(&str, &str)]) -> HashMap<String, String> {
        items.iter().map(|(s, p)| (s.to_string(), p.to_string())).collect()
    }

    #[test]
    fn classify_all_kept_by_patch_id() {
        let c = classify(
            &pre(&[("+", "a1", "甲"), ("+", "a2", "乙")]),
            &post(&[("b1", "甲"), ("b2", "乙")]),
            &pids(&[("a1", "p1"), ("a2", "p2")]),
            &pids(&[("b1", "p1"), ("b2", "p2")]),
        );
        assert!(c.lost.is_empty() && c.dropped.is_empty() && c.extra.is_empty());
        assert!(c.rewritten.is_empty());
    }

    #[test]
    fn classify_patch_identical_dropped_is_ok() {
        let c = classify(
            &pre(&[("+", "a1", "甲"), ("-", "a2", "乙（已在远程）")]),
            &post(&[("b1", "甲")]),
            &pids(&[("a1", "p1")]),
            &pids(&[("b1", "p1")]),
        );
        assert!(c.lost.is_empty());
        assert_eq!(c.dropped, vec![("a2".to_string(), "乙（已在远程）".to_string())]);
        assert!(c.extra.is_empty());
    }

    #[test]
    fn classify_plus_dropped_is_lost() {
        let c = classify(
            &pre(&[("+", "a1", "甲"), ("+", "a2", "乙")]),
            &post(&[("b1", "甲")]),
            &pids(&[("a1", "p1"), ("a2", "p2")]),
            &pids(&[("b1", "p1")]),
        );
        assert_eq!(c.lost, vec![("a2".to_string(), "乙".to_string())]);
        assert!(c.dropped.is_empty());
    }

    /// 审计 C-11 的核心回归：**同标题、不同补丁**不得被当作“仍在后段”。
    #[test]
    fn classify_same_subject_different_patch_is_lost() {
        let c = classify(
            &pre(&[("+", "a1", "同题"), ("+", "a2", "同题")]),
            &post(&[("b1", "同题")]),
            &pids(&[("a1", "p1"), ("a2", "p2")]),
            &pids(&[("b1", "p1")]),
        );
        assert_eq!(c.lost.len(), 1, "{:?}", c.lost);
        assert_eq!(c.lost[0].0, "a2");
        assert!(c.rewritten.is_empty());
    }

    /// patch-id 不可得（合并提交）时按标题配对，记 rewritten 供人工复核，不误判丢失。
    #[test]
    fn classify_without_patch_id_falls_back_to_subject_as_rewritten() {
        let c = classify(
            &pre(&[("+", "a1", "甲")]),
            &post(&[("b1", "甲")]),
            &pids(&[]),
            &pids(&[("b1", "p9")]),
        );
        assert!(c.lost.is_empty());
        assert_eq!(c.rewritten, vec![("a1".to_string(), "甲".to_string())]);
    }

    /// 冲突解决改写内容：标题相同、patch-id 变化。
    #[test]
    fn classify_rebased_rewrite_is_reported_not_lost() {
        let c = classify(
            &pre(&[("+", "a1", "甲")]),
            &post(&[("b1", "甲")]),
            &pids(&[("a1", "p1")]),
            &pids(&[("b1", "p2")]),
        );
        assert!(c.lost.is_empty());
        assert_eq!(c.rewritten.len(), 1);
    }

    #[test]
    fn classify_extra_detected() {
        let c = classify(
            &pre(&[("+", "a1", "甲")]),
            &post(&[("b1", "甲"), ("b2", "来历不明")]),
            &pids(&[("a1", "p1")]),
            &pids(&[("b1", "p1"), ("b2", "p2")]),
        );
        assert_eq!(c.extra, vec!["来历不明".to_string()]);
    }

    #[test]
    fn classify_only_dash_all_dropped() {
        let c = classify(
            &pre(&[("-", "a1", "一"), ("-", "a2", "二")]),
            &post(&[]),
            &pids(&[]),
            &pids(&[]),
        );
        assert!(c.lost.is_empty() && c.extra.is_empty());
        assert_eq!(c.dropped.len(), 2);
    }
}
