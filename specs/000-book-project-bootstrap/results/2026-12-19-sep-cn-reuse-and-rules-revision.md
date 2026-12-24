# 2026-12-19 SEP-CN 可复用资产评估与规则体系全面修订记录

* 类型：评估＋规则修订（结论、证据、实施清单；不含 001 任务执行与代码实现）
* 依据：用户 2026-12-19 会话批准 R1–R13（评估报告逐条裁定）；`rules/08-intent-first.md` §1、§10；ADR-0131、ADR-0132、ADR-0133
* SEP-CN 只读基线：`C:\Users\ykla\Documents\SEP-CN` HEAD `46d855e93083781e8c52f83de1255623381377b8`（只读；未修改）
* 本仓基线：`dfbbbce`（开始前干净工作区）

## 0 方向声明

* **意图复述**：用户要求：① 进一步全面评估可复用的 SEP-CN 项目（只读）内容；② 不计成本仅修订本项目流程、规则、标准、规范等；③ 全面修订但不具体执行 001 任务书。
* **目标**：产出可复用资产与差距评估；按用户批准的 R1–R13 完成规则再基线、宪法修订、规则人读面与适配注修订、060 路线与上游 T1 同步、specs 索引与 001 文本同步、CI 基线与工作流/治理增强、标准联网复核、`.specify` 中文模板。
* **非目标**：不执行 001 的 A7、B–F 组任务；不写 `en/`、`zh/`、`baseline/transcription/` 既有台账；不改 `results/copy-registry.json`；不实现六轴工具代码；不改 `_sources/`；不改 SEP-CN；不调用本地 OCR／本地 LLM。
* **验收判据**：① 继承规则同步到 SEP-CN `46d855e93`（保留本书覆盖与适配注）；② 宪法 v1.1.0 第 III 条 TBX 单一源、第 I 条初版初印；③ 新增/修订文档通过 `thorndike check repo`、`doc-size`、markdownlint（新增文档 0 issue；en 硬门 0）；④ 标准“待核”项联网复核并更新 `standards.json` 与 README 表；⑤ 工作流 YAML 语法校验通过；⑥ 记录与 ADR-0131–0133 落盘。
* **作废条件**：发现修改 SEP-CN；发现 `en/`、`zh/` 或既有台账被改写；发现虚构标准状态或未联网复核却写“已核”；发现引用不存在的工具/命令作为已实现。
* **约束与代价**：继承规则与 SEP-CN 上游差异以适配注与覆盖层管理；文档增加使默认 markdownlint 文件数变化但问题计数维持 717/103；CI 新增工作流须在真实 GitHub run 观察一次（本地无法验证远端运行）。
* **适用规范基线**：规则起草 GB/T 1.1-2020 助动词分级；标准复核见 §4（2026-12-19 联网核验）；其余以 `rules/standards.json` 唯一事实源为准。

## 1 可复用 SEP-CN 资产清单（只读评估结论）

