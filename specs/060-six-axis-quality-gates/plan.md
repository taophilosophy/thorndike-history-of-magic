# 实施计划：六轴独立质量工序（本书版）

* 对应规格：`spec.md`；任务清单：`tasks.md`；判据全文：`checklists/q1-cite.md` … `q6-punct.md`；试金石：`trial.md`
* 本文件复刻自 SEP-CN `specs/060-six-axis-quality-gates/plan.md`（commit `86517e62b68b7cd89c7188f86c5111c8e82ea467`）并按本书适配；2026-12-19 同步上游 T1 修订（ADR-0132）。
* 完成判据是 `tasks.md` 全部 pass（`rules/08-intent-first.md` §4）；不以“文档已写”作完成证据。

## 1 目标态与边界

| 项 | 内容 |
| ---- | ---- |
| 目标态 | 六轴判据、任务与试金石制度就位（本轮完成）；中文翻译恢复后，走完 rv-03–rv-08 以达 `sg-02_checked`；`sg-03` 仍按 ADR-0054 需用户另行指定 |
| 适用范围 | 仅本书 `zh/` 译文；`en/` 原文与 `baseline/` 台账不属本工序对象 |
| 非目标 | 不实施中文翻译；不写 `zh/` 译文；不改 `en/`、`baseline/sources.json`、`baseline/transcription/`；不复制 SEP-CN 的 Python 历史工具（其 Rust 实现按 ADR-0132 可移植）；不代签 verdict |
| 回退 | 本批评分表与文档可由 `git revert` 回退；工具落地后的状态回退按 `rules/04` 与 `rules/naming.json` |
| 纪律 | 机检为筛、人审为判（ADR-0070）；LLM 只产候选；禁机械批量替换；禁 `unsafe`；SEP-CN 只读 |

## 2 阶段

| 阶段 | 内容 | 验收判据 | 状态 |
| ---- | ---- | ---- | ---- |
| T-1 复刻 | 六判据表、规格、任务清单、试金石制度、偏差记录 | 文件就位；`thorndike check doc-size` 0 error；来源哈希入复刻记录 | **完成（2026-12-17）；2026-12-19 同步上游 T1 修订** |
| T0 摸底 | 中文翻译恢复后、六轴工具（移植 SEP-CN Rust 实现，ADR-0132）落地后：全库扫描出数，不拦提交 | 六类各出命中数与误报样本；`check repo` 全绿 | 待批准 |
| T1 新件 | 新译章走完整 rv-03–rv-08；机检硬拦项按各判据档位 | 试金石 3 件走通；新件 q 链 pass 率可核 | 待批准 |
| T2 存量 | 按卷/章回炉；机检类清零后 `gate_owner=true` | 每类“残余 0 或全部登记豁免” | 当前无存量（`zh/` 仅骨架） |
| T3 固化 | 六轴工具入 `thorndike check` 与 CI；规则定稿 | CI 全绿；规则、状态机与工具同步 | 待批准 |

## 3 批次设计

* **试金石 3 件**（先于一切铺量，ADR-0039 §10）：须从本书自己的语料选定；第一件压 q1 引文（引文密集）、第二件压 q2 逻辑（量词与否定密集）、第三件压 q5 计量或 q6 标点（量值-单位／标点密集）。不得沿用 SEP-CN 的 `adorno` 等条目。**当前 `zh/` 无中译文，名单待定。**
* **引文分四批**（B1 希腊拉丁德法、B2 阿拉伯波斯、B3 梵藏巴利、B4 汉语日语），不按字头，理由见 `checklists/q1-cite.md` §8。
* **存量回炉**：当前无存量；翻译恢复后按卷/章分批，每批内 q1→q6 顺序固定；同章不得被两个会话同时判。
* **每批收口**：该批 q1–q6 全 pass 且 `thorndike check repo` 全绿（除待用户裁定的项目）；未清零不宣布该类完成。

## 4 依赖与顺序

1. 六轴节点与 `rules/00-book-project.md` §5.2 的状态链一致；`rules/pipeline.json` 的节点仅作继承参照（其节点 id 为 SEP-CN 版式），本仓状态推进按 `rules/00-book-project.md` §5.2；如要程序化状态机，须另立工具任务。
2. 六轴工具与数据表先于 `gate_owner=true`。
3. 单测先于 T1，防止门禁挂上后退化。
4. `baseline/register-baseline.md`、`baseline/logic-baseline.jsonl`、`baseline/ja-loanwords.json` 待用户裁定后入库，T1 前完成；本仓当前未建。

## 5 风险与处置

| 风险 | 处置 |
| ---- | ---- |
| 无中译文本时误把规格当成果 | 所有状态标“待执行”；不生成任何 verdict 或试金石工单 |
| 六器误报率高 | 每器 `--init` 留 verdict 字段，误报记 `false-positive`；同类误报两次沉淀白名单（ADR-0039） |
| 全量回炉拖垮进度 | 分批＋试金石；每批独立收口 |
| 原文补齐引发幻觉 | `unavailable` 允许保留英文；`verifiable` 须记版本与页码；禁止模型生成原文 |
| 规则与工具漂移 | 规则引用本规格的 checklists；工具落地时逐条对账（C/L/G/R/M/P 编号不变） |
| 以 Python 落地违反项目要求 | 六轴工具只能 Rust（`thorndike-core` 或独立 crate），禁止 `unsafe`；路线为移植 SEP-CN Rust 实现（ADR-0132），不重写、不复制 Python |

## 6 度量

| 指标 | 口径 |
| ---- | ---- |
| 六类命中数 | 各器 `--all` 汇总，入 `state/axis/qchain-latest.json`（落地后） |
| 误报率 | `false-positive` 处置数 ÷ 命中数，按批统计 |
| 返工率 | q 链退回次数 ÷ 件数（q 链重入上限 1） |
| 编校差错率 | CY/T 266-2023 万分之一合格线；ISO 5060 七维只作过程度量 |
