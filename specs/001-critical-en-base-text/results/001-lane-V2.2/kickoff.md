# 001 lane 开工卡 — V2.2（卷 II 副段）

| 字段 | 值 |
| ---- | ---- |
| lane | `V2.2` |
| 版本 | 卡 rev 0（2026-12-24；随 001 rev 9，依 `spec.md` §1.4、`plan.md` §9、ADR-0147 条 1.3／条 2.1、ADR-0150 条 1.5／条 4.6） |
| 日期 | 2026-12-24 |
| 状态 | **待开**（双前置门未过：本卷 K2 未执行、L1 试金石未过） |

## 1 承接卷与副本清单

* 承接：卷 II（1923 Macmillan 初版初印；印刷页 `vi + 1036`）**后 7 本对校**（无底本）。
* 排序口径：按 `baseline/alt-sources.json` 登记序续编（接 V2.1 第 8–14 位）。`sha256` 取登记值前 12 位；`pdf_pages` 取登记 `pages`。

| 序 | `copy_id` | role | sha256（前 12） | pdf_pages | 文本层 |
| -: | ---- | ---- | ---- | ----: | ---- |
| 8 | `vol2_1923_princeton` | alt | `5a3262809b98` | 1054 | yes（LuraDocument 2.68） |
| 9 | `vol2_1923_umich-39015019175507` | alt | `87833f4d830a` | 1056 | yes（PDFKit；页覆盖 80.4%，缺字 207 页） |
| 10 | `vol2_1923_zl-41d3531f` | alt | `41d3531fd4ff` | 1056 | yes（IA PDF） |
| 11 | `vol2_1923_zl-8630a075` | alt | `8630a075915d` | 1056 | yes（IA PDF） |
| 12 | `vol2_1923_zl-c28b08ae` | alt | `c28b08aee426` | 1056 | yes（IA PDF；1964 第六印） |
| 13 | `vol2_1923_zl-f79b2d45` | alt | `f79b2d457e3a` | 1054 | yes（LuraDocument 2.28） |
| 14 | `vol2_1929_arlima` | alt | `ab28dfb788c7` | 1054 | **no**（`macOS Quartz`；纯图像，不产见证本） |
| 合计 | 7 本 | 全 alt | — | **7,386** | 有字 6／无字 1 |

* **本 lane 独有 1929 订正二印**（`vol2_1929_arlima`，`Reprinted with corrections, August 1929`）：按 D-16／ADR-0145 它是卷 II 默认正确文本的来源，故本段 B 段产出直接决定主责 lane 能否开 D，**移交须优先**。
* 底本 `vol2_1923_dli` 与另 6 本对校由 `V2.1` 承接；本 lane 不写卷级台账、不写分片。

## 2 页读量与占比

| 项 | 值 |
| ---- | ---- |
| 卷级页读 | 卷 II 14,752 页图 ×3＝**44,256**（29.4%） |
| 本 lane 页读（§1.4 口径） | **22,128**（14.7%） |
| 本 lane 实算 | 7,386 页 ×3＝22,158（14.70%）；与均分口径差 30 页读 |
| 主段 `V2.1` 实算 | 7,366 页 ×3＝22,098（14.65%）；两段合计 44,256 ✅ |

## 3 双前置门（两门全绿方得开工）

### 3.1 门 A：本卷 K2 全绿（ADR-0150；ADR-0147 条 4.1）

| 判据 | 口径 | 本卷现状 |
| ---- | ---- | ---- |
| ① 页数守恒 | textfree 副本 `pdf_pages`＝原件 | 未测 |
| ② 页图同哈希 | 每副本抽 ≥20 页＋全部异常页与原件一致；否则禁用回退 | 未测 |
| ③ 词级 token 覆盖 | 卷级中位 ≥ **卷 II 门槛 0.95**（标定本 `vol2_1923_bedrosian` 中位 0.9899） | 门槛已标定；实测未跑 |
| ④ 无文本层残留 | `witness check <registry> --textfree _sources/critical/textfree` 不报 `E_WIT_RESIDUAL_TEXT` | 命令已实现（K1 验收 2026-12-23）；本卷未跑 |

* 判据只要求**卷级主见证本**达标（卷 II 为 `cross_witness` 主本，落在 V2.1）；本 lane 各副本覆盖率逐本记录、不作放行判据；任一本 <0.70 则该本不参与卷级判据、只记观测（条 4.5）。本段 6 本有字副本抽样页覆盖 80.4%–88%，均 ≥0.70。

