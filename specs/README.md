# 规格索引

本目录存放本书工程的规格（`specs/<NNN>-<slug>/`）。规格管方向、需求、标准基线与验收定义；任务正文、计划、判据表与证据存同目录相应文件。规则冲突时以 `rules/00-book-project.md` 与 `rules/` 为准（见 `rules/README.md` 规范层级）。

## 本书规格（2026-12-20）

* **000** — [000-book-project-bootstrap](000-book-project-bootstrap/spec.md)：书籍翻译工程立项与启动（SEP-CN 复用、出版本登记、目录骨架、规则继承、首批转写）。状态：执行中（翻译暂停；原文转写与原文治理阶段）。
* **001** — [001-critical-en-base-text](001-critical-en-base-text/spec.md)：多版本直读转写、逐段校勘与 `en/` 学术底本建立（rev 15，含 2027-01-02 执行补遗）。状态：B 组进行中（B6 首批 12 页为旧单轮流程，不计节点完成）；A7、C1–C8、D、E、F 已批准（待执行）；C0／B0／H1–H6／I1／J1–J3（2027-01-01 按 ADR-0170 回填完成）／K1／K2／K3 已完成；**L1 按 D-24 重开**（D-20 已撤销，卷四 p.261 表台账已建、真实页试金石待随 lane 补做）；放行门口径由 ADR-0187（D-25，2027-01-02）统一为“K2 全绿放行 lane＋L1 试金石随 lane 首遇补做，未补做前内容形态页不得 `ok`／不得入 E”；I2、J4 待执行；L2–L4 随 B／E／F 执行（未完成）；节点 72／已完成 **23**；细则见 `content-forms.md`，D-19／D-24／D-25。
* **060** — [060-six-axis-quality-gates](060-six-axis-quality-gates/spec.md)：六轴独立质量工序（引文、逻辑、语法、语域、计量、标点）判据与试金石制度（本书版）。状态：判据与制度就位；工具已随 `sep-core/` 全量就位（ADR-0134），沙盘见 081；试金石待中译恢复后另批。
* **081** — [081-sep-cn-full-reuse-and-flow-rehearsal](081-sep-cn-full-reuse-and-flow-rehearsal/spec.md)：SEP-CN 全量复用与翻译流程预备（迁移总案；ADR-0134／0135／0136）。状态：迁移主体完成、只读沙盘已出；翻译试金石另批。
* **082** — [082-quality-debt-remediation](082-quality-debt-remediation/spec.md)：质量债专项（Markdown 表格式与 `sep-core` 重复逻辑／路径适配；ADR-0142）。状态：planned（R11 立项，执行另批；其中 markdownlint 存量治理经用户 2026-12-25 指示暂停）。
* **083** — [083-full-audit-and-remediation](083-full-audit-and-remediation/spec.md)：全仓审计与规范化整改（源码、安全、仓库卫生、文档口径；ADR-0154）。状态：**已完成（2026-12-25）**；`thorndike-core` 行覆盖 91.59%、`sep-core` 74.22%；lint 子项按用户指示跳过。**追加**：2026-12-30 第二次全量审计（三仓、48 项，ADR-0172）结果见 [results/2026-12-30/audit/00-INDEX.md](083-full-audit-and-remediation/results/2026-12-30/audit/00-INDEX.md)。
* **084** — [084-watermark-clean](084-watermark-clean/spec.md)：扫描件水印的文件层清洗（W 组；ADR-0155；布局收口 ADR-0158）。范围 58 本登记扫描件／49,859 页，四类载体分级处置（对象剥离／合成方程逐像素反解／MRC 全量三重核验／零改动），活动渲染正本统一为 `_sources/clean/`（58 本：13 本 wmfree＋37 本零载体 textfree＋8 本无文字层原件副本）不入库不外发，原始正本归档于 `_sources/archive/originals.tar`。状态：**已完成（2026-12-28 复验收口）**；13 本／11,418 页中 **11,363 页清洗**（烘焙 9,453＋对象 1,910）、**53 页 `non_cleanable`**（46 JPEG 封面书票＋7 深色重叠）、2 页对象类无载体页；45 本／38,441 页零载体登记；页数合计 49,859。终验 PyMuPDF 逐页全绿（底带外零差异／原 0／255 零改动／非二值归零／字标区一致／`non_cleanable` 完整未动）、Xpdf 文本层 13/13 逐字节相同；证据 `results/2026-12-28-overlap-fix-acceptance.md`（取代 2026-12-27 报告）。
* **085** — [085-toolchain-ironlaw](085-toolchain-ironlaw/spec.md)：工具链铁律与工具链／依赖升级（LLVM 原生、淘汰 MSVC 通道、禁 GNU；ADR-0156）。状态：**已完成（2026-12-27）**（main 推送 `1bb4ace`，CI 四工作流全绿；工具链切换、依赖升级、门禁与本机清理已执行；仅余两项需管理员权限的残余卸载待执行，见规格“本机清理执行记录”）。
* **086** — [086-witness-registry-align](086-witness-registry-align/spec.md)：witness 登记册与检查器契约对齐（K 组补正）。根因三重：registry 生成器（Python）违约、契约条 20 路径与判重规则不兼容逐本子目录布局、registry 漏登 3 本 `strip=no-op` 副本。以 `thorndike witness registry` 重塑 48 条＋澄清契约条 20＋修正检查器四处口径。状态：**已完成（2026-12-27）**；`witness check` 首次跑绿（0 error、22 `W_WIT_ARCHIVED` 告警）。**2026-12-28 续**：`textfree` 明文删后改用 `witness check --archive`（归档 tar 流式校验，48 件全绿、0 error／0 warning）。
* **087** — [087-book-llm-prompt-ledger](087-book-llm-prompt-ledger/spec.md)：书籍版 LLM 初译提示词与 JSONL 分治账本（承 SEP-CN ADR-0139／0140，本书 ADR-0157）。状态：规范与模板就位（`fan-yi-mu-ban.md` v1.0，ST1／ST2／ST3＋D-1…D-16＋页锚 `[^pgN]`／脚注 `[^fnN]`／圈号守恒）；`sep-core` 已移植账本与门禁强校验（T-4 done，`0bf23bb`），只读账本预演通过（T-5 done，2026-12-28，`results/2026-12-28-ledger-preflight.md`）；收口 T-6 完成（2026-12-28，`3e613ad`／`81c7d71`，CI 52288164015 全绿）；中译暂停期不启用六轴硬门，试金石待中译恢复后另批。
* **088** — [088-rounds-write-and-ledger-rustify](088-rounds-write-and-ledger-rustify/spec.md)：轮次写入与台账修复 Rust 化（`rounds write` lane-scope＋R-17 元数据＋原子写＋写一次保护、`rounds check` 三谓词、`rounds markdown` 逐轮 Markdown 导出、`rounds alto --validate` 内置 ALTO 4.4 XSD 派生校验、`lane log --append/--check` 哈希链）。状态：**实施中（2027-01-02 更新）**：T-1／T-2／T-3／T-5 已落地（T-1 于 2027-01-01 增写一次保护 `E_ROUNDS_OVERWRITE`，ADR-0186）；T-4 四个具名脚本已删除，尾项 16 个 lane Python 脚本已可逆隔离出 lane 目录（`.py` 清零、SHA-256 不变，保留期不豁免、物理删除待到期与归档）；2027-01-02 新增 `rounds markdown`（ADR-0189，V1.1 33 份逐字节一致、V1.2 21 份草稿入 `md-draft`）；原始性核查更正 V1.2“7/7 共识”为后处理归一后一致（`raw/` 原生 0/7），7 页已于 2027-01-02 由用户按 R-17 批准为已裁定工作底本（ADR-0188）。
* **089** — [089-cache-build-cleanup-optimization](089-cache-build-cleanup-optimization/spec.md)：全仓逐项审计、缓存／构建／垃圾清理治理优化与既往重审（ADR-0173；用户 2026-12-31 逐项裁定 Q1–Q8）。状态：实施中；逐项台账 `results/2026-12-31-audit-ledger.md`、既往重审 `results/2026-12-31-prior-audit-rereview.md`。
* **090** — [090-second-round-deep-audit](090-second-round-deep-audit/spec.md)：第二轮逐模块深审、C-13 `termbase render --dry-run/--out` 与 C-14 unwrap 分区治理（ADR-0175；用户 2026-12-31 全选工作线）。状态：实施中；台账 `results/2026-12-31-second-audit-ledger.md`。
* **091** — [091-termbase-cross-project-sync](091-termbase-cross-project-sync/spec.md)：术语／人名 TBX 跨项目双向同步与 `sep-core` 整仓再基线（ADR-0177；用户 2026-12-31 四项逐条选定）。状态：**已完成（2026-12-31）**；首次三路合并后术语 11,339／人名 4,960，与 SEP-CN 逐字节一致；`thorndike termbase sync pull|push|status` 与 `check termbase-sync` 已落地。

