# 六轴独立质量工序规格（本书版）

**Spec ID**：`060-six-axis-quality-gates`｜**日期**：2026-12-17｜**状态**：已复刻、判据表就位；执行待中文翻译恢复（T0 未开工）

> 本规格复刻自 SEP-CN `specs/060-six-axis-quality-gates/spec.md`（commit `86517e62b68b7cd89c7188f86c5111c8e82ea467`，BSD-2-Clause，归属见 `NOTICE`），按《A History of Magic and Experimental Science》项目适配。目录编号 060 沿用 SEP-CN 原号，以使继承规则 `rules/04-translation-workflow.md` 的既有引用（`specs/060-six-axis-quality-gates/checklists/q1-cite.md` … `q6-punct.md`）直接可解析。适配偏差与来源哈希见 `results/2026-12-17-replication-record.md`。
>
> 意义：`rules/04-translation-workflow.md` 明确六轴分别是“引文锁定、逻辑一致性、语法、语域、计量、标点”的独立工序；本规格提供判据全文、任务清单与试金石制度。

## 1 方向声明（`rules/08-intent-first.md` §1）

| 字段 | 内容 |
| ---- | ---- |
| 意图复述 | 用户要求复核 SEP-CN 规则与流程的适配情况，并全面复刻 SEP-CN 的六轴任务清单与试金石。 |
| 目标 | ① 把六轴判据表（q1–q6）以本书适用的形态落成 `checklists/` 六文件；② 给出本书的六轴 `tasks.md` 任务清单与 `plan.md`；③ 复刻试金石制度（ADR-0039 §10）与 SEP-CN 试金石经验，形成本书 `trial.md`；④ 不伪造本仓实测数据。 |
| 非目标 | 不实施六轴工具代码（Rust 化另立工具任务，见 §12）；不开工 T0 全量扫描；不改 `en/`、`zh/`、`baseline/sources.json`、`baseline/transcription/`；不修改 SEP-CN；不进行中文翻译。 |
| 验收判据 | ① 六个判据表文件在 `specs/060-six-axis-quality-gates/checklists/` 就位且与 SEP-CN 条款号 C/L/G/R/M/P 一一对应；② `rules/04` 的判据引用路径可解析；③ `thorndike check doc-size` 对新增 Markdown 为 0 error；④ 复刻记录写明来源钉、改动与未建承载体。 |
| 作废条件 | 发现虚构本仓实测基线、伪造试金石结果、擅改判据编号或删除 SEP-CN 来源归属；任一即作废重做。 |
| 约束与代价 | 中文翻译暂停中，本书 `zh/` 仅有章节骨架，无中译文；因此判据表只能作为“待执行”的规格落地，不能产出实际六轴结果。 |
| 适用规范基线 | ISO 5060:2024、ISO 690:2021、ISO 24229、ISO 80000-1:2022、ISO 24617-8/-11/-12、GB/T 15834-2011、GB/T 15835-2011、GB 3100/3101/3102、GB/T 7714-2025、GB/T 19682-2005、GB/T 7408.1、CY/T 266-2023、CY/T 154-2017、CY/T 170、CY/T 171、CY/T 121、CY/T 122、CY/T 123、ISO 17100:2015、ISO 18587:2017、ISO 704:2022。版本与登记以 `rules/standards.json` 为唯一事实源。 |

## 2 状态机位次与命名

本仓状态机按 `rules/00-book-project.md` §5.2（自 `rules/04-translation-workflow.md` 继承并适配）：

```text
pending → cleared → ex-04_checked → tr-02_checked → tr-03_checked → tr-04_checked
→ rv-01_checked → rv-02_checked
→ rv-03_checked → rv-04_checked → rv-05_checked → rv-06_checked → rv-07_checked → rv-08_checked
→ rv-09_checked → sg-01_checked → sg-02_checked → sg-03_checked → done
```

六轴与旧轴标（`rules/naming.json`，ADR-0080）：

