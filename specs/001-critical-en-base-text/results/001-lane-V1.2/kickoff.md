# 001 lane 开工卡 — V1.2（卷 I 副段）

| 字段 | 值 |
| ---- | ---- |
| lane | `V1.2` |
| 版本 | 卡 rev 0（2026-12-24；随 001 rev 9，依 `spec.md` §1.4、`plan.md` §9、ADR-0147 条 1.3／条 2.1、ADR-0150 条 4.5） |
| 日期 | 2026-12-24 |
| 状态 | **已开（2026-12-29）** — 双前置门已过：门 A 卷 I K2 全绿（`results/001-k2/2026-12-24-k2-vi-i-ii.md`：底本 0.9564≥0.95／对校 0.9946≥0.99）；门 B L1 按 D-20 收口（2026-12-24）。执行口径见 `transcription-plan.md`、调用台账见 `batch-log.md`。下表“未开”字样为 2026-12-24 写卡时原貌，不改写。 |

> **2027-01-01 门 B 状态追记**：门 B 原放行依据 D-20（L1 收口）已于 2026-12-30 被 D-24 撤销，L1 现为**重开**、L2–L4 恢复随 B／E／F 执行（未完成）。`transcription-plan.md` 已废止“正常页预填 `not_applicable`”口径，改为逐页判定、疑遇即 `pending` 建账。L1 放行门条文（任务书 R-26“未过 L1 不得开 lane”）与 `plan.md` §2.7／§9.3“K2 全绿即开 lane”的表述冲突已登记待用户裁定（见 `../2027-01-01-backfill-and-hyphen-closure.md`）；裁定前本 lane 对内容形态页一律从严建账上报，不沿用 D-20 豁免。

## 1 承接卷与副本清单

* 承接：卷 I（1923 Macmillan 初版初印；印刷页 `xl + 835`）**后 5 本对校**（无底本）。
* 排序口径：按 `baseline/alt-sources.json` 登记序（接 V1.1 第 6–10 位）。`sha256` 取登记值前 12 位；`pdf_pages` 取登记 `pages`。

| 序 | `copy_id` | role | sha256（前 12） | pdf_pages | 文本层 |
| -: | ---- | ---- | ---- | ----: | ---- |
| 6 | `vol1_1923_umich-39015004052919` | alt | `fb3b7a05221f` | 882 | yes（PDFKit；页覆盖 79.0%，缺字 185 页） |
| 7 | `vol1_1923_umich-39015019194565` | alt | `a0d5e2db664a` | 894 | yes（PDFKit；页覆盖 82.0%，缺字 161 页） |
| 8 | `vol1_1923_zl-71cc84ad` | alt | `71cc84adc549` | 888 | yes（IA PDF；1947 第四印，569px 低清） |
| 9 | `vol1_1929_dli` | alt | `8f53272dbf4f` | 894 | **no**（`libtiff/tiff2pdf`；600 dpi 纯图像，不产见证本） |
| 10 | `vol1_1929_zl-a67d0506` | alt | `a67d05064443` | 888 | yes（IA PDF；1929 订正二印，597px 低清） |
| 合计 | 5 本 | 全 alt | — | **4,446** | 有字 4／无字 1 |

* **本 lane 独有两本 1929 订正二印**（`vol1_1929_dli`、`vol1_1929_zl-a67d0506`）：依 D-16／ADR-0145 为卷 I 默认正确文本来源，故本段 B 段产出直接决定主责 lane 能否开 D，**移交须优先**；`vol1_1929_dli` 无文本层，其读法只能由页图直读取得，不得以任何 OCR 替代。
* 底本与另 4 本对校由 `V1.1` 承接；本 lane 不写卷级台账、不写分片。

## 2 页读量与占比

| 项 | 值 |
| ---- | ---- |
| 卷级页读 | 卷 I 8,862 页图 ×3＝**26,586**（17.6%） |
| 本 lane 页读（§1.4 口径） | **13,293**（8.8%） |
| 本 lane 实算 | 4,446 页 ×3＝13,338（8.85%）；与均分口径差 45 页读 |
| 主段 `V1.1` 实算 | 4,416 页 ×3＝13,248（8.79%）；两段合计 26,586 ✅ |

