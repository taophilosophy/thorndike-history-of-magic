# 任务清单：六轴独立质量工序（本书版）

> 状态值：done／in_progress／pending／blocked。完成判据一律为可复算的验收，不以“已写文档”作完成证据（`rules/08` §4）。
> 本清单复刻自 SEP-CN `specs/060-six-axis-quality-gates/tasks.md`（commit `86517e62b68b7cd89c7188f86c5111c8e82ea467`），按本书适配：SEP-CN 的 T-01–T-24 历史状态不移植；本仓仅把判据与制度复刻标 done，执行与工具标 pending／blocked；2026-12-19 同步上游 T1 修订（ADR-0132）。

## A 复刻立项与判据（2026-12-17）

| ID | 任务 | 产出 | 验收 | 状态 |
| ---- | ---- | ---- | ---- | ---- |
| T-01 | 复刻六轴引文判据 | `checklists/q1-cite.md` | C-1…C-8 齐备；来源与偏差留痕 | done |
| T-02 | 复刻 q2 逻辑判据 | `checklists/q2-logic.md` | L-1…L-12 齐备 | done |
| T-03 | 复刻 q3 语法判据 | `checklists/q3-grammar.md` | G-1…G-19 齐备；阈值表入 | done |
| T-04 | 复刻 q4 语域判据 | `checklists/q4-register.md` | R-1…R-5、R-a…R-g 齐备 | done |
| T-05 | 复刻 q5 计量判据 | `checklists/q5-measure.md` | M-1…M-10 齐备 | done |
| T-06 | 复刻 q6 标点判据 | `checklists/q6-punct.md` | P-1…P-21 齐备 | done |
| T-07 | 规格、计划、任务清单 | `spec.md`、`plan.md`、`tasks.md` | 引用 `rules/04` 可解析；doc-size 0 error | done |
| T-08 | 试金石制度复刻 | `trial.md` | 制度、纪律、SEP-CN 经验摘录、本书选件规程齐备；不伪造结果 | done |
| T-09 | 复刻来源钉与偏差登记 | `results/2026-12-17-replication-record.md` | 源哈希、产物、偏差、未建项列全 | done |
| T-28 | 同步上游 060 T1 修订（2026-12-19） | `checklists/q1-cite.md`、`q5-measure.md`、`q6-punct.md`、`plan.md`、`trial.md` | q1 C-6、q5 误报排除、q6 ISBN／页码豁免、T1 状态同步且保留本书适配 | done |

## B 工具与承载体（Rust，路线＝移植 SEP-CN 实现，ADR-0132；未开工，待批准）

> 本仓不复制 SEP-CN 的 Python 历史工具；按 ADR-0132 移植 SEP-CN 已 Rust 化的六轴实现（`sep-core/src/axis.rs`、`qchain.rs`、`checks/{cite,logic,grammar,measure,punct,prose,style}.rs`）至 `thorndike-core`（或独立 crate），并适配本书输入（`zh/` 译文＋`en/` 转写／扫描页锚，无 `html/`／`yuanwen`）。仍须 Rust＋禁 `unsafe`（用户全局要求、`rules/05/rust-engineering.md`、ADR-0102）。以下任务待用户批准、且在中文翻译恢复前可先立项者另批。

| ID | 任务 | 产出 | 验收 | 状态 |
| ---- | ---- | ---- | ---- | ---- |
| T-10 | 六轴共享库（移植 SEP-CN `axis.rs`） | 保护域掩码、散句／块／节抽取、直引抽取、语种判定 | 单测通过；来源钉与差异记录 | pending |
| T-11 | q1 引文工具（移植 `checks/cite.rs`） | 清单初始化、字段校验、hash 守恒、anchor 校验 | 可跑且单测 | pending |
| T-12 | q2 逻辑工具（移植 `checks/logic.rs`） | 骨架生成、算子配对初筛、gate 覆盖率 | 可跑且单测 | pending |
| T-13 | q3 语法工具（移植 `checks/grammar.rs`＋`prose.rs`） | 三型启发式＋反欧化阈值＋日源词表＋白名单 | 可跑且单测 | pending |
| T-14 | q4 语域工具 | 逐节定档骨架、文言／口语／称谓候选 | 可跑且单测；定档仍人审 | pending |
| T-15 | q5 计量工具（移植 `checks/measure.rs`） | 单位白名单、空格、同量集合、数值范围 | 可跑且单测 | pending |
| T-16 | q6 标点工具（移植 `checks/punct.rs`） | 十七种标点机检子集、配对、邻接 | 可跑且单测 | pending |
| T-17 | 六轴编排器（移植 `qchain.rs`） | `qchain` 汇总，不写状态、不裁判 | 工单 JSON 可复算 | pending |
| T-18 | 数据表 | 单位表、日源词表、语域候选词表、标点条款表 | 工具读取生效；变更可回退 | pending |
| T-19 | 单测与幂等 | 每器单测；同输入二次扫描结果一致 | 覆盖率门禁达标；幂等过 | pending |

