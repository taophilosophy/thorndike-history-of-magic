# 001 阶段 1 试金石报告（3 页，2026-12-18）

* 执行：当前会话模型直读页图（非本机 OCR）；工作 HEAD `3d72e4b2aed2abaa6b1d291441d4da945139074c`。
* 范围：按 `plan.md` 阶段 1 的 3 页试金石，验证逐页读图转写、页级台账、版式台账与格式门禁的可行性；不写 `en/`、`zh/`。
* 纪律：未调用本地 LLM／离线模型／OCR 引擎；未读取 PDF 文本层；SEP-CN 只读。

## 1 试金石选件与页图

| 序 | 卷 | 副本（copy_id） | 扫描页 | 印刷页 | 页图与分辨率 | 选件理由 |
| -- | -- | -------------- | -----: | -----: | ----------- | -------- |
| 1 | I | `vol1_1929_dli` | 58 | 12 | `state/trial/vol1_scan_0058.png`，220 dpi，1210×1743 | 含左边注两条与左右双栏脚注 1–6，验证边注锚点、脚注分栏与句中页界 |
| 2 | III | `vol3_ignca_38120` | 34 | 5 | `state/trial/vol3_scan34.png`，320 dpi，1571×2584（源约 100–150 dpi） | 低清卷、双段式页眉、连续编号脚注（原书第 7 条），验证低清可读性与编号映射 |
| 3 | VIII | `vol8_ignca_38125` | 16 | 5 | `state/trial/vol8_scan16.png`，320 dpi，1538×2575（源约 100 dpi） | 低清卷、双段式页眉、连续编号脚注（原书第 3–6 条），验证低清脚注分栏 |

页序映射依据：卷 I 既有台账（扫描页 47＝印刷页 1）推得扫描页 58＝印刷页 12；卷 III 的读图实测显示扫描页 32 的页眉页码为 3，扫描页 34 为 5；卷 VIII 扫描页 14 的页眉页码为 3，扫描页 16 为 5。映射均来自页图自身，非文本层。

## 2 产出与位置（中间产物不入 Git）

| 副本 | 文本 | 页级台账 | 版式台账 |
| ---- | ---- | -------- | -------- |
| `vol1_1929_dli` | `_sources/critical/ocr/vol1_1929_dli/pages.md` | 同目录 `pages.jsonl` | 同目录 `layout.jsonl` |
| `vol3_ignca_38120` | `_sources/critical/ocr/vol3_ignca_38120/pages.md` | 同目录 `pages.jsonl` | 同目录 `layout.jsonl` |
| `vol8_ignca_38125` | `_sources/critical/ocr/vol8_ignca_38125/pages.md` | 同目录 `pages.jsonl` | 同目录 `layout.jsonl` |

页级记录字段：`volume`、`copy_id`、`scan_page`、`printed_page`、`status`、`notes`、`source_sha256`。版式记录保留页眉、边注侧别/原行/段落锚点、脚注栏数与键、跨页字段与结构备注。

## 3 试金石发现

1. **页眉结构**：卷 I 页 12 为三段式（`12 | MAGIC AND EXPERIMENTAL SCIENCE | CHAP.`）；卷 III 页 5、卷 VIII 页 5 为两段式（左题名、右页码）。现行 `running_head` schema 只接受非空 `left/center/right` 三段；本报告对两段式暂记 `null` 并在 `notes` 明写结构。**建议后续把 schema 扩展为可选段（至少一段非空、页码段必填），并在工具中补单测**；不阻塞本试金石。
2. **脚注编号**：卷 III／VIII 原书脚注按章连续编号（卷 III 页 5 只有原书第 7 条；卷 VIII 页 5 为原书第 3–6 条）。本试金石按 `fn<印刷页>-<原书序号>` 记（`fn5-7`、`fn5-3`…`fn5-6`），既满足页号前缀校验，又保留原编号。须在任务书与页级口径中写死。
3. **页界与连字**：卷 III 页 5 页末为 `as to hu-`（跨页断词），卷 I 页 12 末为 `and on the other hand from`；文本按原样保留行末连字符/断句，页界标记在最终装配时落在词间断点（必要时词内）。
4. **低清可读性**：卷 III/ VIII 这两页在 320 dpi 渲染下可辨；本页无需请求高清页图。若后续 B 组遇到不可辨页，按任务书规则停并请示。

## 4 机检

| 检查 | 结果 | 证据 |
| ---- | ---- | ---- |
| 临时根 `check transcription`（三页台账与版式记录） | `ok`，exit 0 | 命令见下 |
| markdownlint（三页预览，只读；每页前置 H1） | 3 文件 0 issue，exit 0 | `/tmp/trial-lint.out` |
| `check repo`（仓库门禁） | `ok`，exit 0 | 2026-12-18 刷新时 |
| `check sources` | `ok`，exit 0（43 本口径） | 2026-12-18 刷新时 |

```sh
cargo run --locked --release -- --root state/trial-root check transcription
bun run "$HOME/.bun/install/global/node_modules/markdownlint-cli2/markdownlint-cli2-bin.mjs" \
  state/trial/preview_v1.md state/trial/preview_v3.md state/trial/preview_v8.md \
  --config .markdownlint-cli2.jsonc --no-globs
```

## 5 结论与下一步

* 三页试金石通过：页图直读、中文无介入、页级与版式台账可落、临时根门禁与 markdownlint 均绿。唯一待办为两段式 `running_head` schema 扩展（已登记，不阻塞）。
* 下一批：按 `plan.md` 的顺序从卷 VI（600 dpi 初印）开始 B 组，六本副本逐本全页转写；每本先建页表与版式基线，再逐页推进。B 组任何低清不可辨页、`unresolved` 异文与范围变化立即停并请示。
* 产出均为中间层；`en/` 装配属 E 组，未经 D 组裁定不得写入。

## 2026-12-30 复核（全仓审计 C-15）

* **A5（阶段 1 三页试金石）卷 I p.12 脚注 5 专名错误**：印本为 `E. B. Havell, A Handbook of Indian Art, 1920, p. 11`（`vol1_1929_dli` scan 58；1200 dpi 全高裁片 `target/audit-work/visual-crops/scan58_initial_real.png` 目视＋ `vol1_1923_bwb-c0abp560`／`princeton`／`umich` 三份独立 ABBYY 文本层均读 `E. B. Havell`；书目事实唯一）。旧预览 `state/trial/preview_v1.md` 作 `F. B. Jevons`，属以参数记忆替代视觉证据；该文件（state/ 本地层）已改正，本报告结论同步改判。
* **改判**：A5 由“三页试金石通过”改判为 **“方法流程通过、专名回源错误（已记）”**；后续 B 组每页须把专名／书名／页码逐字回源列为必检项，不得以模型记忆补全。