* **规则正文**。SEP-CN 现状（HEAD `46d855e9`）：12-18 后 3 个提交触及 `rules/`——`5ffa35a8e`（7 文件 Python 引用改 Rust）、`1ade999f6`（R8.4 防 Python 复发、tools 台账）、`047d60f5e`（上游 ADR-0127-B3.1、judgment-rights 增“判官复刻写盘链”段）。本仓此前停在二次基线 `a1c9a40ac`，`03`、`05/judgment-rights`、`05/patches`、`05/rust-engineering`、`05/tools`、`README` 尾行落后。处置（R1）：三次再基线同步；不复制上游 ADR-0127-B3.1；通用原则随 judgment-rights 继承。
* **宪法**。SEP-CN v1.4.0：III 已改 TBX 唯一机器源＋Markdown 装配产物。本仓 v1.0.0：III 仍写两 MD 登记册为准，缺初版初印文字基准。处置（R3）：修订为 v1.1.0。
* **ADR**。SEP-CN 新增 `0127-B3.1判官复刻写盘链与引块空行规范形.md`；本仓 0127–0130 自有 ADR 与上游 0127 撞号。处置（R2）：确立 0001–0126 继承／0127+ 本书自有；上游 0127+ 不按原号继承（`rules/00-book-project.md` §9.2、`rules/adr/README.md`）。
* **六轴 Rust 工具**。SEP-CN 已全 Rust：`sep-core/src/axis.rs`、`qchain.rs`、`checks/{cite,logic,grammar,measure,punct,prose,style}.rs`。本仓 `specs/060` §8 仍写“不复制 Python，须重写”。处置（R7）：路线改为移植 SEP-CN Rust 实现（ADR-0132）；本轮不改代码，B 组任务仍 pending。
* **检查器库**。SEP-CN 50+ 检查模块（`layout`、`doc_shape`、`taskfile`、`stages`、`qa_scorecard`、`standards`、`standard_monitor`、`register`、`terms/term_*`、`en_lint`、`format_closure`、`python_zero`、`biblio`、`citations_ledger` 等）。本仓 7 个基础检查器＋termbase。处置：列后续移植候选；本轮不改代码。
* **规格与制度**。SEP-CN `060` 已推进 T1（q1 C-6、q5 误报排除、q6 ISBN／页码豁免、`verification.md`、`triple-proofreading.md` 等）；`061`–`065`、`069`、`070`、`073`、`076`、`078`、`080`。本仓 `060` 为 `86517e6` 复刻版。处置（R7）：同步 060 T1 修订并保留本书适配；其余仅参照。
* **工作流/治理/模板**。SEP-CN 12 工作流（CodeQL、Scorecard、links、format 等）、`GOVERNANCE.md`、`CODE_OF_CONDUCT.md`、`CHANGELOG.md`、PR/issue 模板、`CODEOWNERS`、`lychee.toml`、`.specify` 模板。本仓仅 `ci.yml`＋Dependabot；`.specify/` 仅宪法。处置（R12/R13）：裁剪引入 CodeQL/Scorecard/links/format 与治理文档；引入中文模板。
* **标准登记**。SEP-CN `standards.json` 与本仓仅差 `book_project_note`；标准表落点仍为 SEP-CN 路径；12 条“待核”。处置（R11）：联网复核并更新；`rules/00` §8 声明落点按映射读。
* **规则 reference**。engineering-doctrine、translation-methodology 已同步，无需改动。
* **明确不适用**：`html/`、`yuanwen` 转换链、`catalog-drift`、`en-roundtrip`、`create-pdf`、`release`、站点、`tools/` Python、`specs/005`/`072` 等，§8 映射豁免。

## 2 本仓规范体系问题与处置（P1–P12 → R1–R13）

* **P1 宪法第 III 条与 TBX 单一源矛盾** → 修订宪法 v1.1.0（`.specify/memory/constitution.md`）。
* **P2 继承规则未同步至 HEAD** → 三次再基线至 `46d855e93`（ADR-0131；`rules/03`、`05/*`、`rules/README.md`）。
* **P3 ADR 0127 撞号** → 编号分界＋上游 0127+ 处置规则（`rules/adr/README.md`、`rules/00` §9.2）。
* **P4 `rules/README.md` 快速判例/索引过时** → 补 00 行；重写快速判例（TBX、标题同步、勘误、六轴、再基线）；标准表加注。
* **P5 `rules/05/*` 与继承规则缺适配注；§8 映射不全** → 继承规则加“本书适配注”；§8 补站点/`tools/`/`rules/11`/standards/ADR/工作流；新增 §9（`rules/02`、`05/index`、`05/site`、`05/batch-rewrite`、`05/judgment-rights`、`05/patches`、`05/tools`、`05/rust-engineering`、`06`、`07`、`09`、`10`、`11`；`rules/00` §8–§9）。注：`rules/04` 加注会使字节超 30720 上限，故撤回该注（见 §5）。
* **P6 `AGENTS.md`/`README.md` 现状过时** → 当前阶段改为 2026-12-19 实况；硬约束补 ADR-0128/0129/0130、六轴、标准、CI。
* **P7 `specs/060` 路线过时、未同步 T1** → 改为移植 Rust 实现；同步 q1/q5/q6 判据与 plan/tasks/trial 状态；保留本书适配（ADR-0132）。
* **P8 `specs/README.md` 悬空、编号规则缺失** → 新增 `specs/README.md`（索引、容器 schema、编号避让 001–080 除 060）。
* **P9 CI 基线未复测** → 复测 2026-12-19：717 issues／103 files；en 9 文件 0 issue（`rules/05/ci-workflows.md`）。
* **P10 继承规则仍含 SEP 专有引用** → 适配注与 §8 映射表统一处理（不改写正文）。
* **P11 治理/CI 安全面缺口** → 新增 CodeQL/Scorecard/links/format 工作流与 GOVERNANCE/COC/CHANGELOG/模板/CODEOWNERS（ADR-0133）。
* **P12 标准“待核”项未复核** → 联网复核 12 条并更新状态/来源/检索日（`rules/standards.json`、`rules/README.md`；见 §4）。