| 轴标（判据表名） | 本仓状态名 | 轴 |
| ---- | ---- | ---- |
| q1_cite | `rv-03_checked` | 引文锁定 |
| q2_logic | `rv-04_checked` | 逻辑一致性 |
| q3_grammar | `rv-05_checked` | 语法 |
| q4_register | `rv-06_checked` | 语域 |
| q5_measure | `rv-07_checked` | 计量 |
| q6_punct | `rv-08_checked` | 标点 |

轴标 `q1`–`q6` 仅作判据表与凭据的轴标签使用，**不作状态节点 id**（承 ADR-0080）。`sg-03` 终审仍须用户显式指定（ADR-0054）。

## 3 六轴在本书流程中的现状

| 轴 | 判据全文 | 现行工具承载（本仓） | 状态 |
| ---- | ---- | ---- | ---- |
| q1 引文 | `checklists/q1-cite.md`（C-1…C-8） | 可移植 SEP-CN Rust `checks/cite.rs`（适配本书 `en/` 输入）；本仓尚未移植 | 判据已就位，工具待移植 |
| q2 逻辑 | `checklists/q2-logic.md`（L-1…L-12） | 可移植 SEP-CN Rust `checks/logic.rs`；本仓尚未移植 | 同上 |
| q3 语法 | `checklists/q3-grammar.md`（G-1…G-19） | 可移植 SEP-CN Rust `checks/grammar.rs`＋`prose.rs`；本仓尚未移植 | 同上 |
| q4 语域 | `checklists/q4-register.md`（R-a…R-g） | SEP-CN 亦无独立定档器；可移植 `qchain.rs` 编排，定档仍人审；本仓尚未移植 | 同上 |
| q5 计量 | `checklists/q5-measure.md`（M-1…M-10） | 可移植 SEP-CN Rust `checks/measure.rs`；单位表随工具另立；本仓尚未移植 | 同上 |
| q6 标点 | `checklists/q6-punct.md`（P-1…P-21） | 可移植 SEP-CN Rust `checks/punct.rs`；现行 `thorndike check quotes`（`quotes.rs`）承担 P-8 一部分并过渡 | 同上 |

现行 `thorndike-core` 的 `sources`、`summary`、`doc-size`、`junk`、`pages`、`transcription`、`repo`、`all` 属结构门与转写门，**不属六轴**，仍按 `thorndike-core/README.md` 执行。六轴为译文质量工序，须在中文翻译恢复后执行。

## 4 六道工序规格摘要

| 工序 | 对象 | 核心判据 | 凭据 | 首期门禁 |
| ---- | ---- | ---- | ---- | ---- |
| q1 `rv-03_checked` | 全部带引号直引（引块、行内、脚注） | C-1 完备；C-2 字段；C-3 原文；C-4 英文呈现；C-4b 禁止代造；C-6 出处；C-7 守恒；C-8 中典原文 | `cite-manifest.json`（逐条含语种、原文、英文、anchor、hash、verdict、reviewer） | 首期告警；T1 起 C-1／C-2／C-6／C-7 硬拦；C-3／C-4 缺签字视为未完成 |
| q2 `rv-04_checked` | 每句命题骨架（谓词-论元-算子） | L-1 命题数；L-2 角色；L-3 量词辖域；L-4 否定辖域；L-5 条件方向；L-6 模态强度；L-7 态度；L-8 预设；L-12 病句 | `logic-skeleton.jsonl` | 首期告警；L-1／L-3／L-4／L-5／L-6 可升硬（T2） |
| q3 `rv-05_checked` | 译文每句（引文外、代码、公式、书目外） | G-1…G-8 句法；G-9…G-16 反欧化；G-17…G-19 和制汉语 | `grammar-report.json` | 首期告警；T2 起三型机检可判子集硬拦 |
| q4 `rv-06_checked` | 语域档位与语气（引文等除外） | R-a 定档；R-b 漂移；R-c 语气；R-d 文言残留；R-e 口语方言；R-f 称谓；R-g 样章 | `register-report.md` | 首期告警；T2 起 R-a 缺失、R-d 未处置硬拦 |
| q5 `rv-07_checked` | 量值-单位对、数值范围、货币、日期、修约 | M-1…M-10 | `measure-manifest.json` | T1 起 M-1／M-2／M-4 硬拦；M-3/M-9 对齐 CY/T 266 |
| q6 `rv-08_checked` | 正文标点（不含代码、公式、URL、书目、引文内部） | P-1…P-21（GB/T 15834 十七种＋邻接空格＋检则） | `punct-report.json` | T1 新件硬拦；T2 存量清零后全库硬拦；T3 入 CI |

