# AGENTS.md

本仓库是林恩·桑代克《A History of Magic and Experimental Science》（八卷）的简体中文翻译项目：GitBook 结构，`en/` 为英文原文忠实转写，`zh/` 为中文译本。本文件是 AI 代理入口指针；规则正文以 `rules/` 为准。

## 规范层级（冲突时上位覆盖下位）

1. **项目宪法** `.specify/memory/constitution.md`
2. **项目特定规则** `rules/00-book-project.md`：与继承规则冲突时以本文件为准（§8 适配表、§9 再基线与适配纪律）
3. **继承规则** `rules/`：复用自 SEP-CN 的规则与 ADR；未被 `rules/00-book-project.md` 覆盖者继续适用
4. **工程规格** `specs/<NNN>-*/`（索引 `specs/README.md`）
5. **访客文档** `README.md`、`RIGHTS.md`

继承规则再基线到 SEP-CN `46d855e93`（ADR-0131）；ADR `0001`–`0126` 继承 SEP-CN 同号，`0127` 起为本书自有，上游新 ADR 不按原号继承（`rules/adr/README.md`）。

## 按任务类型的必读

| 要做什么 | 先读 |
| -------- | ---- |
| 任何任务开始 | `rules/00-book-project.md`、`rules/08-intent-first.md`；开工前标准筛查按 `rules/08-intent-first.md` §13 |
| 转写底本 | `rules/00-book-project.md` §2；`baseline/sources.json`、`baseline/alt-sources.json`；`specs/001-critical-en-base-text/spec.md` |
| 翻译、校对章节 | `rules/04-translation-workflow.md`、`rules/02-style.md`、`rules/03-terminology.md`、`rules/07-academic-norms.md`；六轴判据 `specs/060-six-axis-quality-gates/checklists/q1-cite.md` … `q6-punct.md`；试金石 `specs/060-six-axis-quality-gates/trial.md` |
| 改目录、标题、结构 | `rules/00-book-project.md` §3；`rules/01-repository-structure.md`；**结构事实源 `baseline/toc.json`**（三语 SUMMARY 为生成物、禁手改）；根级布局唯一源 `rules/layout.json` |
| 改 Rust 工具链 | `rules/05/rust-engineering.md`；`thorndike-core/README.md` |
| 规则再基线 / 改规则 / 新增 ADR | `rules/00-book-project.md` §8–§9；`rules/adr/README.md`（编号分界）；`rules/README.md` |
| 标准与合规 | `rules/standards.json`（唯一事实源）；`rules/08-intent-first.md` §13；`rules/10-standards-clauses.md` |
| 六轴、试金石与译文质量 | `specs/060-six-axis-quality-gates/spec.md`、`checklists/`、`trial.md`；`rules/00-book-project.md` §5.2 |
| TBX 术语／人名登记 | `baseline/termbase/tbx-profile.md`；`rules/00-book-project.md` §3.5；`rules/03-terminology.md` |
| 引入新手段、新工具 | `rules/08-intent-first.md` §10（试金石与留痕） |
| 提交、治理、ADR | `rules/06-governance.md`、`rules/adr/` |

## 硬约束速览

