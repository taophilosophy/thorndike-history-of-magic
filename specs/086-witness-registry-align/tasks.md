# 任务清单：witness 登记册与检查器契约对齐（086）

> 状态值：done／in_progress／pending／blocked。

## A 根因与重塑

| ID | 任务 | 产出 | 验收 | 状态 |
| ---- | ---- | ---- | ---- | ---- |
| T-01 | 三方比对（契约 vs 实现 vs registry），定根因 | `execution-log.md` §根因 | 根因可复述且证据可查 | done |
| T-02 | 新增 `thorndike witness registry` 子命令 | `witness.rs::registry_cmd` | 能输出契约 schema | done |
| T-03 | 重塑 registry（45→48 条，补登 3 本） | `registry.json` | `copies=48`、`adopted_from_disk=3` | done |
| T-04 | 补登条目填实测 `source`（路径／SHA-256／页数） | 同上 #45–47 | 三本 `source` 齐备且为实测值 | done |

## B 检查器口径修正

| ID | 任务 | 产出 | 验收 | 状态 |
| ---- | ---- | ---- | ---- | ---- |
| T-10 | `from_scan_page` 修正（印刷页码 ≠ 扫描页序号） | `witness.rs` | 45 条全部 `scope=full` | done |
| T-11 | 路径规则改子树包含＋契约条 20 澄清 | `registry_file_path`、契约 | `pages.path` 逐本子目录通过 | done |
| T-12 | 判重改相对路径（原文件名判重必然误报） | `witness.rs` | 无 `E_WIT_REG_DUP` | done |
| T-13 | `safe_join_root` 对已归档件容错 | `witness.rs` | 已删件不报 `E_WIT_PATH` | done |
| T-14 | `textfree` 缺失降为 `W_WIT_ARCHIVED` 告警 | `witness.rs` | 22 条告警、0 错误 | done |
| T-15 | 目录互查递归＋相对路径键 | `directory_files` | 34 本平铺＋46 目录均通过 | done |
| T-16 | 无文本层副本不要求 `pages` 对象 | `witness.rs` | 补登 3 本不报 `缺 pages` | done |

## C 验收与门禁

| ID | 任务 | 产出 | 验收 | 状态 |
| ---- | ---- | ---- | ---- | ---- |
| T-20 | `witness check` 全绿 | `state/wm-084/wcheck6.txt` | `ok`、0 error、22 archived 告警 | done |
| T-21 | `witness` 单测 | `cargo test` | 25 通过／1 ignored | done |
| T-22 | Python 生成器不入库确认 | `git ls-files` | `specs/**/*.py`＝0；`.gitignore` 已覆盖 | done |
| T-23 | 门禁全跑（fmt／clippy／test／deny／check repo） | `execution-log.md` 2026-12-27／28 条；CI 52288164015 | 全绿 | done（2026-12-27 本地全量门禁；2026-12-28 `--archive` 复验与 CI 全绿） |

## 计数与口径

* 登记册：48 条（45 原有＋3 补登）；`scope=full` 45 条（3 本 no-op 无 pages 不参与）。
* 告警口径：22 条 `W_WIT_ARCHIVED` 均对应已按 ADR-0155 归档的 `textfree` 明文，属预期。
