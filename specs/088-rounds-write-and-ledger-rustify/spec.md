# 088 轮次写入与台账修复 Rust 化（无 Python、无 `state/` 证据黑洞）

状态：已批（用户 2026-12-30 裁定 Q6 选项 A，“全部批准，今天全修”）| 立项：2026-12-30
关系：新增；落实 `rules/08-intent-first.md` §12（同类发案二次即升防线）；修订 ADR-0159-3（批次日志）与 ADR-0147（lane 写域）的执行手段；与 ADR-0170（fb2 门禁并入）／ADR-0171（errata 契约同源）并列

## 1 问题（实证）

V1.2 批 A 的两类失败**都源于用 Python 脚本改写受控记录**：

| 事实 | 复算口径 | 后果 |
| --- | --- | --- |
| 30 份 staging 记录**零** R-17 元数据 | `grep -rl` 对 `session_id`／`model`／`image_sha256`／`output_sha256`／`created_at` 皆 0 命中（30/30 缺失，本次独立复算） | 无法回溯“哪一轮由哪个模型在何时读的”，R-17 契约形同虚设 |
| p.16→p.17 跨页续注被拆 | 印本 p.16 末行 `…mystic properties as-`、p.17 首行 `cribed to the number seven…`（`ascribed`）；现 staging 里 p.16 为 `footnote`、p.17 同句为 `body` | 脚注结构破坏，而 `rounds check` 仍全绿（检查器不校验跨页连续性） |
| 证据全在 `state/`（gitignore） | `state/001-lane-V1.2/` 下 30 余个脚本与批次 JSON，仓库内零证据 | 审计不可复核；`state/` 一旦损坏则整批不可重建 |

三条共同根因：**受控记录由一次性脚本就地改写**（`normalize_rounds.py`／`apply_rulings.py`／`fix_redo_v2.py`／`fix_scan63_corruption.py`），且改写后由同一批人自评通过。

## 2 目标（三门前置）

把轮次写入与台账修复全部交给 Rust 子命令，使脚本无法绕过：

### 门 1 `lane-scope`：写入路径白名单

`thorndike rounds write` 只接受 `--lane <V1.1|V1.2|…>` 与 `--copy <copy_id>`，落点由登记推导（`_sources/ocr/<copy_id>/rounds/`），**不接受任意 `--out`**。任何试图写入 `baseline/transcription/` 之外或跨 lane 的调用即 `E_LANE_SCOPE`。

### 门 2 元数据强制

`rounds write` 与 `rounds check` 都要求每份记录含 R-17 元数据：

| 字段 | 语义 | 来源 |
| ---- | ---- | ---- |
| `session_id` | 产出该轮的主会话／子代理会话标识 | 写入时由主会话传入 |
| `model` | 产出模型标识 | 同上 |
| `created_at` | ISO 8601 时间戳 | 同上 |
| `image_sha256` | 渲染页图哈希 | 写入时从 PNG 计算，不接受外部传入 |
| `output_sha256` | 记录自身规范化哈希 | 写入时自算 |

缺任一项：`rounds write` 拒绝写盘（`E_ROUNDS_META`）；`rounds check` 报错。存量 30 份记录按本规格 §4 处置（作废重做，不补写）。

### 门 3 ALTO XSD 校验

`rounds alto --validate` 在导出后立即用内置或外部 4.4 XSD 校验；失败即 `E_ROUNDS_ALTO_INVALID`。本仓库已实测官方 XSD 可用（2026-12-30，`VALID`），见 `contracts/rounds-jsonl.md` §5。

### 附加（本规格同期落地，已实测）

* **跨页续注校验**：`rounds check` 增 `E_ROUNDS_CONTINUATION`——若 `scan_page = n` 的末块以 `-` 结尾、`scan_page = n+1` 的首块以对应字母开头，则两者须同为 `footnote` 或同为 `body`（同一续接类型），且须在台账记 `continuation` 关系；不得一方 `footnote`、一方 `body`。
* **脚注切分口径**：`rounds check` 校验 `footnotes[].key` 与 `blocks` 中 `kind=footnote` 的条数一一对应；不一致即 `E_ROUNDS_FN_SPLIT`。

## 3 任务分解

| 编号 | 任务 | 验收 |
| ---- | ---- | ---- |
| T-1 | `thorndike rounds write`（lane-scope＋元数据＋原子写） | 三夹具：越界 lane 拒绝／缺元数据拒绝／正常写入成功且哈希自算一致 |
| T-2 | `rounds check` 增元数据、跨页续注、脚注切分三谓词 | 存量 30 份必红（证明检查能拦）；新批必绿 |
| T-3 | `rounds alto --validate`（内置 XSD 校验） | 导出件全部 `VALID`；注入非法属性必红 |
| T-4 | 迁移：`state/` 下四个脚本的职能全部由上述子命令承担后删除脚本 | `state/` 无 Python 脚本；`rg -e python -e .py specs/001-critical-en-base-text/results/001-lane-V1.2/` 返回零命中 |
| T-5 | 批次日志 Rust 化：`thorndike lane log --append`（防手改，带时间戳与哈希） | 每次写盘留痕；`--check` 复算一致 |

## 4 与作废重做的关系

V1.2 批 A 已按 `spec.md` §7-4 作废重做（2026-12-30，`results/2026-12-30-v12-batch-a-void-and-redo.md`）。重做批次**须经 T-1／T-2 门**方可标 `ok`；在 T-1 落地前，重做批次的记录由主会话按本规格 §2 门 2 的字段手工登记并逐字校验，且**不得**再经任何脚本改写。

## 5 边界

不改 `en/`／`zh/`／`baseline/errata/shards/`；不新增 Python；`unsafe` 全域禁止；`state/` 仍不入库（但证据改为入 `results/`）。

## 6 证据

* 本次审计与复算：`results/2026-12-30-001-full-audit.md`（§3 三项 Critical 之一即本条问题）
* 元数据缺失复算：本次会话 `grep` 统计（30/30）
* 跨页续注目视：`state/001-lane-V1.2/` 外的 150 dpi 渲染（已清理）