| 约束 | 要点 | 权威 |
| ---- | ---- | ---- |
| SEP-CN 只读 | 不得修改 `C:\Users\ykla\Documents\SEP-CN` 内任何文件；只读或复制到本仓库。**唯一例外（ADR-0177）**：`thorndike termbase sync push --apply` 可写 SEP-CN 的 `baseline/termbase/{terms,persons}.tbx` 与 `zh/{shu-yu-biao,ren-ming-biao}.md`（默认干跑；写前校验）。 | 用户 2026-12-16；2026-12-31 解除该路径（ADR-0177） |
| 零信任 | 不信任既有 OCR 或他人转录；不以 PG、IA/DLI 文本、既有译文作底稿。必须由当前模型直接读取扫描页图逐页转写。PG 文本仅作辅助见证本，差异登记 `baseline/witnesses/`。 | 用户 2026-12-16；`rules/00-book-project.md` §2 |
| 底本图像 | 八卷扫描底本登记 `baseline/sources.json`；对校本登记 `baseline/alt-sources.json`（现 8＋50＝58 本；2026-12-22 卷 IV 收口，ADR-0144）；文件存 `_sources/`（gitignore，不入库）。 | `rules/00-book-project.md` §1.3、§2 |
| 文字基准 | **默认正确文本取各卷已核验的最新订正重印／再版读法**（ADR-0145）；初版初印（I–II 1923、III–IV 1934、V–VI 1941、VII–VIII 1958）为底本扫描记录与页锚基准；1929 订正二印与后印次异文登记 `baseline/errata/` 并逐条裁定，不得自动取代默认读法。 | `rules/00-book-project.md` §1.2；ADR-0145 |
| 页码 | `en/` 在原书页界处内联 `<!-- p.N -->`／`<!-- p.xii -->`／`<!-- scan.N -->`；`zh/` 在对应位置用脚注 `[^pgN]`，脚注文本为“原书第 N 页。”；不标译文页码。 | 用户 2026-12-16；`rules/00-book-project.md` §2.4、§4.2 |
| 目录结构 | GitBook；`baseline/toc.json` 为唯一结构事实源（宪法 III，ADR-0168）；一册一个文件夹，文件夹名为英语卷名；章文件 `NN_English_Title.md`；`en/` 与 `zh/` 路径逐字镜像；三语 SUMMARY 由 `thorndike summary build` 生成、禁手改（ADR-0167）；`.gitbook.yaml` 指 `zh/SUMMARY.md` 仅表展示入口。 | 用户 2026-12-16；`rules/00-book-project.md` §3；ADR-0160～0168 |
| 体例 | 沿用 SEP-CN `rules/02`：中文弯引号，禁止直角引号；中英文间半角空格；译者注入文末 `## 译者注释` 节（有需才设）。 | `rules/02-style.md` |
| 术语 | 先登记后使用；机器事实源 `baseline/termbase/terms.tbx`、`persons.tbx`（TBX-Core；SEP-CN `sep-cn` 剖面；已整仓再基线至 SEP-CN 当前 HEAD）；`zh/shu-yu-biao.md`、`zh/ren-ming-biao.md` 为 `sep termbase render` 装配产物，禁手改。**跨项目双向同步（ADR-0177）**：`thorndike termbase sync pull|push|status` ＋清单 `baseline/termbase/sync.json`（`pull` 按键三路合并，`push --apply` 写回 SEP-CN），门禁 `thorndike check termbase-sync` 并入 `repo`／`all`。 | `rules/03-terminology.md`；`rules/00-book-project.md` §3.5、§8；ADR-0135／ADR-0177 |
| 流程 | 任务按状态机推进，禁止跳步；每步留 `evidence`，任务记录在 `tasks/`；实况进度以 `specs/001-critical-en-base-text/results/` 与 `baseline/transcription/` 为准。 | `rules/04-translation-workflow.md`；`rules/00-book-project.md` §5 |
| 子代理 | 默认禁止（ADR-0034 主代理单干）；期间性授权仅限 `rules/06` §子代理禁用“现行期间性授权”表（OCR 轮次／三读一读二读与只读探测／F1 复算）：实例数、并发数、波次数不设上限，只读、禁写 Git 追踪文件、不裁定、不落库；期限以 `specs/001-critical-en-base-text/results/lane-phase.json` 为准且 ≤ 2027-03-31；派发须按 ADR-0176 条 3 派发协议并记 `results/001-lane-<lane>/batch-log.jsonl`（`batch-log.md` 由 `thorndike lane log render` 生成，禁手改）。 | `rules/06-governance.md` §子代理禁用；ADR-0034；ADR-0176 |
| 六轴与试金石 | 六轴判据 `specs/060-six-axis-quality-gates/checklists/`；制度与试金石 `trial.md`；工具已随 `sep-core/`（全量独立复用，ADR-0134）就位，`sep audit {cite,logic,grammar,register,measure,punct}` 与 `sep qchain` 沙盘通过（`specs/081` results）；试金石须待中译恢复后自制名单、另批。 | `specs/060-six-axis-quality-gates/`；`specs/081-sep-cn-full-reuse-and-flow-rehearsal/`；`rules/00-book-project.md` §5.2、§8.7 |
| 规范标准 | 标准登记唯一事实源 `rules/standards.json`；开工按 `rules/08-intent-first.md` §13 筛查；标准落点中 SEP-CN 路径按 §8 读作参照。 | `rules/README.md`；`rules/10-standards-clauses.md` |
| Rust | 禁止 `unsafe`；crate 级 `#![forbid(unsafe_code)]`；能并发的并发；不新增 Python 工具。双 crate 工具链：`thorndike-core/`（`thorndike`）与 `sep-core/`（`sep`，SEP-CN `9c61660f9` 完全独立副本）。**工具链铁律**：全仓 LLVM 原生（Windows 宿主 `x86_64-pc-windows-gnullvm`＋llvm-mingw 的 clang／lld／llvm-ar＋Ninja；Linux 链接驱动 clang／默认 lld），淘汰 MSVC 通道，禁 GNU 工具；`thorndike check toolchain` 判定（ADR-0156）。 | `rules/05/rust-engineering.md` §11；`rules/00-book-project.md` §6.1；ADR-0134／ADR-0156 |
| CI 门禁 | `ci.yml` 三作业（默认 shell pwsh）：**quality**（ubuntu-latest；fmt、clippy、build、test、doc、deny、覆盖率分 crate：thorndike-core ≥90%／sep-core ≥60%、`check toolchain`、markdownlint 只读：Bun 1.5.0／markdownlint-cli2 0.25.0、`sep termbase` 六项、check repo）、**windows-gnullvm**（windows-latest；gnullvm 工具链＋llvm-mingw 20261215 双因子校验解包，fmt／clippy／build／test／check toolchain）、**dependency-review**（PR）；另 `codeql.yml`／`scorecard.yml`／`links.yml`／`format.yml`／`dependabot.yml`。 | `rules/05/ci-workflows.md`；ADR-0128／ADR-0133／ADR-0134／ADR-0156 |
| 提交 | 小步提交，中文一行信息，只提交相关文件；不提交 `_sources/`、`state/`、临时物。 | `rules/06-governance.md` |