## C 运行与验收（待中文翻译恢复）

| ID | 任务 | 产出 | 验收 | 状态 |
| ---- | ---- | ---- | ---- | ---- |
| T-20 | T0 全库摸底 | `state/axis/qchain-latest.json` 与各类命中数 | 六类皆有数；误报样本登记 | pending（无中译文本） |
| T-21 | 试金石 3 件 | 三件 q1–q6 工单与人工裁定 | 三件走通；gate 按预期拦未裁定项 | pending（名单待定） |
| T-22 | 语域样章基准 | `baseline/register-baseline.md` | 用户裁定 3–5 段后入库 | pending |
| T-23 | 逻辑骨架金样本 | `baseline/logic-baseline.jsonl` | 用户定 100 句试标后扩至 500 句 | blocked（待裁） |
| T-24 | 日源词表 | `baseline/ja-loanwords.json` | 三分类与来源齐备 | pending |
| T-25 | T1 新件硬拦 | 六节点 `gate_owner=true`（以 `rules/00-book-project.md` 状态链为准） | 新章 q 链 pass | pending |
| T-26 | T2 存量回炉 | 按卷/章分批记录 | 每类残余 0 或全部豁免 | pending（当前无存量） |
| T-27 | T3 固化 | 六轴工具入 `thorndike check` 与 CI | `--list-gates` 含六器；CI 通过 | pending |

## E 优先级（2026-12-17 拟定，待批准）

> 六轴工具移植（ADR-0132）尚未获开工批准（B 组 T-10–T-19 仍为 pending）；下列优先次序为 2026-12-17 按翻译恢复后的风险与成本拟定，须用户批准后方可按序实施：

1. **首期**：T-10 共享库（`axis.rs`）→ T-11 q1 引文工具（`cite.rs`）→ T-16 q6 标点工具（`punct.rs`；q1/q6 机检面最大且可由现行 `quotes.rs` 承接过渡）。
2. **次期**：T-12 q2 逻辑（`logic.rs`）→ T-13 q3 语法（`grammar.rs`＋`prose.rs`）→ T-15 q5 计量（`measure.rs`）。
3. **随后**：T-14 q4 语域 → T-17 编排器（`qchain.rs`）→ T-18 数据表 → T-19 单测与幂等。
4. 基线配套（T-22 语域样章、T-23 逻辑金样本、T-24 日源词表）须在 T1 试金石前完成；T-20 T0 摸底在翻译恢复后首做。
5. 承载体位置：优先并入 `thorndike-core`（`src/checks` 之外新建 `src/axis/` 或同构模块）；若体量过大再拆独立 crate，须经 ADR。

## D 已知限制

1. q2 逻辑骨架的 `props` 需人工填写，工具只产骨架与算子候选；这是设计（可判性边界），不是缺陷。
2. q3 第一层（成分残缺／搭配／语序）无可靠机检，`--gate` 只校验处置留痕，不判对错。
3. q4 档位判定全靠人审；工具只查“有没有定档”。
4. q1 的 `verifiable` 判定依赖版本知识，工具不能替代查证；`unavailable` 必须写明理由。
5. 六器全部为“筛”，`--gate` 通过不等于内容合格（ADR-0070）。
6. 本仓中文翻译目前暂停、`zh/` 仅骨架，C 组全部不得开工；T-01–T-09 仅为文档复刻完成，不是六轴质量验收完成。