### 3.2 门 B：L1 内容形态（D-19）

| 判据 | 现状 |
| ---- | ---- |
| 契约／Schema／`content check` | 已落（`contracts/content-forms.md`＋三份 Schema；CLI 已实现） |
| ≥4 页试金石 | 写卡时（02:44）无此目录；02:57 后落 `specs/001-critical-en-base-text/results/l1-trial/`（仅 README＋合成夹具＋工具日志，真实页试金石未交），L1 仍标“待执行” → **未过** |

**结论**：门 A 未测、门 B 未过 → 不得开工；本卡不构成放行凭据。

## 4 写域

| 路径 | 权限 | 说明 |
| ---- | ---- | ---- |
| `_sources/critical/ocr/<copy_id>/`（本 lane 7 个副本） | 写 | 副本中间物；ADR-0147 条 2.3 实路径 |
| `_sources/critical/textfree/**` | 只读 | 唯一渲染源（ADR-0150 条 3.1） |
| `baseline/witnesses/textlayer/**` | **禁读禁写** | B 组硬隔离（条 5.1） |
| `results/001-lane-V2.2/` | 写 | 本 lane 报告与批次日志 |
| `baseline/transcription/vol2/` | **只读** | 副责无卷级台账写权（ADR-0147 条 1.3／条 2.3） |
| `baseline/witnesses/vol2/` | **只读** | 副责不得开 C／D |
| `baseline/errata/shards/errata-vol02.jsonl` | **禁写** | 候选记录交主责 lane 汇合（ADR-0147 条 2.1） |
| `en/`、`thorndike-core/`、`errata.jsonl`、`errata.md`、两份登记、001 四件套 | **禁写** | 主会话单点 |
| `rules/`、`zh/`、`sep-core/` | **禁写** | 冻结／无人写 |

## 5 汇合点与角色

* **角色：副责**（`spec.md` §1.4；ADR-0147 条 1.3）。**B 段 7 本完成即移交**，之后不得开 C／D。
* **移交内容**：7 副本的 `pages`／`layout`／`paragraphs`／`content`／`characters`／`rounds`／`rounds-compare`／`recognition.tei.xml` 与批次日志；移交记录落 `results/001-lane-V2.2/handoff.md`。
* **汇合点在 V2.1**：卷 II 全 14 本 B 段齐后，由 `V2.1` 开 C／D；E 由主会话装配。
* 本 lane 不设汇合点，不作卷级裁定，不签本卷门禁。

## 6 验收命令

| 判据 | 命令 | 现状 |
| ---- | ---- | ---- |
| 本 lane 副本页覆盖 100% | `cargo run --locked --release -- check transcription` | 命令可用；副责只验本 7 本行数 |
| 每页 ≥3 轮且共识 | `cargo run --locked --release -- rounds check <本 lane rounds 目录>` | 命令可用 |
| 差异候选（非登记） | `cargo run --locked --release -- errata check --file <候选 JSONL>` | 正式登记须由 V2.1 写 `errata-vol02.jsonl`；`--shards` 未实现（ADR-0148 条 4.1） |
| 页级台账 | `cargo run --locked --release -- check pages` | 命令可用 |
| 越界检查 | `git status --porcelain` | 须只现本 lane 7 副本目录与 `results/001-lane-V2.2/` |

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

1. 作废本 lane 批次：删本段 7 副本 `_sources/critical/ocr/<copy_id>/` 与 `results/001-lane-V2.2/` 临时物；**不影响 V2.1 的卷级台账**（ADR-0147 回退条 2）。
2. 若已移交，须向 V2.1 发撤回通知并在 `handoff.md` 记归因；已入 `baseline/transcription/vol2/` 的行由主责 lane 按 `plan.md` §3 处理。
3. 整体并行编排撤回：本卡随 `plan.md` §9 与八张 lane 卡一并撤销，卷 II 回落单会话串行（14 本一次做完）。

## 9 声明与上报

* **未读见证本声明**：本 lane 全程不读、不写 `baseline/witnesses/textlayer/**`（ADR-0150 条 5.1）。
* 待上报：① 卷 II 门槛已标定但 A 轨未实测，③ 项无法判绿；② L1 试金石未跑；③ `errata check --shards`／分片目录未就位，副责候选只能以非登记文件过渡。
