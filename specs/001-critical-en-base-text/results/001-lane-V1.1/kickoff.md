# 001 lane 开工卡 — V1.1（卷 I 主段）

| 字段 | 值 |
| ---- | ---- |
| lane | `V1.1` |
| 版本 | 卡 rev 0（2026-12-24；随 001 rev 9，依 `spec.md` §1.4、`plan.md` §9、ADR-0147 条 1／条 2／条 4、ADR-0150 条 4.5／条 4.6） |
| 日期 | 2026-12-24 |
| 状态 | **已开（2026-12-29）** — 双前置门已过：门 A 卷 I K2 全绿（`results/001-k2/2026-12-24-k2-vi-i-ii.md`：底本 0.9564≥0.95／对校 0.9946≥0.99）；门 B L1 按 D-20 收口（2026-12-24）。执行口径见 `transcription-plan.md`、调用台账见 `batch-log.md`。下表“未开”字样为 2026-12-24 写卡时原貌，不改写。 |

> **2027-01-01 门 B 状态追记**：门 B 原放行依据 D-20（L1 收口）已于 2026-12-30 被 D-24 撤销，L1 现为**重开**、L2–L4 恢复随 B／E／F 执行（未完成）。`transcription-plan.md` 已废止“正常页预填 `not_applicable`”口径，改为逐页判定、疑遇即 `pending` 建账。L1 放行门条文（任务书 R-26“未过 L1 不得开 lane”）与 `plan.md` §2.7／§9.3“K2 全绿即开 lane”的表述冲突已登记待用户裁定（见 `../2027-01-01-backfill-and-hyphen-closure.md`）；裁定前本 lane 对内容形态页一律从严建账上报，不沿用 D-20 豁免。

## 1 承接卷与副本清单

* 承接：卷 I（*A History of Magic and Experimental Science, Volume I: During the First Thirteen Centuries of Our Era*，1923 Macmillan 初版初印；印刷页 `xl + 835`）**前 5 本**＝底本 1＋对校 4。
* 排序口径：底本置首，其余按 `baseline/alt-sources.json` 登记序。`sha256` 取登记值前 12 位；`pdf_pages` 取登记值。

| 序 | `copy_id` | role | sha256（前 12） | pdf_pages | 文本层 |
| -: | ---- | ---- | ---- | ----: | ---- |
| 1 | `vol1_1923_umich` | base | `c67286b43681` | 886 | yes（PDFKit；页覆盖 83.3%，缺字 148 页；**卷 I 底本主见证**，门槛 0.95） |
| 2 | `vol1_1923_bedrosian` | alt | `9786418c082a` | 868 | yes（Google Books；抽样 96%） |
| 3 | `vol1_1923_bwb-c0abp560` | alt | `a4a0b67d5364` | 888 | yes（IA PDF；1875px） |
| 4 | `vol1_1923_northeastern` | alt | `130a7206ff48` | 888 | yes（IA PDF；现代重印，645px 低清） |
| 5 | `vol1_1923_princeton` | alt | `a473950937f6` | 886 | yes（IA PDF；**卷 I 对校主见证**，门槛 0.99，中位 0.9974） |
| 合计 | 5 本 | base 1／alt 4 | — | **4,416** | 5 本均有文本层 |

* 底本 `vol1_1923_umich` 为 2026-12-21 替换件：扫描页 47＝印刷页 1、881＝印刷页 835，偏移恒定 46（`baseline/sources.json` 卷 I `verification.notes`）；本文件为本机 PDFKit 重包件，哈希记派生字节。
* 另 5 本（`umich-39015004052919`、`umich-39015019194565`、`zl-71cc84ad`、`1929_dli`、`1929_zl-a67d0506`）由 `V1.2` 承接；**1929 订正二印（D-16 默认正确文本来源）在 V1.2**，其 B 段未移交前本 lane 不得开 C／D。

## 2 页读量与占比

| 项 | 值 |
| ---- | ---- |
| 卷级页读 | 卷 I 8,862 页图 ×3＝**26,586**（17.6%；八卷第二重） |
| 本 lane 页读（§1.4 口径） | **13,293**（8.8%） |
| 本 lane 实算 | 4,416 页 ×3＝13,248（8.79%）；与均分口径差 45 页读（本段页数全为偶数，13,293 无法由副本精确组合） |
| 副段 `V1.2` 实算 | 4,446 页 ×3＝13,338（8.85%）；两段合计 26,586 ✅ |

## 3 双前置门（两门全绿方得开工）

### 3.1 门 A：本卷 K2 全绿（ADR-0150；ADR-0147 条 4.1）

| 判据 | 口径 | 本卷现状 |
| ---- | ---- | ---- |
| ① 页数守恒 | textfree 副本 `pdf_pages`＝原件 | 未测 |
| ② 页图同哈希 | 每副本抽 ≥20 页＋全部异常页与原件一致；否则禁用回退 | 未测 |
| ③ 词级 token 覆盖 | 卷级中位：**底本 ≥0.95**（标定本 `vol1_1923_umich` 中位 0.9828）**且对校主本 ≥0.99**（`vol1_1923_princeton` 中位 0.9974） | 门槛已标定；实测未跑 |
| ④ 无文本层残留 | `witness check <registry> --textfree _sources/critical/textfree` 不报 `E_WIT_RESIDUAL_TEXT` | 命令已实现（K1 验收 2026-12-23）；本卷未跑 |

* 卷 I 两本主见证**均在本 lane**（底本＋princeton），故本卷 K2 卷级判据由本段副本承担；`V1.2` 5 本只逐本记录覆盖率（两本 PDFKit 重包件页覆盖 79.0%／82.0%，均 ≥0.70；`vol1_1929_dli` 无文本层，不产见证本）。