## SEP-CN 流程规格复刻（参照文本；ADR-0136）

以下 7 份按 SEP-CN 原号复刻核心规格文本（`spec.md`；005 另含 `plan.md`），文首均有“本书适配注”；只作流程参照，不构成本书活任务或实测证据：

* [005-translation-campaign](005-translation-campaign/spec.md) — 全流程翻译战役规划（参照）
* [030-independent-review](030-independent-review/spec.md) — 独立形态审校流程（参照）
* [039-md-standardization](039-md-standardization/spec.md) — 中文 Markdown 标准化（参照）
* [063-stage-naming](063-stage-naming/spec.md) — 阶段轨命名与线级标记登记（参照）
* [069-tbx-standardization](069-tbx-standardization/spec.md) — 登记表 TBX 标准化（TBX 规范来源）
* [070-full-rust-migration](070-full-rust-migration/spec.md) — 全量 Rust 化与缓存治理（参照）
* [073-residual-consolidation](073-residual-consolidation/spec.md) — 残余收口（含 I 组 AZ 遍历；I 组后续另计）

## 遗留证据容器（2026-12-30 审计补建 `spec.md`）

以下三目录是 SEP-CN 流程遗留的证据容器（`results/` 保存 `sep check terms` 报告基线），本身不是活任务；2026-12-30 全仓审计 D-04 补建最小 `spec.md` 以满足容器必需文件规则，并在本索引登记：

