# 变更日志

本文件记录本仓库工程与治理变更，不替代原文转写与译文逐项变更记录。格式遵循 Keep a Changelog 1.1.0；版本遵循 SemVer 2.0.0。

## [Unreleased]

### Added

* 001-L1 内容形态契约与工具（2026-12-24）：`specs/001-critical-en-base-text/contracts/content-forms.md`＋`content.schema.json`／`characters.schema.json`／`assets-manifest.schema.json`；`thorndike content check [--volume <1-8>]`（`content.rs`，禁 `unsafe`），校验内容台账、表格与 Markdown 守恒、码位、资产哈希／裁切框与 `en/` 禁止形态；合成夹具 `results/l1-trial/fixture-root/` 通过（真实页试金石待）。
* 001-L1 收口（2026-12-24，D-20）：八卷 6,271 页三路普查未发现六类内容形态，逐卷记 `not_applicable`；L1 由 lane 前置门转为已收口，K2 门独立；L2–L4 无对象保留；节点 72、已完成 21；证据 `results/2026-12-24-l1-content-census.md`、`results/2026-12-24-l1-not-applicable.json`。
* 001-L1 内容形态全量普查（2026-12-24）：八卷 6,271 页三路扫描（关键词／版式／墨量）与定向目视，未发现 `table`／`figure`／`formula`／`chemical`／`symbol_run`／`music` 实例；六类拟逐卷记 `not_applicable`，L1 以“工具＋夹具＋普查”收口待用户确认。报告 `results/2026-12-24-l1-content-census.md`。
* 001 内容形态适配（D-19；rev 9，不执行）：新增 `specs/001-critical-en-base-text/content-forms.md`（表格／图像与媒体／数学公式／化学式／特殊字符／其他特别内容九节细则）；任务书 R-20–R-26 与 L 组 L1–L4（L1 契约、Schema、`content check` 与 ≥4 页试金石为 lane 前置）；`content.jsonl`／`characters.jsonl`／`en/assets/<volume>/manifest.json` 台账口径；`en/` 表格 Markdown 保真、图版只裁原图、公式按印本、特殊字符逐码位。
* 全局勘误表（D-16／ADR-0145；001-I1）：`baseline/errata/{errata.jsonl,errata.schema.json,errata.md,README.md}`；`thorndike errata check`／`render [--check]`（`errata.rs`）；契约 `specs/001-critical-en-base-text/contracts/errata-jsonl.md`；确立“重印／再版为默认正确文本、手滑直改不出注、仅实质性差异或残留错误出注、所有差异均登记”原则，并修订 D-06／ADR-0130 的文字基准部分与 `rules/00` §1.2／§2.3。
* 俄语出版译本对照（D-17／ADR-0146；001-J1–J3）：`thorndike fb2 check|render [--check]`（`fb2.rs`）；`baseline/ru-sources.json`、`baseline/ru-paragraphs.jsonl`（1,372 段 1:1 清单）、`baseline/ru-en-alignment.schema.json` 与空骨架；`ru/` GitBook 结构（27 Markdown＋独立 `ru/SUMMARY.md`＋`.gitbook.yaml`）；`RIGHTS.md` 权利说明；`rules/layout.json`／`rules/01` 增 `ru` 条目。
* 多轮独立直读工具链（D-14／ADR-0143；001-B0）：`thorndike rounds check|compare|alto`（`rounds.rs`），ALTO XML 4.4 导出与确定性轮次比较；试金石证据 `results/b0-trial/`（29 轮次记录、`rounds-compare.jsonl`）。
* 卷 IV 底本升级（D-18／ADR-0144）：底本改 1934 初版初印对开扫描 `_sources/vol4_1934_spread.pdf`，1960 三印降为对校；有效扫描本 8＋50＝58；`results/copy-registry-addendum-2026-12-22.json`。
* 1219 批次筛查与底本升级（ADR-0138／0140）：卷 I/II/III/V/VII/VIII 底本换为初版初印高清扫描（`vol1_1923_umich.pdf`、`vol2_1923_dli.pdf`、`vol3_1934_osu.pdf`、`vol5_1941_osu.pdf`、`vol7_1958_osu.pdf`、`vol8_1958_osu.pdf`）；原 6 底本降为对校；删除 59 个重复／后印／截断／误命名文件与 2 个缺页底本；新增 `copy-registry-addendum-2026-12-21.json`。
* 历史对校本 41 本逐页图 OCR 核验与印次更正（ADR-0139）：仅删缺陷本 `vol1_1923_duxiu.pdf`，其余 40 本全量保留作比较；有效扫描本 8 底本＋49 对校本＝57。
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

* H3（2026-12-23）：`sep check math-zh`／`style`／`pairs` 在缺输入、目录无 `.md`、`--all` 空扫时返回 `EXIT_INPUT_MISSING`（原为 0 文件绿灯）；`sep progress` 的 `load_baseline` 缺 `baseline/entries.json` 或损坏时返回 `EXIT_DATA_ERROR`（原静默按 0）。
* `thorndike rounds compare` 的相对 `--out` 未按 `--root` 解析（写到进程 CWD）；已修正并加端到端测试。
* clippy `-D warnings` 清理：`sep-core` `qchain.rs`／`termbase/audit.rs` 可折叠 `if` 与未用导入；`thorndike-core` `errata.rs`／`fb2.rs`／`rounds.rs` 的可折叠分支、`push_str` 单字符、冗余借用、`question_mark`、`if_same_then_else`。
* 宪法第 III 条与 TBX 单一源冲突；`rules/README.md` 快速判例引用不存在的 `sep` 同步命令、站点与 `html/` 的问题。
* `rules/layout.json` 指向的 `specs/README.md` 悬空索引。

### 早期基线（2026-12-16 至 2026-12-18）

* 建立 GitBook 骨架、继承 SEP-CN 规则与 Rust 检查内核 `thorndike-core`（ADR-0127）。
* 登记 8 个扫描底本与 35 个对校本（43 本口径）及哈希；`baseline/termbase/` TBX-Core 唯一机器源与渲染（ADR-0129）。
* 001 任务书四件套 rev 2：多版本直读转写、TEI P5 逐段校勘、八卷初版初印文字基准（ADR-0130）。
* CI 真实化（ADR-0128）：修复工作流 YAML、coverage 路径、`termbase check` 入 CI、markdownlint 只读与覆盖率门禁。
* `specs/060` 六轴判据表与试金石制度复刻（2026-12-17）。
* 卷一第 1 章印刷页 1–11 试点转写台账；卷 VI 底本扫描页 1–12 首批转写（2026-12-18）。