## 3 双前置门（两门全绿方得开工）

### 3.1 门 A：本卷 K2 全绿（ADR-0150；ADR-0147 条 4.1）

| 判据 | 口径 | 本卷现状 |
| ---- | ---- | ---- |
| ① 页数守恒 | textfree 副本 `pdf_pages`＝原件 | 未测 |
| ② 页图同哈希 | 抽 ≥20 页＋异常页与原件一致；否则禁用回退 | 未测 |
| ③ 词级 token 覆盖 | 卷级中位：底本 ≥0.95、对校主本 ≥0.99 | 门槛已标定（底本 `vol1_1923_umich` 0.9828／`vol1_1923_princeton` 0.9974，**两本均在 V1.1**）；实测未跑 |
| ④ 无文本层残留 | `witness check <registry> --textfree _sources/critical/textfree` 不报 `E_WIT_RESIDUAL_TEXT` | 命令已实现（K1 验收 2026-12-23）；本卷未跑 |

* 本 lane **不含**卷级主见证本，不承担卷 I 的 K2 放行判据；本段 4 本有字副本只逐本记录覆盖率（79.0%／82.0%／抽样 83%／88%），均 ≥0.70，不触发 `<0.70` 排除规则；`vol1_1929_dli` 记 `text_layer=no` 与探测留证。

### 3.2 门 B：L1 内容形态（D-19）

| 判据 | 现状 |
| ---- | ---- |
| 契约／Schema／`content check` | 已落 |
| ≥4 页试金石 | 写卡时（02:44）无此目录；02:57 后落 `specs/001-critical-en-base-text/results/l1-trial/`（仅 README＋合成夹具＋工具日志，真实页试金石未交），L1 仍标“待执行” → **未过** |

**结论（写卡时 2026-12-24）**：门 A 未测、门 B 未过 → 不得开工；本卡不构成放行凭据。
**2026-12-29 追记**：两门均已过（见头部状态行证据）；本段按用户 2026-12-29 批准开批。

## 4 写域

| 路径 | 权限 | 说明 |
| ---- | ---- | ---- |
| `_sources/critical/ocr/<copy_id>/`（本 lane 5 个副本） | 写 | 副本中间物；ADR-0147 条 2.3 实路径 |
| `_sources/critical/textfree/**` | 只读 | 唯一渲染源；`vol1_1929_dli` 无文本层 → 按条 3.2 用原件并在批次日志声明 |
| `baseline/witnesses/textlayer/**` | **禁读禁写** | B 组硬隔离（条 5.1） |
| `results/001-lane-V1.2/` | 写 | 报告、批次日志、移交记录 |
| `baseline/transcription/vol1/` | **只读** | 副责无卷级台账写权（ADR-0147 条 1.3／条 2.3）；既成 11 行亦不得改 |
| `baseline/witnesses/vol1/` | **只读** | 副责不得开 C／D |
| `baseline/errata/shards/errata-vol01.jsonl` | **禁写** | 候选记录交 V1.1 汇合 |
| `en/`、`thorndike-core/`、`errata.jsonl`、`errata.md`、两份登记、001 四件套 | **禁写** | 主会话单点 |
| `rules/`、`zh/`、`sep-core/` | **禁写** | 冻结／无人写 |

### 4.1 2026-12-29 用户批准的两处写域修正

1. **渲染源统一**：`_sources/critical/**` 已随 ADR-0158 不存；渲染源改 `_sources/clean/<copy_id>.pdf`（唯一活动渲染正本），转写中间物落 `_sources/ocr/<copy_id>/`。上表 `_sources/critical/ocr/<copy_id>/` 读作 `_sources/ocr/<copy_id>/`。
2. **开轮次草稿子目录**：`baseline/transcription/vol1/md-draft/en/_rounds/<本 lane 5 个 copy_id>/**` 由**主会话**（非子代理）写，用于 ADR-0153 修订注要求的每轮 Markdown；`baseline/transcription/vol1/` 根下既有 `pages.jsonl`／`layout.jsonl` 仍**只读**，副责无卷级台账写权不变。