共同纪律：

* **机检为筛、人审为判**（ADR-0070）：任何机检全绿不得作“已合格”表述；裁判留 actor 与凭据。
* **裁决须有据**：每条 `verdict` 须有依据、日期与 reviewer；同人／同源须披露，不得伪装独立（ADR-0103）。
* **禁止静默改写**：修改须逐处人审执行，禁机械批量替换（`rules/04`、`rules/05`）。
* **语义类不可机判**：q2 逻辑实质、q3 第一层、q4 语域好坏不伪造机检；不可判项标 `unformalized`。

## 5 顺序依赖（五条，不可换位）

1. **q1 引文先于 q2 逻辑**：引文命题不属译者责任，先锁 hash，q2–q6 不得改引文内部（P30：引文 hash 在 q2–q6 出口守恒；见 `rules/axioms.json`）。
2. **q2 逻辑先于 q3 语法**：“说什么”先于“说得对不对”。
3. **q3 语法先于 q4 语域**：ISO 5060 的 Style 以语法可接受为前提。
4. **q5 计量先于 q6 标点**：量值形态牵动连接号与空格。
5. **q6 标点先于 rv-09 三校**：`rv-09` 只留结构与交付格式。

> P30／P32 是继承 `rules/axioms.json` 的公理编号：P30＝引文锁定先于语法、引文 hash 在 q2–q6 出口守恒；P32＝q 链重入上限 1（同一件同一轮第二次退回按 rework 登记 Critical）。二者在本书只作判据参照，状态机仍以 `rules/00-book-project.md` §5.2 为准。

## 6 全量回炉与迁移（本书版）

本仓 `zh/` 在 2026-12-16 用户的翻译暂停决定后仅保留骨架（无中译正文），故**当前无存量译文需要回炉（0 件）**。中文翻译恢复后，按以下规则执行：

* 回退目标态为 `rv-02_checked`（承 ADR-0043 全量回退；steps 留史，不得静默清空）。
* q 链内发现问题按三层落位：本工序可外科式修者就地修；涉及命题内容者退回 q2；涉及重译或术语者退回 `rv-02_checked`／`tr-02` 并 `changes:` 登记。
* **q 链重入上限 1**：同一件同一轮第二次退回按返工登记（P32：同一件同一轮第二次退回按 rework 登记 Critical；见 `rules/axioms.json`）。
* q1 引文 hash、q5 量值清单 hash 在 q6 出口各核一次，不守恒即硬失败（“六类不得互相侵蚀”）。
* 禁止以 `clear` 或机械批量替换代替定点修复；回退凭证写入任务 `steps` 与 `evidence`。

## 7 试金石（详见 `trial.md`）

* 制度依据：`rules/08-intent-first.md` §10（ADR-0039）——大规模采用新手段前先在小样本（≥3 件）试金石＋回源定性＋论证留痕；样本不过即停。
* SEP-CN 原项目固定第一梯队 3 件（`adorno`、`abduction`、`aesthetics-existentialist`）及其经验（G1–G6）只作**制度与方法参照**，不移植为本仓试金石。
* 本仓试金石：**当前无法执行**（`zh/` 无中译文）。名单须在中文翻译恢复后、由 T0 全量扫描从本书自己的 `zh/` 语料选定，并经用户裁定；不得沿用 SEP-CN 条目。
* 试金石纪律（承 SEP-CN）：只生成清单与拦截分布，不填写 verdict，不推进任务状态；gate 拦截未裁定项属预期；人工裁定成本须给上下估。
* `specs/001-critical-en-base-text/plan.md` 的“3 页试金石”属原文转写试金石，与本六轴试金石不是同一对象。

