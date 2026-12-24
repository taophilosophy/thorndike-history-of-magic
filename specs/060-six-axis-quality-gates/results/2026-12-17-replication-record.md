# 复刻记录：SEP-CN 六轴判据表与试金石（2026-12-17）

* 对象：SEP-CN `specs/060-six-axis-quality-gates/` 的六轴任务清单（判据表＋tasks）与试金石（trial）材料。
* 纪律：SEP-CN 目录只读，未修改任何文件；复刻内容按本书适配后写入本仓 `specs/060-six-axis-quality-gates/`。

## 1 来源钉

* SEP-CN 仓库：`C:\Users\ykla\Documents\SEP-CN`（只读）
* 源提交：`86517e62b68b7cd89c7188f86c5111c8e82ea467`（2026-12-17 060 六轴复核：ADR-0079 状态收口、q3 误报与阈值入表、T0 基线）
* 源文件 SHA-256：

| 源文件（SEP-CN） | SHA-256 |
| ---- | ---- |
| `specs/060-six-axis-quality-gates/spec.md` | `6b68b9140ae404da2b131f2c92f6778b88004476b18ee85eb489c520bad1cc37` |
| `specs/060-six-axis-quality-gates/plan.md` | `760b4a48acd7afafb07526d654fe8a90ac83ea85c825db2619f8a1c5999ef2bb` |
| `specs/060-six-axis-quality-gates/tasks.md` | `3ef325ed1c664604ab5682ae9e6894686fade23849b0a2e6fdeab5e21ae87fbe` |
| `specs/060-six-axis-quality-gates/trial.md` | `11b54f6c1b9a9df8e821ae1995fe16698d9148a9a058b4104b72b6c5561d2c1f` |
| `specs/060-six-axis-quality-gates/checklists/q1-cite.md` | `fe97bcd4405d52c15acb244369940bc9deaaa0e5b7d24948afe09a0d8746dea2` |
| `specs/060-six-axis-quality-gates/checklists/q2-logic.md` | `43f13557ffeb27deb7a8d1179ef9f272137ae9519cf294b8e03014f9deabaf67` |
| `specs/060-six-axis-quality-gates/checklists/q3-grammar.md` | `298566967367fe0ed5738e91cb9c89a20d0ac0fa1572b02f5e386c91d47af414` |
| `specs/060-six-axis-quality-gates/checklists/q4-register.md` | `9d801c33fbe731a85654ee8bf9add80193dea8414f00c3e6ff2a5ed97b0bdd11` |
| `specs/060-six-axis-quality-gates/checklists/q5-measure.md` | `2f6a1019672ae1569fab52051486f63e86b1c425743f1531059364bebc0ada6d` |
| `specs/060-six-axis-quality-gates/checklists/q6-punct.md` | `6a1848a0e7ed441e5ab7761a92ff7a388d248b032c17c130c938a80e36c17d3b` |

## 2 本仓产出

| 产出（本仓） | 来源与性质 |
| ---- | ---- |
| `specs/060-six-axis-quality-gates/spec.md` | 复刻 SEP-CN `spec.md` 的方法论并按本书适配（状态机、来源、工具、试金石、待裁事项） |
| `specs/060-six-axis-quality-gates/plan.md` | 复刻 `plan.md` 并按本书适配（阶段、批次、风险、度量） |
| `specs/060-six-axis-quality-gates/tasks.md` | 复刻 `tasks.md` 并按本书适配（T-01–T-27；复刻完成 vs 待执行分明） |
| `specs/060-six-axis-quality-gates/trial.md` | 复刻试金石制度、SEP-CN 试金石经验摘录与模板，并按本书适配（试金石名单待翻译恢复后定） |
| `specs/060-six-axis-quality-gates/checklists/q1-cite.md` | 复刻 q1 引文锁定判据表（C-1…C-8／C-4b／C-4c） |
| `specs/060-six-axis-quality-gates/checklists/q2-logic.md` | 复刻 q2 逻辑一致性判据表（L-1…L-12） |
| `specs/060-six-axis-quality-gates/checklists/q3-grammar.md` | 复刻 q3 语法判据表（G-1…G-19 与阈值表） |
| `specs/060-six-axis-quality-gates/checklists/q4-register.md` | 复刻 q4 语域判据表（R-1…R-5、R-a…R-g） |
| `specs/060-six-axis-quality-gates/checklists/q5-measure.md` | 复刻 q5 计量判据表（M-1…M-10） |
| `specs/060-six-axis-quality-gates/checklists/q6-punct.md` | 复刻 q6 标点判据表（P-1…P-21） |
| `specs/060-six-axis-quality-gates/results/2026-12-17-replication-record.md` | 本记录 |