## 5 汇合点与角色

* **角色：副责**（`spec.md` §1.4；ADR-0147 条 1.3）。**B 段 5 本完成即移交**，之后不得开 C／D。
* **移交内容**：5 副本的 `pages`／`layout`／`paragraphs`／`content`／`characters`／`rounds`／`rounds-compare`／`recognition.tei.xml` 与批次日志；移交记录落 `results/001-lane-V1.2/handoff.md`，并注明 1929 两本已先行完成以便 D 组取默认正确文本。
* **汇合点在 V1.1**：卷 I 全 10 本 B 段齐后由 V1.1 开 C／D；E 由主会话装配。
* 本 lane 不设汇合点、不作卷级裁定、不签本卷门禁。

## 6 验收命令

| 判据 | 命令 | 现状 |
| ---- | ---- | ---- |
| 本 lane 副本页覆盖 100% | `cargo run --locked --release -- check transcription` | 命令可用；副责只验本 5 本行数 |
| 每页 ≥3 轮且共识 | `cargo run --locked --release -- rounds check <本 lane rounds 目录>` | 命令可用 |
| 差异候选（非登记） | `cargo run --locked --release -- errata check --file <候选 JSONL>` | 正式登记由 V1.1 写分片；`--shards` 未实现（ADR-0148 条 4.1） |
| 页级台账 | `cargo run --locked --release -- check pages` | 命令可用 |
| 越界检查 | `git status --porcelain` | 须只现本 lane 5 副本目录与 `results/001-lane-V1.2/` |

## 7 基准钉

| 项 | 值（写卡时实测，2026-12-24；只读命令 `git rev-parse`） |
| ---- | ---- |
| `HEAD` | `65e5fa4`（`65e5fa4d7760ceae268592769479616d962c245f`，2026-12-24 01:41:36 +0800） |
| `rules/00-book-project.md` SHA-256 | `ba5b168df33967fab84b2ccba89037423261472fbaec8cace85e0058272cb923` |
| `rules/layout.json` SHA-256 | `b39ab0cc3f55815e8e6294d66b48773bbfaba2008b0d5c81b99aa9f395bef6f3` |
| 附钉（只读参考）`baseline/sources.json` | `8572f24bab33343dcf8e2a6ecacd13ee634a1732891d228df60834c60c57c043` |
| 附钉（只读参考）`baseline/alt-sources.json` | `b0223203df4c2dd20878bcbb8b554dbc60e49bd1f29fc55a8992d68524b47ad1` |

* 冻结窗口内规则面与登记面只读（ADR-0147 条 5.2）；开批前按 `rules/00-book-project.md` §9.4 重钉。

## 8 回退

1. 作废本 lane 批次：删本段 5 副本 `_sources/critical/ocr/<copy_id>/` 与 `results/001-lane-V1.2/` 临时物；**不影响 V1.1 的卷级台账**（ADR-0147 回退条 2）。
2. 已移交者须向 V1.1 发撤回通知并在 `handoff.md` 记归因；若 1929 读法已入 D 组裁定，该批裁定按 `plan.md` §3 阶段 4 回退为 `unresolved`，不抹除历史。
3. 整体并行编排撤回：本卡随 `plan.md` §9 与八张 lane 卡撤销，卷 I 回落单会话串行。

## 9 声明与上报

* **未读见证本声明**：本 lane 全程不读、不写 `baseline/witnesses/textlayer/**`（ADR-0150 条 5.1）。
* 待上报：① 卷 I 门槛已标定但 A 轨未实测，③ 项无法判绿（判据本在 V1.1）；② L1 试金石未跑；③ `errata check --shards`／分片目录未就位；④ `vol1_1929_dli` 无文本层，D 组取默认文本时须以页图直读为准、不得引见证本。