## 8 数据、工具与承载体（本仓 Rust 路线）

本仓用户全局要求与 `rules/05/rust-engineering.md`、ADR-0102 均要求 Rust 化并禁止 `unsafe`。SEP-CN 的六轴工具已全 Rust 化（`sep-core/src/axis.rs`、`qchain.rs`、`checks/{cite,logic,grammar,measure,punct,prose,style}.rs`；2026-12-19 评估确认；BSD-2-Clause，归属见 `NOTICE`）。路线（ADR-0132）：**复用并适配移植 SEP-CN 的 Rust 实现**至 `thorndike-core`（或独立 crate），不复制 SEP-CN 的 Python 历史工具。适配面为输入源（本书为 `zh/` 译文与 `en/` 转写／扫描页锚，无 `html/`／`yuanwen`）与命名映射（`rv-03_checked`…`rv-08_checked`）；移植须保留来源钉、差异记录与测试，并经 ≥3 件试金石（`rules/08-intent-first.md` §10）。

| 移植／适配件 | 内容 | 说明（SEP-CN 来源） |
| ---- | ---- | ---- |
| 共享库 | 保护域掩码（代码/公式/URL/引文/书目）、散句与段落块、直引抽取、语种判定（BCP 47）、目标枚举 | 对应 SEP-CN `axis.rs`；必须加单测 |
| q1 引文 | 清单骨架生成、字段完整性、hash 守恒、anchor 校验 | 对应 `checks/cite.rs`；`cite_manifest` |
| q2 逻辑 | 骨架清单生成、算子词配对初筛、`gate` 覆盖率检查 | 对应 `checks/logic.rs`；`logic-skeleton.jsonl` |
| q3 语法 | 启发式三型＋反欧化阈值（见 q3 §3.1）＋日源词表 | 对应 `checks/grammar.rs`＋`checks/prose.rs`；治理白名单防误判 |
| q4 语域 | 逐节定档骨架、文言/口语/称谓候选 | 定档仍人审；可复用 `qchain.rs` 编排；样章基准 |
| q5 计量 | 单位白名单、空格、同量集合、数值范围 | 对应 `checks/measure.rs`；条款-正则映射 |
| q6 标点 | 十七种标点机检子集、配对、邻接 | 对应 `checks/punct.rs`；与现行 `quotes.rs` 的关系：并入或薄壳 |
| 编排器 | `qchain`：六器顺序汇总，不写状态、不裁判 | 对应 `qchain.rs`；与 `rules/04` 对齐 |
| 数据表 | 单位表、日源词表、语域候选词表、标点条款表 | 落点与格式在工具规格中另定；变更走 ADR；不照搬 SEP-CN `tools/data/` |

注：现行 `thorndike-core` 的 `quotes.rs` 已实现 zh 弯／直／直角引号与成对检查（q6 P-8 的一部分）；保留其作为结构门，q6 工具落地时按 q6 §3 的迁移原则收口，避免双判。

## 9 度量与差错率口径

| 口径 | 用途 | 计算 |
| ---- | ---- | ---- |
| CY/T 266-2023 | 对外出版质量口径（终审验收） | 差错数÷总字数 ≤ 万分之一；Critical 不计入容差、一票否决 |
| ISO 5060／MQM | 过程度量与工具校准 | 按七维分别计错误数与严重度，用于六类分布趋势，不替代 CY/T 口径 |
| 本规格增补 | 每类三指标：命中率、误报率、返工率 | 首轮 T0 跑出基线值，之后按批比较 |

差错口径与 `rules/04-translation-workflow.md` 的“复核独立性与问题分级”保持一致（Critical／Major／Minor；Critical 不得带入 done）。

## 10 标准基线与研读

标准登记的唯一事实源为 `rules/standards.json`（继承 SEP-CN）；本规格按下表引用：