## 当前阶段

* **2026-12-31 术语／人名 TBX 跨项目双向同步与 `sep-core` 整仓再基线**（`specs/091-termbase-cross-project-sync/`，ADR-0177；用户四项逐条选定）：`sep-core` 整仓再基线到 SEP-CN 当前 HEAD（`8b7c7707`），本地未采纳补丁逐项回填（`BOOK-ADAPTATION.md` §8）；首次按键三路合并后术语 **11,339**／人名 **4,960**（术语 +1,314／更新 473／删除 7；人名 +26／更新 9），两 TBX 与两 MD 与 SEP-CN **逐字节一致**；新增 `thorndike termbase sync pull|push|status`（纯 Rust、禁 `unsafe`）与清单 `baseline/termbase/sync.json`（12 件 sha256＋逐键逻辑哈希基准）；门禁 `thorndike check termbase-sync` 并入 `check repo`／`check all`；`push --apply` 为“SEP-CN 只读”硬约束的唯一例外路径。
* **2026-12-31 全仓逐项审计与缓存／构建／清理治理**（`specs/089-cache-build-cleanup-optimization/`，ADR-0173）：逐项台账 `results/2026-12-31-audit-ledger.md`、既往重审 `results/2026-12-31-prior-audit-rereview.md`；修复 ADR-0170 引入的 fb2 缺源 CI 红灯（缺源显式跳过＋`W_FB2_SOURCE_MISSING` 告警，源在位完整比对）；最小适配 `sep-core/src/checks/clean.rs`（去 `html`、补根 `target` 分级候选、`--include-site` 生效、超预算 `W_CACHE_OVER_BUDGET` 告警、`_sources` 跳过），`sep clean --check --strict` 并入 CI 硬门；`[profile.dev]` 调试信息瘦身；模块化 release 预算（thorndike ≤10 MB／sep ≤16 MB）；CI 缓存键含 `rustc -V` 并增每周无缓存净构复验；经用户逐项复核清理 `target/` 可重建缓存与 38 项未跟踪日志／`__pycache__`，`_sources/` 与 `state/` 保留期内文件不动。**续（2026-12-31）**：088 五门落地（`rounds write` lane-scope＋R-17、`rounds check` 三谓词、`rounds alto --validate` 内置 ALTO 4.4 XSD 派生校验、`lane log` 哈希链；四个具名 Python 脚本删除）；C-10／D-06 落地（卷四 p.261 表台账 `baseline/transcription/vol4/`、`check transcription` 预转写卷告警、001 四件套同步）。
* **2026-12-30 全仓与三站点审计整改**（`specs/083-full-audit-and-remediation/`，ADR-0172）：只读审计 48 项（High 12／Medium 21／Low 11／Info 4）＋7 条交叉纠错，报告分三册存 `specs/083-full-audit-and-remediation/results/2026-12-30/audit/`（`00-INDEX.md` 为入口）。已落地：`sep check` 默认只读（`--write` 才刷新）；ADR 状态机读规范＋`tests/adr_index.rs`（172 篇头/索引一致）；`tests/json_validity.rs`（全仓 `.json` 解析）；CI `sep check layout`（layout 20 红清零）；SUMMARY 拒控制字符＋`<!-- summary-links: N -->` 对账；`links.yml` PR 站内硬门；主题 `cache-enabled`／`fmt` 门（gates 21 条）／`security.txt` 双落盘；主仓 `main` ruleset 仅 deletion＋non_fast_forward（`required_status_checks` 会拦直推，已撤）。**法律三项已补（2026-12-30）**：`RIGHTS.md` 分法域＋逐卷美国状态（评估存档于 `specs/083-.../legal-assessment.md`，不构成发布限制）；`ru/` 仅内部校对、不随站点发布；`NOTICE` 按登记重写。**原“仍后置”项后续核验（2027-01-01）**：`termbase render --dry-run`／`--out` 与 `content.rs` 非测试区 `unwrap` 清零（`lib.rs` `#![cfg_attr(not(test), deny(clippy::unwrap_used))]`）已随 ADR-0175（090）落地；L1 已按 D-24 重开（现为“重开待真实页试金石收口”，非待办的重开动作）；其余项以各规格现行状态为准。
* **084-W 扫描件水印的文件层清洗**（`specs/084-watermark-clean/`，ADR-0155；布局收口 ADR-0158）：58 本登记扫描件／49,859 页按四类载体分级处置。工具 `thorndike wm`（`census`／`extract`／`clean`／`verify`，纯 Rust、禁 `unsafe`，25 单测）已落地。对象类 2 本 bedrosian（1,910 页）已清洗；烘焙类 11 本／9,506 页（含底本卷 I、III、V、VI、VII、VIII）**9,453 页清洗、53 页 `non_cleanable`**（46 页 JPEG／RGB 封面书票＋7 页水印压深色内容，按 FR-04 不硬清）；45 本／38,441 页零载体登记；页数合计 49,859。2026-12-28 终验：PyMuPDF 逐页复算全绿（底带外零差异、原 0／255 零改动、底带非二值归零、字标区判定一致、`non_cleanable` 页原样未动）、Xpdf 文本层 13/13 逐字节相同、守恒／幂等全绿，证据 `specs/084-watermark-clean/results/2026-12-28-overlap-fix-acceptance.md`。活动渲染正本统一落 `_sources/clean/`（58 本：13 本 wmfree＋37 本零载体 textfree＋8 本无文字层原件副本，均无文字层、无水印；本地清单 `clean/manifest.json`），**不入库、不外发**，仅作本地转写渲染源（HathiTrust 条款见 `RIGHTS.md`）。
* **正本与派生归档**（2026-12-27 定、2026-12-28 单层化并按 ADR-0158 收口）：58 本原始正本归档于 `_sources/archive/originals.tar`（不压缩，成员为文件名，散落原件已删；`thorndike check sources` 从归档核对 58 件哈希）；派生件归档 `_sources/archive/derived-pdfs.tar`（5.935 GiB、101 个 PDF、逐件哈希 101/101 一致）；`wcheck`／`reference/abbyy`／`witnesses/ebook`／`textfree` 明文已删；`thorndike witness check --archive _sources/archive/derived-pdfs.tar --originals _sources/archive/originals.tar …` 从归档流式校验登记项（`archive_verified=48`、`originals_verified=48`、0 error／0 warning）。
* 八卷扫描底本（8）与对校本（50）共 58 本已登记哈希（`baseline/sources.json`、`baseline/alt-sources.json`）；翻译流程暂停，`zh/` 仅保留骨架；`ru/` 为俄语出版译本对照（J 组，D-17／ADR-0146），全局勘误表在 `baseline/errata/`（I 组，D-16／ADR-0145）。
* 目录与 SUMMARY（ADR-0160～0168）：`baseline/toc.json` 为唯一结构事实源（`volumes` 树内 `.md` 337＋目录路径 14 ＝去重 path **351**，由 `check_structure_counts` 在 `summary build --check` 复算；另卷根前置件 `00_Front_Matter.md` 8＋`Contents_Volume_II.md` 1 不入树，故 `en/` 正文 `.md` 共 346）；三语 SUMMARY 由 `thorndike summary build` 确定性生成、禁手改，`check all` 的 `summary-build` 门禁实拦漂移（ADR-0167）；`thorndike check summary` 验三语（727 链接，H1 比对忽略大小写）；卷三／四／六九本未列索引与卷四 `ERRATA AND ADDENDA` 已建文件并入目录（ADR-0165）；`incipit` 中文定名“开篇辞”（候选待术语员登记）；卷四 22 条自印勘误入 `errata-vol04`，新增 `comparison_type=printed_erratum` 与 `errata_page`（ADR-0166）；宪法升 **v1.3.0**、第 III 条单一事实源改 `baseline/toc.json`（ADR-0168）。
* `en/` 原文逐页转写与原文治理进行中（`specs/001-critical-en-base-text/`，rev 14 含 2027-01-01 执行补遗；**72 节点已完成 23**：J1–J3 已按 ADR-0170 回填完成，L1 按 D-24 重开未收口）：
  * A1–A6、C0、B0、G1、G3 已完成；A5 三页试金石（卷 I p.12、卷 III p.5、卷 VIII p.5）另计；
  * B 组正式转写 12 页：卷 VI 底本 `vol6_arlima` 扫描页 1–12（ok=5、blank=7；H2 台账已入库 2026-12-22），B 组覆盖率 12/50,252＝0.0239%（页当量口径；页图 12/49,859＝0.0241%；旧 43 本分母 36,525 为 2026-12-19 历史口径，不改写）；卷 I 第 1 章印刷页 1–11 为 000 阶段既有试点，H1 已完成溯源核订（9 条异文候选移交 D 组，`en/` 未改）；
  * **V1.2 lane 批 A（2026-12-30 重做，ADR-0169 追加）**：旧批（2026-12-29）按 `spec.md` §7-4 **作废**——30 份 staging 记录零 R-17 元数据、p.16→p.17 跨页续注（`as-`＋`cribed`）被拆为 `footnote`／`body`。重做 7 页×3 轮＝**21 份**落 `_sources/ocr/vol1_1929_dli/rounds/`（R-17 全字段：`session_id`／`model`／`created_at`／`image_sha256`／`output_sha256`），`rounds check` **21/21 ok**，`rounds compare` **7/7 全页共识、`diff_counts` 全空**。七项高倍裁定（`Mitteil.`／`Ilehn`／`p. 296`／`Ibid,`／`Assyr.-Babyl.`／`kamkal`／`Semitic.`），**三处推翻既有裁定**（`kamkal` 旧裁 `kankal`、`Semitic.` 旧裁 `,Semitic`、`Ilehn` 被两读误改 `Hehn`）；判据层另新增上标空白与撇号直／弯两项形态归一。证据 `results/2026-12-30-v12-batch-a-void-and-redo.md`。**断词 40 对旧未决已销案（2027-01-01）**：40 对属上述已作废旧批；用户 12-30 已裁方案 A（重做行结构）并经 Q2-A 重做为现行 21 份逐印刷行记录（各页三轮 `body` 行数一致、`rounds check --require-r17` 21/21 ok、`compare` 7/7 共识），ADR-0169 已补销案注，入库 `rounds-compare.jsonl` 已由 Rust 重生成。
  * H 组：H1–H6 全部完成（2026-12-22／12-23；H4 全量门禁与覆盖率实测见 `results/2026-12-23-audit-gates.txt`；H6 提交 `38d8ec9` 已推送）；I 组 I1 完成、I2 随 B／C／D；J 组 J1–J3 完成、J4 随翻译阶段；
  * 内容形态适配（rev 9／rev 12，D-19／D-24）：表格、图像与媒体、数学公式、化学式、特殊字符及其他特别内容按任务书 §1.1 与 `specs/001-critical-en-base-text/content-forms.md` §1–9 处理；**L1 按 D-24 重开**（2026-12-30 撤销 D-20：卷四 p.261 整页旋转排表证伪全卷 `not_applicable`；契约／Schema／工具／夹具已就位，卷四 p.261 表台账已建 `baseline/transcription/vol4/`，真实页试金石随 lane 首遇内容形态页补做）；**L2–L4 恢复随 B／E／F 执行**（未完成，不计入已完成节点，非“无对象保留”）；
  * 阶段 1.5（A7 候选取用）与 C–F 组为“已批准（待执行）”；无本地 OCR／本地 LLM 调用。