## 3 改动与偏差登记（逐项）

| 编号 | SEP-CN 原样 | 本书版 | 理由 |
| ---- | ---- | ---- | ---- |
| A-01 | 路径 `specs/060-six-axis-quality-gates/` | 同路径原样 | 继承规则 `rules/04` 已引用该路径（判据全文位置）；保留编号使引用可解析 |
| A-02 | 状态名旧名 `s2.5_checked`／`s1`／`s2`／`s2.4`／`S3`／`r1`／`r2` 与 `q1_cite_checked` 等 | 本仓状态名 `rv-02_checked`／`tr-03`／`tr-04`／`rv-01`／`rv-09`／`sg-01`／`sg-02`；`rv-03_checked`…`rv-08_checked` 为六轴节点；`q1`–`q6` 仅作轴标 | `rules/00-book-project.md` §5.2 经 `rules/naming.json`（ADR-0080）采用 `rv-*` 名；每表页首附映射 |
| A-03 | 原文对象为 SEP-CN `yuanwen`／`html/<slug>/index.html` | 本书 `en/<卷>/<章>.md` 原文转写、`_sources/` 扫描页图（只读）、`<!-- p.N -->`、`[^fn<页>-<序>]`、`baseline/transcription/` | 本书无 HTML 源；原文零信任来自扫描页直读（`rules/00-book-project.md` §2） |
| A-04 | SEP-CN 全量扫描数字（2417 文件、34458 片段、0.91%、约 1.27 万术语级、原任务分布等） | 标注“SEP-CN 原项目数据，非本仓实测”；本仓 T0 待翻译恢复后扫描建立 | 不得以他项目数字充当本仓证据（零信任与可追溯原则） |
| A-05 | 判据表机检承载体 `tools/*.py`（Python）、SEP-CN `prose.rs`／`grammar.rs` 等 | 本仓不复制 Python；改标“Rust 承载体待建（`thorndike-core` 或独立 crate）”，阈值表作为人审判据先存 | 用户全局要求尽量 Rust 且禁 `unsafe`；`rules/05/rust-engineering.md`、ADR-0102；SEP-CN 也已全量 Rust 化 |
| A-06 | SEP-CN 试金石三件 `adorno`／`abduction`／`aesthetics-existentialist` 与其结果 | 不移植；本仓 `trial.md` 只复刻制度、经验 G1–G6、报告模板；名单待翻译恢复后由 T0 扫描与用户裁定确定 | SEP-CN 词条属其项目语料；本书 `zh/` 尚无中译文本 |
| A-07 | `baseline/register-baseline.md`、`baseline/logic-baseline.jsonl`、`baseline/ja-loanwords.json`、`units.json`、`punct-rules.json`、语域词表等 | 保留为规范引用的“待建文件”，不虚称存在；已写入待办项（`tasks.md`） | 本仓当前不存在这些文件，不得伪造 |
| A-08 | 标准依据中的 SEP-CN 参考文献 `SEP《Guidelines and Policies for Entry Content》` | q1 改为引用本仓 `rules/07`、`rules/00-book-project.md` §4.6 与 ISO／GB 标准；删去该非本书来源 | 原书并无该指引；本书适用规则以本仓规则与标准为准 |
| A-09 | 判据编号（C／L／G／R／M／P） | 全部原样保留，未增删改号 | 判据可追溯；工具与凭据字段按同号对账 |
| A-10 | 个别照录笔误（如源 `q3` 的键名 `passive-bei`／`tense-adverb`） | 键名照录原样（仅改排版） | 与 SEP-CN 工具键名保持一一对应；如改名需另立 ADR／单测 |
| A-11 | 本书专属豁免 | q1 增 `en/` 页锚／脚注不入引文；q3 增原书英文古拼写不属中译语法；q5 增历史币制与页码数字排除；q6 增 `[^pgN]` 标记不属正文标点 | 本书体例（`rules/00-book-project.md`）特有元素，防误判 |
| A-12 | SEP-CN `verification.md`／`triple-proofreading.md`／`naming-*.md`／`results/*`／`bin/*` | 未复刻，登记为 SEP-CN 专属材料 | 以 SEP-CN 22 节点 pipeline、a 字头 161 件等为对象；本书状态链与语料不同，不能直接成立；待本仓状态机与工具就位后另立证明 |
| A-13 | SEP-CN `specs/064-flow-spec-audit/results/t219-rv0*.md`（逐件证据） | 不复制 | 属 SEP-CN 具体词条的执行凭证，非判据或清单正文 |

