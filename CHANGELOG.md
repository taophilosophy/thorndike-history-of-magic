# 变更日志

本文件记录本仓库工程与治理变更，不替代原文转写与译文逐项变更记录。格式遵循 Keep a Changelog 1.1.0；版本遵循 SemVer 2.0.0。

## [Unreleased]

### Added

* `sep-core/`：SEP-CN Rust 内核全量独立副本（161 文件，commit `9c61660f9`；六轴、termbase 引擎与 50+ 检查模块；二 crate 工具链、`Cargo.toml` 依赖并集、`deny.toml`）；59 项依赖 SEP-CN 语料之测试标 `#[ignore]`（`sep-core/BOOK-ADAPTATION.md`，ADR-0134）。
* 术语／人名库与装配产物快照：`baseline/termbase/` 10 件（terms 10,030 条、persons 4,935 条、quotations、schema、tpl、audit、profile）与 `zh/shu-yu-biao.md`、`zh/ren-ming-biao.md`（`sep-cn` 剖面保留；ADR-0135）。
* `tools/data/` 8 件六轴数据表（ADR-0134 补记）。
* 复刻 7 份 SEP-CN 流程规格核心文本（005／030／039／063／069／070／073，适配注，ADR-0136）与 `.specify/skills/` 11 个技能。
* 规格 `specs/081-sep-cn-full-reuse-and-flow-rehearsal/`（迁移总案、计划、任务、执行记录、沙盘结果）。
* ADR-0134（四次再基线与 sep-core 全量独立复用）、ADR-0135（术语人名库快照与 termbase 引擎复刻）、ADR-0136（流程规格复刻与技能迁移及 CI 门禁适配）。
* 规则三次再基线至 SEP-CN `46d855e93`（ADR-0131）：同步 `rules/03`、`05/judgment-rights`、`05/patches`、`05/tools`、`05/rust-engineering` 与 `rules/README.md`；新增 ADR 编号分界与适配注。
* 评估记录与规格索引：`specs/000-book-project-bootstrap/results/2026-12-19-sep-cn-reuse-and-rules-revision.md`、`specs/README.md`（ADR-0132）。
* `.specify/templates/` 中文模板：spec、plan、tasks、checklist、constitution（ADR-0132）。
* CI 工作流：`codeql.yml`、`scorecard.yml`、`links.yml`（含 `.github/lychee.toml`）、`format.yml`（ADR-0133）。
* 治理文档：`GOVERNANCE.md`、`CHANGELOG.md`、`.github/CODEOWNERS`、PR 模板与 issue 模板（ADR-0133）。
* `rules/adr/0131`–`0133` 与 `specs/001-critical-en-base-text` 文本同步记录。

### Changed

* 规范面四次再基线至 SEP-CN `9c61660f9`（ADR-0134）：同步 ADR 0116／0118 增补；`rules/00` §6.1（二 crate 工具链）、§8、§9；`rules/01` 与 `rules/layout.json` 新增 `sep-core`、`tools` 根级条目；`rules/05/ci-workflows.md` 更新 termbase 六项与覆盖率分 crate。
* `ci.yml`：termbase 门禁改 `sep` 六项；覆盖率分 crate（thorndike-core ≥90%／sep-core ≥60%）。
* `thorndike check quotes` 豁免两登记册装配产物（ADR-0135）。
* 宪法 v1.1.0（ADR-0131）：第 III 条改为 TBX 唯一机器源、两 Markdown 登记册为渲染装配产物；第 I 条补八卷初版初印文字基准与扫描底本分离（ADR-0130）。
* `rules/README.md` 规范层级加入 `00-book-project.md` 覆盖层，规则索引与快速判例按本书重写；标准表加继承参照注。
* `rules/00-book-project.md` 增 §9 再基线与适配纪律，§8 映射表补全站点、`tools/`、`rules/11`、standards 落点、ADR 编号与工作流。
* `specs/060-six-axis-quality-gates/`：六轴工具路线改为移植 SEP-CN Rust 实现；同步上游 T1 修订（q1 C-6、q5 误报排除、q6 ISBN／页码豁免）；plan／tasks／trial 状态更新。
* `specs/001-critical-en-base-text/` 四件套文本同步（不执行任务；状态不变）。
* `AGENTS.md` 与 `README.md` 当前阶段与硬约束同步到 2026-12-19 实际进度（卷 VI 底本扫描页 1–12，B 组进行中）。
* `rules/05/ci-workflows.md`：markdownlint 基线复测（2026-12-19），补新增工作流与第三方 action 说明。
* 标准登记联网复核记录（2026-12-19，见评估记录；“待核”条目已更新状态、来源与检索日）。

### Fixed

* 宪法第 III 条与 TBX 单一源冲突；`rules/README.md` 快速判例引用不存在的 `sep` 同步命令、站点与 `html/` 的问题。
* `rules/layout.json` 指向的 `specs/README.md` 悬空索引。

### 早期基线（2026-12-16 至 2026-12-18）

* 建立 GitBook 骨架、继承 SEP-CN 规则与 Rust 检查内核 `thorndike-core`（ADR-0127）。
* 登记 8 个扫描底本与 35 个对校本（43 本口径）及哈希；`baseline/termbase/` TBX-Core 唯一机器源与渲染（ADR-0129）。
* 001 任务书四件套 rev 2：多版本直读转写、TEI P5 逐段校勘、八卷初版初印文字基准（ADR-0130）。
* CI 真实化（ADR-0128）：修复工作流 YAML、coverage 路径、`termbase check` 入 CI、markdownlint 只读与覆盖率门禁。
* `specs/060` 六轴判据表与试金石制度复刻（2026-12-17）。
* 卷一第 1 章印刷页 1–11 试点转写台账；卷 VI 底本扫描页 1–12 首批转写（2026-12-18）。