| 领域 | 标准／依据 | 用途 |
| ---- | ---- | ---- |
| 译文质量 | ISO 5060:2024 | 六轴界分与过程度量；Style 以语法可接受为前提 |
| 引文 | ISO 690:2021、ISO 24229、GB/T 7714-2025 5.1 | 引文原语保留、转写登记、按语种著录 |
| 语法 | CY/T 266-2023 表 1、ISO 24617-8/-11/-12、GB/T 1.1-2020、ISO 5060 Grammar | 句法差错、篇章关系、量化标注 |
| 标点 | GB/T 15834-2011、CY/T 154-2017、CY/T 122-2015、CY/T 266-2023 表 2 | 十七种标点、中西文间空格、省略号 |
| 计量 | GB 3100／3101／3102、ISO 80000-1:2022、SI Brochure 第 9 版、GB/T 15835-2011、GB/T 8170、GB/T 7408.1 | 单位、数值、数字形态、修约、日期 |
| 流程 | ISO 17100:2015、ISO 18587:2017、GB/T 19363.1-2022、GB/T 40036-2021、CY/T 266-2023 | 校译独立、译后编辑、编校差错率 |
| 术语 | ISO 704:2022、ISO 1087:2019、ISO 10241-1:2011、GB/T 10112-2019、GB/T 44227-2024 | 术语与概念工作 |

规范基线研读（2026-12-17 继承 SEP-CN 核证）：《通用规范汉字表》为国务院 2013-06-05 成文、2013-08-19 发布，国发〔2013〕第 23 号，主表 8105 字；未检索到名为“现代汉语语法标准”的国家标准，q3 第一层不得虚称该标准名。

## 11 风险与防线

| 编号 | 风险 | 防线 |
| ---- | ---- | ---- |
| R1 | 六轴互相侵蚀（“语法校时顺手改标点”） | 判据所有权分表；q1 引文 hash、q5 量值 hash 在 q6 出口守恒；越界即硬失败 |
| R2 | 语法与语域边界模糊 | 按 ISO 5060 定义切割：语法＝无可争议的对错；语域＝合法但不合规范 |
| R3 | “公理化”滑向伪形式化或可写 oracle | 骨架只登记可判项；不可判项标 `unformalized`；LLM 只产候选；判官只读 |
| R4 | 全量回炉污染主干 | 分支内跑；合回前质量门全 pass；禁在主干直接批量改 |
| R5 | 判据膨胀使工具成为新 oracle | 每条升门判据填四件套（机检谓词、预期命中数、幂等证明、一行回退） |
| R6 | 全量回炉拖垮进度 | 分批＋试金石＋每批收口；未清零不宣布完成 |
| R7 | 标准换代导致判据过期 | `rules/standards.json` 登记复审日期；引用条款前重核 |
| R8 | 六类评审同源盲区 | 六类裁判不得全为 draft actor；单会话形态冷置并留痕 |
| R9 | 无中译时误把 SEP-CN 的实测数当本书基线 | 判据表 §0 已显式标注“非本仓实测”；T0 前不得引用为本书证据 |
| R10 | 未落地机检被误当已落地 | 本规格 §3 逐轴标“待建”；T0 前只按人审判据 |

## 12 实施路线（四阶段，本书版）

| 阶段 | 内容 | 收口判据 | 当前状态 |
| ---- | ---- | ---- | ---- |
| 复刻 T 负一 | 判据表六件、规格、计划、任务清单、试金石制度、复刻记录 | 文件就位；`thorndike check doc-size` 0 error | **2026-12-17 完成；2026-12-19 同步上游 T1 修订** |
| T0 摸底 | 移植 SEP-CN Rust 六轴工具（ADR-0132）落地（或先以人审）；六类全库扫描出数，不拦提交 | 六类各出命中数与误报样本；`check repo` 全绿 | 待翻译恢复后批准 |
| T1 新件 | 新译章走完整 rv-03–rv-08；机检硬拦项按各判据档位 | 试金石 3 件走通；新件 q 链 pass 率可核 | 待定（SEP-CN 已于 2026-12-17 启用，本仓未启） |
| T2 存量 | 按卷／章回炉；机检类清零后升硬 | 每类“残余 0 或全部登记豁免” | 待定 |
| T3 固化 | 六轴工具进入 `thorndike check` 与 CI；规则定稿 | CI 全绿；规则、状态机与工具同步 | 待定 |