* [008-terminology-campaign](008-terminology-campaign/spec.md) — 术语战役遗留证据（`results/orig-missing.txt`）。
* [013-person-attribution](013-person-attribution/spec.md) — 人名归属遗留证据（`results/person-*.txt`、历史快照 `person-terminal-2026-11-26.tsv`）。
* [058-term-full-reextraction](058-term-full-reextraction/spec.md) — 术语全量重抽取遗留证据（`results/term-dangling-first.txt`）。

## 容器 schema（`rules/layout.json` 的 `specs_container`）

* 目录名：`<NNN>-<slug>`（三位编号＋连字符＋小写英文 slug）。
* 必需文件：`spec.md`。
* 常用子目录与文件：`plan.md`、`tasks.md`、`execution-log.md`（只追加）、`results/`（证据与报告）、`bin/`（一次性脚本或形式化证明）、`checklists/`（判据表）。
* 禁止：`tmp/`、`__pycache__/`、`node_modules/`、`.ipynb_checkpoints/`；根目录不放散落 JSON 结果（`root_json_policy: deny`）。

## 编号与新建规则（ADR-0136 修订）

* **本书规格**：`000`、`001`、`060`、`081` 与后续新建规格；新建编号用 ≥081（`081` 已占）。`060` 沿用 SEP-CN 原号以使 `rules/04` 的判据引用可解析。
* **复刻参照规格**：按 ADR-0136，与翻译流程直接相关的 SEP-CN 规格（005、030、039、063、069、070、073）沿用原号复刻核心文本，仅作参照；其余 SEP-CN 规格号未复刻，不构成活引用。
* **新建规格**：先写方向声明（意图复述、目标／非目标、验收判据、作废条件、约束与代价、适用规范基线），再建目录与 `spec.md`；模板见 `.specify/templates/`。涉及新手段／新工具时按 `rules/08-intent-first.md` §10 列试金石。
* **修订**：规格的实质修订（目标、范围、验收、标准基线）须记录版本与理由；执行证据只追加写入 `results/` 与 `execution-log.md`，不改写历史。
* **证据与提交**：命令、输出摘要、哈希与复核记录放 `results/`；只提交跟踪文件，不提交 `_sources/`、`state/`、临时物。

## 相关

* 规则与规范层级：`rules/README.md`、`rules/00-book-project.md`
* 标准登记唯一事实源：`rules/standards.json`
* ADR：`rules/adr/README.md`
* 评估记录：`000-book-project-bootstrap/results/2026-12-19-sep-cn-reuse-and-rules-revision.md`
* 迁移总案：`081-sep-cn-full-reuse-and-flow-rehearsal/spec.md`