## 3 本轮改动清单（供复核）

* 规则与治理：`rules/README.md`、`rules/00-book-project.md`、`rules/01-repository-structure.md`、`rules/02/03/06/07/09/10/11` 适配注、`rules/05/{index,site,batch-rewrite,judgment-rights,patches,tools,rust-engineering,ci-workflows}.md`、`rules/layout.json`、`rules/standards.json`。
* 宪法：`.specify/memory/constitution.md` v1.1.0。
* ADR：`rules/adr/0131-三次再基线与规则体系修订.md`、`0132-六轴工具复用与规格索引.md`、`0133-CI治理增强与标准联网复核.md`、`rules/adr/README.md`。
* 规格：`specs/README.md`、`specs/060-six-axis-quality-gates/{spec,plan,tasks,trial}.md`、`checklists/{q1-cite,q5-measure,q6-punct}.md`、`specs/001-critical-en-base-text/{spec,ren-wu-shu-001,plan,tasks,execution-log}.md`（仅文本同步）。
* 入口与叙事：`AGENTS.md`、`README.md`、`GOVERNANCE.md`、`CHANGELOG.md`、`CODE_OF_CONDUCT.md`。
* CI 与模板：`.github/workflows/{codeql,scorecard,links,format}.yml`、`.github/codeql/codeql-config.yml`、`.github/lychee.toml`、`.github/CODEOWNERS`、`.github/pull_request_template.md`、`.github/ISSUE_TEMPLATE/{bug_report,feature_request,config}.yml`、`.specify/templates/{spec,plan,tasks,checklist,constitution}-template.md`。
* 本记录：`specs/000-book-project-bootstrap/results/2026-12-19-sep-cn-reuse-and-rules-revision.md`。

## 4 标准联网复核结果（2026-12-19，检索日同）

* **C10 ISO 860:2007**：原状态待核 → 现行；2021-11-16 确认（90.93），Edition 3。来源：iso.org/standard/40130.html。
* **C22 GB 3102.1-13**：原状态待核 → 现行为 GB/T 3102.x-1993（2017-03-23 转推荐性）；2026-09-28／10-30 发布 9 项 2026 版，2028-01-01 实施并代替对应 1993 分册。来源：std.samr.gov.cn；samr.gov.cn 2026-11-13。
* **C29 CY/T 154-2017**：原状态“日期两源待核” → 2017-04-17 发布并实施（NPPA 标准全文封面与全国标准信息平台一致）。来源：std.samr.gov.cn；nppa.gov.cn。
* **C31 CY/T 123-2015**：原状态“发布日待核” → 现行；2015-01-29 发布并实施。来源：std.samr.gov.cn；nppa.gov.cn。
* **C38 图书质量管理规定（2004）**：原状态待核原文 → 现行有效；2004-12-24 公布，2005-03-01 施行。来源：gov.cn 国务院公报；nppa.gov.cn。
* **C53 ISO 24617 系列**：原状态待核 → 三者均现行：-8:2016（2022-05-08 确认，90.93）；-11:2021（2026-07-15 进入系统复审 90.20）；-12:2025（2025-01-08 发布）。来源：iso.org/standard/{60780,74578,84273}.html。
* **C54 GB/T 7408.1-2023**：原状态待核 → 现行；2023-12-28 发布，2024-04-01 实施，代替 GB/T 7408-2005，IDT ISO 8601-1:2019。来源：std.samr.gov.cn；openstd.samr.gov.cn。
* **C55 ISO 8601-1:2019**：原状态待核 → 现行；2019-02 发布，2024-06-05 确认，现 90.92 修订中，含 Amd 1:2022。来源：iso.org/standard/70907.html。
* **C60 GB/T 32424-2015**：原状态待核 → 现行；2015-12-31 发布，2016-07-01 实施，2022-01-10 复审继续有效，MOD ISO/IEC 26514:2008。来源：openstd.samr.gov.cn；std.samr.gov.cn。
* **C61 ISO/IEC 15939:2007**：原状态待核 → 2007 已废止（2017-05-18，95.99）；现行为 ISO/IEC/IEEE 15939:2017（2022-12-21 确认；2026-08-05 转 90.92 修订中，DIS 在研）。来源：iso.org/standard/44344.html；71197.html。
* **C83 GB/T 38674-2020**：原状态“复审结论待核” → 现行；2025-12-08 复审结论“继续有效”。来源：std.samr.gov.cn。
* **C85 NIST SP 800-218**：原状态“v1.2 草案待核” → SSDF v1.1 终稿 2022-02-03；SP 800-218 Rev. 1（v1.2）初始公开草案 2025-12-17 发布，评论期 2026-01-30 截止，尚无终稿。来源：csrc.nist.gov。