## 13 待裁事项（需用户逐项定）

1. **语域样章基准**：`baseline/register-baseline.md` 选哪 3–5 段作全书标尺。
2. **逻辑骨架金样本**：`baseline/logic-baseline.jsonl` 由谁标、是否接受“先 100 句试标再扩至 500”。
3. **换算口径**：原书英制与历史单位是否一律加公制括注，或仅首次出现加注。
4. **日源词清单规模**：先以《现代汉语词典》第 7 版收录为“定型”唯一判据，还是另建人工审定表。
5. **q 链重入上限**：确认“同一轮 1 次”是否足够。
6. **六轴工具移植**（ADR-0132 已定路线：复用 SEP-CN Rust 实现）：排在翻译恢复之前还是之后；并入 `thorndike-core` 或独立 crate（另立移植任务卡）。
7. **原文补齐边界**：`verifiable` 是否只覆盖有通行定本的古典与经典著作，现代外文著作一律按 `unavailable`。
8. **引文承载形态**：补入原文与英译是否统一方括号 `[…]`，原文是否入脚注。
9. **术语级括注范围**：全部术语首现括注，还是只对“首现且可能歧义”的术语。

已落地、不再待裁：**规则接入（原第 10 项）**——ADR-0127 第 11 条已在 `rules/00-book-project.md` §5.2 写入六轴判据表路径与试金石指针；ADR-0128 的二次再基线不改变该指针。

## 14 复刻偏差（摘要，详见 `results/2026-12-17-replication-record.md`）

1. **路径**：沿用 `specs/060-six-axis-quality-gates/`，使 `rules/04` 既有引用可解析。
2. **状态名**：以本仓 `rv-03_checked`…`rv-08_checked` 为主；`q1`–`q6` 仅作轴标；旧名映射写入每表页首。
3. **原文来源**：SEP-CN 的 `yuanwen`／`html/` 换为本书 `en/` 转写与 `_sources/` 扫描页图（读只读）；锚点换为 `en/<卷>/<章>.md#<!-- p.N -->`、`[^fn<页>-<序>]`。
4. **SEP 实测数字**：原项目 2417 文件、34458 片段、0.91%、1.27 万等只标为参照，不充本仓基线。
5. **工具**：不复制 SEP-CN Python 工具；本仓 Rust 待建，不虚称已实现。
6. **试金石**：不移植 SEP-CN 条目；本仓名单待翻译恢复后自制。
7. **缺失基准**：`ja-loanwords.json`、`register-baseline.md`、`logic-baseline.jsonl`、`units.json`、`punct-rules.json` 等本仓未建，列入待办。
8. **2026-12-19 同步上游 T1 修订**：q1 C-6 自动对齐候选、q5 误报排除、q6 ISBN／页码豁免、plan／tasks 的 T1 状态（SEP-CN 2026-12-17 启用）；上游实测数据不充本仓证据。上游 060 的 `verification.md`、`triple-proofreading.md`、`naming-best.md`、`naming-proposal.md` 未复制，仅作参照（R7）。

## 15 证据清单

| 证据 | 位置 |
| ---- | ---- |
| 六轴判据全文 | `checklists/q1-cite.md` … `checklists/q6-punct.md` |
| 任务清单 | `tasks.md` |
| 实施计划 | `plan.md` |
| 试金石制度与记录 | `trial.md` |
| 复刻来源钉与偏差 | `results/2026-12-17-replication-record.md` |
| 继承规则引用 | `rules/04-translation-workflow.md` 六轴独立质量工序节；`rules/00-book-project.md` §5.2 |
| 规则基线 | `rules/standards.json`；`rules/adr/0079-六轴独立质量工序与状态机v3.md`（继承；再基线见 ADR-0127／0128） |
| SEP-CN 原文件 | SEP-CN commit `86517e62b68b7cd89c7188f86c5111c8e82ea467` 的 `specs/060-six-axis-quality-gates/` |
