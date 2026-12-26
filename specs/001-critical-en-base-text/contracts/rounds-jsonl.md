# `rounds` JSON 记录契约（001-B0）

* 状态：生效（2026-12-25，随 ADR-0154 审计整改补建；此前模块文档引用但文件缺失）
* 上位：`specs/001-critical-en-base-text/spec.md` §3、任务书 R-16–R-19、ADR-0143、ADR-0154
* 工具：`thorndike rounds check|compare|alto`（`thorndike-core/src/rounds.rs`，纯 Rust，禁 `unsafe`）

## 1 文件与命名

* 每轮一文件：`rounds/<页>_r<轮>.json` 或 `round.jsonl`；JSON／JSONL 均为 UTF-8。
* `.jsonl` 每文件只允许**一条**非空记录行；多条即 `E_ROUNDS_JSON`。
* 目录输入会递归收集 `.json`／`.jsonl`；跳过符号链接；递归深度上限 64 层。

## 2 记录字段

| 字段 | 类型 | 必填 | 说明 |
| ---- | ---- | ---- | ---- |
| `volume` | number | 是 | 1–8 |
| `copy_id` | string | 是 | 副本 id，与 `baseline/sources.json`／`alt-sources.json` 口径一致 |
| `scan_page` | number | 是 | 扫描页，≥1；页序须连续 |
| `printed_page` | string | 是 | 印刷页标签 |
| `round` | number | 是 | 轮次号；同一 `(copy_id, scan_page)` 下不得重复 |
| `status` | string | 是 | `ok`／`unclear`／`missing`／`blank`／`unreadable` |
| `languages` | string[] | `ok` 时必填 | BCP 47 形状的标签，非空 |
| `scripts` | string[] | `ok` 时必填 | ISO 15924 形状的四字母代码，非空 |
| `layout` | object | `ok` 时必填 | `running_head`（left／center／right 字符串）、`columns`（1–2）、`margin_headings`（页边段落小标题）、`footnote_columns`（0–2）等 |
| `blocks` | object[] | `ok` 时必填且非空 | 见 §3 |
| `text` | string | `ok` 时必填 | 整页文本，须等于各 block `text` 以空行拼接 |

## 3 block 字段

| 字段 | 类型 | 必填 | 说明 |
| ---- | ---- | ---- | ---- |
| `order` | number | 是 | 正数且**严格递增**（同一页内不得相等） |
| `kind` | string | 是 | `heading`／`body`／`quote`／`list`／`footnote`／`margin`／`table`／`caption`／…（见 `KINDS`） |
| `lang` | string | 是 | BCP 47 形状 |
| `lines` | string[] | 是 | 非空；元素须全为字符串 |
| `text` | string | 是 | 须等于 `lines` 以换行拼接 |
| `id` | string | 否 | 可选；存在时须非空且同页唯一（B0 既有记录无此字段，故不强制） |

## 4 比较（`rounds compare`）

* 分组键：`(copy_id, scan_page)`；同一组内 `round` 重复即 `E_ROUNDS_DUP`，重复项不参与共识。
* 共识：**至少 3 个不同轮号**的 `ok` 记录，正文、标点、结构（`layout_signature`）、语言／文字集合全部一致，且无 `[unclear]`／`[?]` 标记；否则 `needs_extra_round`。
* 输出 `rounds-compare.jsonl` 按分组确定性排序；同一输入两次运行字节一致。

## 5 ALTO 4.4 导出（`rounds alto`）

* 根 `alto`（`ns-v4`，`SCHEMAVERSION=4.4`）；`Page` 含 `PHYSICAL_IMG_NR`／`PRINTED_IMG_NR`／`LANG`／`OTHERLANGS`／`BASEDIRECTION`。
* `TextBlock` 的 `TAGREFS` 与 `Tags/OtherTag@ID` 使用 `kind_<kind>`；`OtherTag@ID` 与 `LABEL` 均做 XML 转义。
* 文本中的 `&`、`<`、`>`、`"`、`'` 转义；XML 1.0 不允许的控制字符（除 Tab／LF／CR 外 < 0x20）在导出前剔除，保证输出可解析。
* 导出只读输入，`--out` 原子写。

## 6 退出码

| 情况 | 退出码 |
| ---- | ---- |
| 全部通过 | 0 |
| 字段／顺序／重复／文本不一致等判据违例 | 1 |
| 输入文件或目录不存在 | 2 |
| JSON 解析失败、非 UTF-8、输出写失败 | 3 |