`rules/standards.json` 与 `rules/README.md` 标准表同步更新；`checked` / `date` 更新为 2026-12-19；未改任何标准号版本钉以外的既有采纳/偏离条目。

## 5 验收与复算

* **Rust 测试**：`cargo test --locked` → 通过（单元＋6 项 CLI 集成，含真实仓库治理检查）。
* **Rust lint**：`cargo clippy --all-targets --locked -- -D warnings -D unsafe_code` → 通过。
* **仓库门禁**：`cargo run --locked --release -- check repo` → `ok`（exit 0）。
* **文档体积**：`cargo run --locked --release -- check doc-size` → `ok`（exit 0）；`rules/04-translation-workflow.md` 原 30677 字节、加适配注超 30720 上限，已撤回该注（其余继承规则注保留）。
* **TBX 门禁**：`cargo run --locked --release -- termbase check` → `ok`（exit 0）。
* **markdownlint 默认面**：`bun run …markdownlint-cli2-bin.mjs --config .markdownlint-cli2.jsonc` → 283 files；**717 issues／103 files**（2026-12-19 复测；新增文档 0 issue）。
* **markdownlint en 硬门**：同命令加 `--no-globs "en/**/*.md"` → 9 files；**0 issues**。
* **JSON 校验**：`node -e "JSON.parse(…)"`（`rules/standards.json`、`rules/layout.json`）→ 通过。
* **YAML 校验**：`python -I -c "import yaml,glob; …"`（工作流、issue 模板、codeql、dependabot）→ `YAML OK`。

未执行：`check all`（需对 `_sources/` 43 本 PDF 全量哈希；本轮未改底本登记与哈希，留待发布前或下一批全量复核）；`cargo llvm-cov` 覆盖率（以 CI 日志为准；本轮未改 Rust 代码）；新的 CodeQL/Scorecard/links/format 工作流尚未在 GitHub 真实 run 观察（待推送后确认）。

## 6 未执行事项与后续

* **001 任务未执行**：A7、B 组后续（页 13 起）、C–F 组状态不变；仅四件套文本与 `execution-log.md` 同步。
* **六轴工具移植**：`axis.rs`/`qchain.rs`/`checks/*` → `thorndike-core` 未开工，B 组任务仍 pending，须另立移植任务卡并经用户批准后实施。
* **后续待办**：继承文件再基线按 `rules/00` §9.4 流程；新增 CI 工作流的真实运行结果与 SARIF 归档确认；默认 markdownlint 债仍 717 项，属既有历史债，后续可在不 weaken 规则前提下分批清理。

## 7 回退

* 本批改动按 ADR-0131／0132／0133 分组提交，可逐组 `git revert`；回退后恢复 `a1c9a40ac` 二次基线、宪法 1.0.0 与无新增工作流/治理文件状态。
* 只读约束：SEP-CN 未被修改；`_sources/` 未改；`en/`、`zh/`、`baseline/transcription/` 既有台账未改；`results/copy-registry.json` 未改。