## 4 未决与待批准（汇总）

1. 六轴判据表中各轴机检工具是否以及何时 Rust 化（本记录与 `plan.md` 列为 pending，未开工）。
2. 语域样章基准、逻辑骨架金样本、日源词表、单位表、标点条款表等基准与数据表的建立与裁定。
3. 试金石名单须待中文翻译恢复并由 T0 扫描后定（当前无法定）。
4. 是否在 `rules/00-book-project.md` §5.2 增补六轴判据表路径与试金石指针（规则变更走 ADR）。
5. SEP-CN 规则基线（本仓继承 `rules/` 为旧快照，缺最新 ADR-0126 等）是否升级与适配，另行提案。

## 5 机检与验证

* `thorndike check doc-size`：通过（`files=248`、`issues=0`、`ok=true`、exit 0）。
* `thorndike check repo`：本轮写入前后一致，仍仅因根目录 `.workbuddy` 的 `E_JUNK` 红（治理未决项，见复核报告）；与本次写入无关。
* 纯文本自检：新增文件无直角引号（U+300C／U+300D）；判据编号行去重后共 79 条（C 系 10、L 系 12、G 系 19、R 系 7、M 系 10、P 系 21）。
* `markdownlint-cli2`：本机 `bunx` 包装缺 `bunx.exe`，已改由 `bun run <global>/markdownlint-cli2-bin.mjs` 实跑（只读）。`en/**/*.md` 为 0 issue（9 文件）；本批新增的 060 文档与生成的 `zh` 登记册仍报 MD060 表列对齐告警（表格式）；`rules/reference` 等继承文档存量告警未清。CI 以 `en/` 只读为硬门，默认规则面为告警级（见 `rules/05/ci-workflows.md`）。
* 判定：本轮交付为规格文档复刻（含判据表与制度），不是六轴执行结果，也不宣称本书译文通过六轴。

## 6 产出哈希（写入后复算；本记录自身不复列）