### 3.2 门 B：L1 内容形态（D-19）

| 判据 | 现状 |
| ---- | ---- |
| 契约／Schema／`content check` | 已落（`contracts/content-forms.md`＋三份 Schema；CLI 已实现） |
| ≥4 页试金石 | 写卡时（02:44）无此目录；02:57 后落 `specs/001-critical-en-base-text/results/l1-trial/`（仅 README＋合成夹具＋工具日志，真实页试金石未交），L1 仍标“待执行” → **未过** |

**结论（写卡时 2026-12-24）**：门 A 未测、门 B 未过 → 不得开工；本卡不构成放行凭据。
**2026-12-29 追记**：两门均已过（见头部状态行证据）；本 lane 已开；B0 批（扫描页 47–57，印刷 1–11）第三读裁定已于 2026-12-29 获用户全部批准（见 `2026-12-29-b0-third-read-adjudication.*`、`batch-log.md` §B0.7）。

## 4 写域

| 路径 | 权限 | 说明 |
| ---- | ---- | ---- |
| `_sources/critical/ocr/<copy_id>/`（本 lane 5 个副本） | 写 | ADR-0147 条 2.3 实路径 |
| `_sources/critical/textfree/**` | 只读 | 唯一渲染源（ADR-0150 条 3.1） |
| `baseline/witnesses/textlayer/**` | **禁读禁写** | B 组硬隔离（条 5.1） |
| `baseline/transcription/vol1/` | 写（**追加，不覆盖**） | 现 `pages.jsonl`／`layout.jsonl` 各 11 行（000 试点＋H1 2026-12-21 溯源核订产物），属既成台账；本 lane 只追加，旧 11 页按 rev 5 重做（见下） |
| `baseline/witnesses/vol1/` | 写 | `variants.tei.xml`／`variants.jsonl`／`summary.md`（C／D） |
| `baseline/witnesses/textlayer-diff/vol1.jsonl` | 写 | 仅 C／D |
| `baseline/errata/shards/errata-vol01.jsonl` | 写 | 号段续 `E-0014` 后按 `E-1001` 起新号（ADR-0148 条 2.2／2.5）；目录未建 |
| `results/001-lane-V1.1/` | 写 | 报告、批次日志、门禁输出 |
| `en/`、`thorndike-core/`、`errata.jsonl`、`errata.md`、两份登记、001 四件套 | **禁写** | 主会话单点；`en/Volume_I.../01_Introduction.md` 试点页归并属 E0，不在本 lane |
| `rules/`、`zh/`、`sep-core/` | **禁写** | 冻结／无人写 |

* **旧 11 页（印刷页 1–11）重做**：按 2026-12-23 裁定（提案 §0 第 2 项、§7 第 2 条）排入本 lane，须补版式结构分析＋≥3 轮＋ALTO＋内容形态登记，产物**追加**入 `baseline/transcription/vol1/`，不改写 H1 报告与既有 11 行读法。

## 5 汇合点与角色

* **角色：主责**（`spec.md` §1.4；ADR-0147 条 1.3）。卷 I 的 C／D／E 汇合点**唯一**落在本 lane。
* **前置移交**：`V1.2` 完成其 5 本 B 段后移交；本 lane 须待卷 I 全 10 本 B 段齐方可开 C。
* **E 装配**：由主会话按卷流水装配 `en/`（ADR-0147 条 1.5）；E0 试点归并亦归主会话。
* **并发约束**：卷 I 的 C／D 同一时刻只有一个写者；提交按卷域分批。

## 6 验收命令

| 判据 | 命令 | 现状 |
| ---- | ---- | ---- |
| 页覆盖 100% | `cargo run --locked --release -- check transcription` | 命令可用 |
| 每页 ≥3 轮且共识 | `cargo run --locked --release -- rounds check <本卷 rounds 目录>` | 命令可用 |
| 差异登记 | `cargo run --locked --release -- errata check --file baseline/errata/shards/errata-vol01.jsonl` | `--shards`／`render --merge` **未实现**（ADR-0148 条 4.1–4.2）；过渡期按 `--file` |
| 页级台账 | `cargo run --locked --release -- check pages` | 命令可用 |
| 越界检查 | `git status --porcelain` | 须只现本卷域；`en/`（含 E0 试点文件）、`thorndike-core/`、登记面零改动 |
| （门 A 凭据） | `cargo run --locked --release -- witness check <registry> --textfree _sources/critical/textfree` | 主会话跑并交付，不属本 lane 自验 |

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

1. 作废本 lane 批次：删本段 5 副本 `_sources/critical/ocr/<copy_id>/` 与 `results/001-lane-V1.1/` 临时物；`baseline/transcription/vol1/` 只撤本 lane 追加行，000 试点／H1 既有 11 行**不得删改**。
2. 本卷分片只回退本 lane 追加行；他人行不得重写（ADR-0148 条 1.4）。
3. 若已闭合，卷级台账按 `plan.md` §3 阶段 2／3 整卷重做并记归因；已闭合卷不回炉（ADR-0147 回退条 1）。
4. 整体并行编排撤回：本卡随 `plan.md` §9 与八张 lane 卡撤销，卷 I 回落单会话串行。

## 9 声明与上报

* **未读见证本声明**：本 lane B 段不读、不写 `baseline/witnesses/textlayer/**`（ADR-0150 条 5.1）。
* 待上报：① 卷 I 门槛已标定但 A 轨未实测，③ 项无法判绿；② L1 试金石未跑；③ `errata check --shards`／`baseline/errata/shards/` 未就位；④ 旧 11 页重做与 `baseline/transcription/vol1/` 既有行的归并口径须由主会话确认（E0 范围）。