* 规则经四次再基线至 SEP-CN `9c61660f9`（ADR-0134）；`sep-core/` 164 文件完全独立副本（二 crate：`thorndike`＋`sep`；上游 161＋本书新增 3）；术语／人名库整本快照（terms 10,032 条／persons 4,934 条，`sep-cn` 剖面，ADR-0135）；`tools/data/` 8 件六轴数据表复用；7 份 SEP-CN 流程规格核心文本复刻（005／030／039／063／069／070／073，ADR-0136）；11 技能迁 `.specify/skills/`。
* 迁移总案与只读沙盘：`specs/081-sep-cn-full-reuse-and-flow-rehearsal/`（六轴、qchain、termbase 与多项 `sep check` 沙盘通过；翻译试金石待你另批）。
* 工程门禁：`cargo test --locked`、`cargo clippy --all-targets --locked -- -D warnings -D unsafe_code`、`cargo deny check`、`thorndike --json check toolchain`（工具链铁律）、`thorndike --json summary build --check`（三语 SUMMARY 禁手改，ADR-0167；并复算 `toc.json` 的 `paths_count`／`section_files_count`，ADR-0168）、`sep --json termbase check --kind terms|persons --idempotent`、`sep --json termbase render --kind terms|persons --check`、`sep --json termbase check-md --kind terms|persons`、`thorndike --json check termbase-sync`（同步清单与本地一致，ADR-0177）、`cargo run --locked --release --bin thorndike -- check repo`（本地全量用 `check all`；`repo`／`all` 均含 `summary-build` 与 `termbase-sync`）；CI 另跑 markdownlint 与覆盖率阈值（thorndike-core ≥90%／sep-core ≥60%）。工具链与依赖已按 ADR-0156 升级：Rust 1.101.0（gnullvm 宿主）、fancy-regex 0.22、tokio 1.55、`trim-paths = "object"`、`llvm-tools` 组件、Bun 1.5.0、markdownlint-cli2 0.25.0；本机旧版卸载待批。