| 文件（本仓） | SHA-256 |
| ---- | ---- |
| `specs/060-six-axis-quality-gates/spec.md` | `9141a06b3ac987deab60f49ee9536add2a95aa9d12cb8684cb7c8429b55ef608` |
| `specs/060-six-axis-quality-gates/plan.md` | `c4336191c65b16bffe83398c138e2329eacc254b6a08c17cf6f57ef5e5000ffd` |
| `specs/060-six-axis-quality-gates/tasks.md` | `612e35981d3c98961a11de3f6d871bb458ba5ee6210b0d9727fa7fad878bf02f` |
| `specs/060-six-axis-quality-gates/trial.md` | `e44b5df258e7c1ed261635b334a2fd327517e7103458d7888c02db9d6cd14d73` |
| `specs/060-six-axis-quality-gates/checklists/q1-cite.md` | `6c9e47ad7d2e462711f0a2cbb560e6368dfb011013229fd89b9cc72d9aa326cd` |
| `specs/060-six-axis-quality-gates/checklists/q2-logic.md` | `d5e3ddfe1d704fbce084d1f5d31b87c6df4b5f37392e0e53193d42a7ba32e723` |
| `specs/060-six-axis-quality-gates/checklists/q3-grammar.md` | `e6c8891d685bf9ef2c284c52879c9bd1b1db1da7b59cebe59bd51e469ae22bdd` |
| `specs/060-six-axis-quality-gates/checklists/q4-register.md` | `adcbb6df039995ac529fc14754897a9c87b19beb09650f7ecfcc71d673cc8112` |
| `specs/060-six-axis-quality-gates/checklists/q5-measure.md` | `c5a3e25303eff4113b079c2a2204b7f8dccf98f7af391f5449a04f37ed8f840b` |
| `specs/060-six-axis-quality-gates/checklists/q6-punct.md` | `6ba78d290dabdbfecfc81f31007aba2916e1f8e87808eb9ab1ef5808e9351fc9` |

> 注：以上哈希为 2026-12-17 全部文件定稿后复算；本记录自身哈希不复列（自指不可）。

## 7 更正与补充（2026-12-18，不改写上文）

1. **`check repo` 已复绿**：§5 所记“仍仅因 `.workbuddy` 的 `E_JUNK` 红”为 2026-12-17 当时状态。ADR-0127 第 3–4 条已使 `check junk` 读取 `rules/layout.json` 单一源并在 `.gitignore` 增运行态例外；2026-12-18 复测 `thorndike check repo` 为 `ok`，`cargo test --locked` 102 单元＋6 CLI 集成全过，行覆盖率 93.17%（代码定稿后复测）。
2. **六轴规则接入已落地**：§4 第 4 项（是否在 `rules/00-book-project.md` §5.2 加六轴判据表路径与试金石指针）已由 ADR-0127 第 11 条落地；ADR-0128 二次再基线不改变该指针，不再是待裁项。
3. **规则基线升级已落地**：§4 第 5 项（继承 `rules/` 旧快照升级）已由 ADR-0127（首轮至 SEP-CN `86517e6`）与 ADR-0128（二次至 `a1c9a40ac`、CI 真实化）落地；ADR-0126 已入库（`git ls-files` 可查），ADR-0128 在当前工作树、尚未提交。
4. **六轴工具批准表述**：`tasks.md` E 节原记“2026-12-17 获批准”与同文件 B 组、`plan.md` 及本记录 §4 第 1 项的“待批准／未开工”矛盾；本仓无独立批准凭据，已改为“拟定、待批准”，工具 T-10–T-19 仍为 pending。§4 第 1 项继续有效。
5. **§6 哈希失效提示**：因 2026-12-18 修正 `spec.md`、`tasks.md`、`trial.md`，§6 所列为 2026-12-17 定稿版哈希，现仅具历史价值；修正后实测如下（`plan.md` 与六判据表未改，原哈希仍有效）：

| 文件（本仓） | 2026-12-18 SHA-256 |
| ---- | ---- |
| `specs/060-six-axis-quality-gates/spec.md` | `f0815771738d5afcdbc61ac0459b825f04505225a3aef171293dc3869419c89c` |
| `specs/060-six-axis-quality-gates/tasks.md` | `71f7aba93bac448d225a95049c9c5a3e1e3f6730379d84cf42731cd2eb6ef3fc` |
| `specs/060-six-axis-quality-gates/trial.md` | `8bfada900f28b26d18186dfd52d8f7a14988d7548be2c9091acf44ae09e8af51` |

> 本更正不篡改上文任何记录；§5 的红状态与 §6 的旧哈希为其时实测。
