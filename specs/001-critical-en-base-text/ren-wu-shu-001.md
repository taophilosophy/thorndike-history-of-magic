# 001 任务书：多版本直读转写、逐段校勘与 `en/` 学术底本建立（rev 3）

* 出单：2026-12-16（用户指令）；**rev 2 重写：2026-12-18**（适配 ADR-0127–0130 与规则再基线）；2026-12-19 文本同步（ADR-0131／0132，不执行任务）；**rev 3 全量复核补遗修订：2026-12-20（不执行任务）**；编号：`specs/001-critical-en-base-text`
* **状态**：A1–A6 已完成（A1 随 rev 2、rev 3 更新）；A5 试金石已完成；B6 卷 VI 首批（扫描页 1–12）已完成，B 组其余批次进行中／已批准（待执行）；A7、C1–C8、D1–D10、E0／E1–E9、F1–F5 于 2026-12-20 经用户全部批准（D-12），转**已批准（待执行）**；**C0 已于 2026-12-21 完成**；G1 已随 000 复核完成，G2 部分完成、G3 完成（执行状态以实际完成为准；rev 3 修订文本并新增补遗任务 C0／E0）
* 正本关系：本文件是任务正文与操作规则；`spec.md` 管方向、需求、标准基线与验收定义；`plan.md` 管阶段顺序与回退；`tasks.md` 是任务勾选摘要；`execution-log.md` 记执行证据（只追加）。冲突时以本文件任务定义与 `rules/00-book-project.md` 为准
* 上位与依据：宪法（v1.1.1）、`rules/00-book-project.md`、`rules/01`、`02`、`04`、`05/rust-engineering.md`、`06`、`07`、`08`、`09`、`10`、`11`；`baseline/sources.json`、`baseline/alt-sources.json`；`_sources/audit/baseline_verification-2026-12-16.md`；ADR-0127、0128、0129、**ADR-0130**、ADR-0131、ADR-0132、ADR-0134、ADR-0135、ADR-0136；`specs/081-sep-cn-full-reuse-and-flow-rehearsal/`；2026-12-16、2026-12-18、2026-12-19 与 2026-12-20 用户裁定（`spec.md` §0.2）
* 承办：主会话（ADR-0034 主代理单干，不派子代理）

## 0 使用规则

### 0.1 状态词

| 词 | 含义 |
| -- | ---- |
| 待执行 | 尚未开工；输入与验收明确 |
| 执行中 | 已开工未达验收，须列已完成量与剩余量 |
| 部分完成 | 有产物但验收未全过；列剩余项 |
| 待裁 | 依赖用户裁定；未裁前只做只读准备 |
| 留项 | 经 ADR／用户批准保留，不计完成；写复评条件 |
| 完成 | 验收全部通过且证据可复核；不以“已运行／已提交”代替 |

### 0.2 证据规则

1. 每个任务完成时在 `specs/001-critical-en-base-text/results/` 留：执行日期、输入哈希、命令或操作说明、输出摘要、文件路径与计数。
2. 计数须给口径与命令：副本数、页数、已转写页数、段落数、差异数、裁定数、未裁定数、lint 计数等；不引用旧报告数字。
3. 自报完成须可独立复算（F 组）；主会话以外的独立会话或用户抽核方为独立复算。
4. 不得手改 `baseline/sources.json`、`baseline/alt-sources.json`、`baseline/transcription/` 已有台账、`en/` 既有文件、`results/copy-registry.json`（A4 既成证据，不覆盖）；涉及这些路径的写入须按批批准并留 diff；新增登记另建文件并在 `execution-log.md` 留痕。
5. 写入 `en/` 只能由已裁定读法装配；不得以“先写后改”的方式把未裁定内容落到正本。
6. 新增 PDF 候选的检索、下载、借阅、登记全部留痕；下载或借阅前须用户逐项批准（D-10）。

### 0.3 任务组与依赖

| 组 | 名称 | 任务 | 依赖 |
| -- | ---- | ---- | ---- |
| A | 立项、基准、证明与 PDF 检索 | A1–A7 | 无 |
| B | 逐副本全页转写（会话模型直读） | B1–B8 | A 组；B1–B8 可按卷串行／分批 |
| C | 逐段对齐与版本比较（TEI P5＋JSONL） | C0 前置＋C1–C8 | C0 通过 ≥3 段试金石；卷比较需对应卷 B 完成 |
| D | 异文逐条裁定 | D1–D10 | 对应卷 C 完成 |
| E | `en/` 正本装配与页锚 | E0 试点归并＋E1–E9 | E0 经批准；对应卷 D 完成且 E9 门禁 |
| F | 验收、复算与收口 | F1–F5 | B–E 全部 |
| G | 登记维护与台账同步 | G1–G3 | 与 E 同批或另行批准 |

## 1 铁律（任何组不得违反）

| 编号 | 铁律 |
| ---- | ---- |
| R-01 | **禁止任何本地大模型行为**：不部署、不调用、不下载本地／离线 LLM 或其权重；不把任何本机模型用于 OCR、辨识、补全、翻译或裁定 |
| R-02 | **禁止使用本机资源进行 OCR**：不得运行 Tesseract、PaddleOCR、ABBYY、EasyOCR、Kraken 等 OCR 引擎或脚本；不得读取 PDF 内嵌文本层、IA `_djvu.txt`、Gutenberg、前次 OCR 结果作为底稿、候选或裁定依据 |
| R-03 | **会话模型直通**：所有文字辨读、转写、对照、裁定、译文均须由当前会话模型直接读取扫描页图完成；页图渲染（非 OCR）与哈希、页数、diff 统计、XML/JSON 校验属允许的本机机械操作 |
| R-04 | **禁止下载离线模型**：不得为 OCR／语言任务下载任何本地模型权重或运行环境；Lean 证明工具链不属此列（已获用户选择 Lean 4 形式化） |
| R-05 | **中文翻译冻结**：除用户明确批准，禁止一切 `zh/` 翻译、改写、补译；本轮及 B–F 组不得写入 `zh/` |
| R-06 | **所有已登记副本全量**：现为 8 底本＋35 对校本共 43 本；经 A7 批准新增的副本自动纳入；ABBYY 5 个与 calibre 电子书不纳入；不得先筛后弃、不得抽样跳本 |
| R-07 | **文字基准为初版初印（ADR-0130）**：八卷均以初版初印为文字基准；1929 订正二印及各卷后印次均作对校本／见证本；每处差异逐条定性裁定，禁止多数票、抽样代替、批量套改；后印更正须有证据方可采纳 |
| R-08 | **原样存真、不静默改字**：原书拼写／标点／误植照录并登记；不确定用 `[unclear]`／`[?]` 并挂起，不得猜补 |
| R-09 | **纯洁 `en/`**：正本仅原文与规定标记；无中文、无译注、无 OCR 噪声、无未裁定异文；markdownlint 只读全绿，不得放宽规则或对 `en/` 运行 `--fix` |
| R-10 | **入库边界**：PDF 与逐副本中间产物留 `_sources/`，不入 Git；Git 只收规则内的台账、裁定记录与正本 Markdown |
| R-11 | **可追溯**：每条裁定与每次批次记录来源副本、扫描页、印刷页、段落 id、TEI/JSONL 记录、页图位置、会话批次与时间；不得无证据断言 |
| R-12 | **页数注释（页锚）**：`en/` 每个印刷页界使用 `rules/00-book-project.md` §2.4 规定的 `<!-- p.N -->`／`<!-- p.xii -->`／`<!-- scan.N -->`；以初版初印文字基准本的印刷页标签为准，不以 PDF 页序代替；未印页码页用 `scan.N`，推定标签只入 `notes` |
| R-13 | **逐段比较**：C 组以段落为比较单元（保留页级对齐）；每段均有读数矩阵与差异记录；不得以页级汇总或抽样代替逐段比较 |
| R-14 | **标准与工具纪律**：比较格式按 `spec.md` §3.5 标准矩阵执行；TEI P5 为校勘正本，JSONL 为投影；新增工具用 Rust（禁止 `unsafe`），不新增 Python，落点在 `thorndike-core/`（不改 `sep-core/` 上游独立副本，ADR-0134）；不宣称虚假 ISO/GB 合规；不改 SEP-CN |
| R-15 | **逐页结构分析先行**：每页转写前必须由会话模型直接看页图完成版式结构分析并写入 `layout.jsonl`；至少覆盖页眉／页脚、页码位置、正文栏数、段落缩进与分段标志、边注侧别与原折行、脚注分栏与续接、表格／图版、页界断句断词、空白页／非原书页；结构分析未完成的页不得标 `ok`，不得以正文转写代替结构核对 |

## 2 五要素（ADR-0039／治理要求）

| 要素 | 本任务书落地 |
| ---- | ------------ |
| 作废条件 | 用户裁定停止或缩范围；R-01–R-04 任一条被放宽／违反；权威本不可得致无法逐条裁定；规则修订改变 `en/` 体例或文字基准；TEI／JSONL 不能守恒；独立复算不一致且无法归因 |
| 基准钉 | 43 个（及经批准新增）PDF 的 SHA-256（`baseline/sources.json`＋`baseline/alt-sources.json`）、`rules/` 与 `.markdownlint-cli2.jsonc` 哈希、Lean `v4.37.0`、TEI P5 v4.12.0、标准矩阵版本、开工时 `git rev-parse HEAD` |
| 试金石 | A5 三页试金石已完成（卷 I p.12、III p.5、VIII p.5）；C 组 TEI P5／JSONL 工具链采用前另做 ≥3 段试金石并留证；试金石不替代全量 |
| 独立复算 | F 组由非本批次执行会话或用户抽核：副本覆盖率、页／段覆盖率、差异定性闭合率、TEI↔JSONL 守恒、裁定记录、lint、Lean 重编译与 `en/` 页锚守恒 |
| 归因登记 | 发现错漏须归因到扫描质量／转写（会话读图）／段落切分／对齐／比较工具／裁定／装配／记录环节，记入 `execution-log.md` 或 `results/`；同一成因二次发案须升级防线 |

## 3 任务详述

### A 组：立项、基准、证明与 PDF 检索

#### 001-A1 任务书与四件套

* **状态**：完成（rev 1 2026-12-16；**rev 2 重写 2026-12-18**；**rev 3 复核补遗修订 2026-12-20**）。
* **任务**：建立并维护本任务书、`spec.md`、`plan.md`、`tasks.md`、`execution-log.md`；登记 user 裁定与既有约束；rev 2 适配 ADR-0127–0130、逐段比较、TEI P5、标准矩阵、页数注释与 PDF 检索要求；rev 3 复核补遗（2026-12-20）同步宪法 v1.1.1、四次再基线 ADR-0134–0136 与 C0／E0 补遗任务（不执行）。
* **验收**：五件文档齐备且互不矛盾；与 `rules/`／任务书要素（状态词、证据规则、五要素）对齐；有效引用现行规则；`execution-log.md` 只追加。
* **证据**：`specs/001-critical-en-base-text/` 文件列表、执行记录、hash 与门禁输出；`results/2026-12-20-001-full-review.md`、`results/2026-12-20-001-review-checks.txt`。

#### 001-A2 Lean 4 形式化证明

* **状态**：完成（2026-12-16）。
* **任务**：以 Lean 4（核心库 `Init`，无 Mathlib）建模副本、读数、裁定、动作与异文表；证明 `spec.md` §5.2 定理；工具链钉 `v4.37.0`；源码入 `bin/lean/Thorndike001.lean`，编译输出入 `results/lean-check.txt`。
* **验收**：`lean` 编译成功、退出码 0、无 `sorry`/`admit`；`#print axioms` 不含 `sorryAx`；无 Mathlib/lake 依赖；证明仅覆盖流程规则，不宣称原书内容正确。
* **证据**：源码哈希、`lean --version` 输出、编译日志、公理检查输出。

#### 001-A3 立项包机检

* **状态**：完成（2026-12-16；2026-12-18 rev 2 复核）。
* **任务**：对新增／改写 Markdown 跑 `doc-size` 与 markdownlint；确认新增文件不触发 `check repo` 新错误；记录输出。
* **验收**：新增文档无体积超限；markdownlint 对 `specs/` 文件 0 error；`thorndike check repo` 与本次新增相关的检查无新增 error。
* **证据**：`results/a3-checks.txt` 及 rev 2 门禁输出。

#### 001-A4 副本基线登记

* **状态**：完成（2026-12-18 补遗；**不得重做或覆盖**）。
* **任务**：生成 `results/copy-registry.json`：43 行的 `volume`、`copy_id`、相对路径、SHA-256、PDF 页数、图像宽度、版次／印次注记、角色；与 `baseline/sources.json`、`baseline/alt-sources.json` 对账。
* **验收**：43 行无缺无重；哈希重算一致；排除项单独列出不计入 43；对账差异为 0。
* **证据**：`results/copy-registry.json`（SHA-256 `aea189ff…`，不覆盖）、`results/2026-12-18-a4-check.txt`。

#### 001-A5 三页试金石

* **状态**：完成（2026-12-18）。
* **任务**：选取卷 I p.12、卷 III p.5、卷 VIII p.5 三页，由会话模型直读转写并验证页级台账、版式台账、`check transcription` 与 markdownlint 可行性；不替代全量。
* **验收**：3 页转写、台账、临时根 `check transcription` 与 lint 通过；发现记入试金石报告。
* **证据**：`results/2026-12-18-trial-stones.md`；`_sources/critical/ocr/<copy_id>/`。

#### 001-A6 PDF 候选检索与清单

* **状态**：完成（2026-12-18；**只查不下载**）。
* **任务**：联网检索 Internet Archive、HathiTrust、BHL、Google Books 等，核对页数／ppi／可访问性／印次线索，生成未纳入 43 本的额外候选与高清升级候选清单；不下载、不借阅、不登记。
* **验收**：清单标明检索日、方法、 identifier、卷、年份、页数、ppi、访问限制、与现行 43 本关系及建议；明确“未下载”。
* **证据**：`results/2026-12-18-pdf-candidates.md`。

#### 001-A7 候选取用、下载／借阅与登记

* **状态**：已批准（2026-12-20，D-12“全部批准继续”）；待执行（按 A6 清单与任务书逐项核验、留痕；未执行前不下载、不借阅、不登记）。
* **任务**：
  1. 用户逐项批准候选（公开下载／受限借阅／HathiTrust）；形成批准记录与来源清单。
  2. 下载或接收文件入 `_sources/`（不入 Git）；计算 SHA-256、字节数、PDF 页数、图像分辨率；校验文件完整性与版权页／书名页。
  3. 按 `rules/00-book-project.md` §1.3、§6 与 `baseline/README.md` 登记：更新 `baseline/sources.json`／`baseline/alt-sources.json` 或新增登记文件；新增文件须经 `thorndike check sources`／`check all`；A4 `copy-registry.json` 不覆盖，新增 `copy-registry-addendum-<date>.json`。
  4. 为各卷确定“初版初印转写本”：优先高分辨率、完整、可读、来源可靠者；其余初版初印副本为见证；后印本为对校本。
  5. 更新基准钉并入 `execution-log.md` 与 `spec.md`。
* **验收**：批准的每个候选有来源、哈希、页数、印次与角色记录；`check sources`／`check all` 通过；无未批准下载／借阅；A4 原文件未被改动；初版初印转写本清单明确。
* **证据**：批准记录、候选登记 JSON／Markdown、`thorndike check sources` 输出、`execution-log.md`。

### B 组：逐副本全页转写（进行中；后续批次已批准（待执行））

各卷任务 `B1`–`B8` 分别对应卷 I–VIII；每卷按登记副本数（现 7／8／4／4／4／6／6／4，共 43）全部逐页处理；经批准新增副本同步纳入。

* **输入**：该卷全部已登记副本 PDF；`rules/00-book-project.md` §2；本任务书 R-01–R-15；`spec.md` §2、§3.1。
* **任务**：
  1. 为每个副本建立 `copy_id` 与逐页页表：扫描页序、印刷页标签（无则 `scan.N`）、状态（`ok`／`unclear`／`missing`／`blank`）、页图来源参数；建立 `scan_page → printed_page` 对齐表。
  2. **每页先做版式结构分析**（页眉／页脚、页码、栏数、段落缩进、边注侧别与折行、脚注分栏与续接、表格／图版、页界断句断词、空白页与非原书页），写入 `layout.jsonl`；结构分析未完成的页不得标 `ok`，不得以正文转写代替结构核对。
  3. 由会话模型直接读取每页扫描图逐页转写，输出到 `_sources/critical/ocr/<copy_id>/`；每页记录与文本可定位；逐页包含脚注、边注、表格、图注、前置页与非原文页登记。
  4. 每页同时做段落切分：按 `spec.md` §3.1 生成 `paragraphs.jsonl`，保留跨页段落 `page_span` 与继续标记；段落文本与页文本可互相追溯。
  5. 每完成一本即做页数对账（已转写页数＝PDF 页数；异常页逐条说明）、结构记录对账与段落对账（无丢段、无无主段）。
  6. **脚注键与编号**（rev 3 补）：沿用 `fn<印刷页>-<原书序号>`；原书按章连续编号时保留原序号（如卷 III 印刷页 5 为 `fn5-7`，卷 VIII 印刷页 5 为 `fn5-3`…`fn5-6`），并满足页号前缀校验；跨栏／跨页续接按 `layout.jsonl` 成对字段记录。
* **验收**：该卷所有副本页覆盖率 100%；每页状态合法、无跳页；每页均有结构分析记录；每个段落有 `para_id` 与 `kind`；`[unclear]`／`[?]` 均挂记录；中间产物不入 Git。
* **证据**：`_sources/critical/ocr/<copy_id>/pages.jsonl`、`pages.md`、`layout.jsonl`、`paragraphs.jsonl`、批次日志；`results/b*-coverage.json`。

### C 组：逐段对齐与版本比较（已批准；C0 完成 2026-12-21，C1–C8 待执行；本轮不执行）

#### 001-C0 比较工具链前置（补遗，2026-12-20）

* **状态**：**完成（2026-12-21）**。证据：`contracts/tei-jsonl.md`、`results/2026-12-21-c0-tool-trial.md`、`results/c0-trial/variants.tei.xml`、`results/c0-trial/variants.jsonl`、`thorndike-core/src/tei.rs`、`thorndike-core/src/cli.rs`。
* **任务**：在 `thorndike-core/` 以 Rust 实现（禁 `unsafe`，不新增 Python，不改 `sep-core/` 上游副本）：TEI P5 正本解析与良构／一致性校验、`variants.tei.xml → variants.jsonl` 机械投影、计数守恒与 `para_id` 校验、`thorndike check` 入口（命令名另定）；先以 ≥3 段样本试金石（含一处结构差异、一处跨页段落、一处多副本同读）并留证；工具不承担辨字，不得替代会话模型直读（R-02／R-03）。
* **验收**：≥3 段试金石通过；同一 TEI 两次投影字节一致；XML 良构与结构校验 0 error；TEI↔JSONL 记录数守恒；单测、`cargo test --locked`、`cargo clippy --all-targets --locked -- -D warnings -D unsafe_code`、`cargo deny check` 通过；新增依赖入 `deny.toml`／DEPENDENCIES.md；输出入 `results/`。
* **证据**：`results/2026-12-21-c0-tool-trial.md`、`contracts/tei-jsonl.md`、`results/c0-trial/`、工具源码与提交、机检输出；未写 `en/`、`zh/`、`baseline/transcription/`。

各卷任务 `C1`–`C8` 对应卷 I–VIII；输出 TEI P5 校勘正本与 JSONL 投影。

* **输入**：对应卷 B 组全副本转写／段落产物；`spec.md` §3.1–§3.5；ADR-0130。
* **任务**：
  1. 以初版初印文字基准本建立该卷权威段落骨架；各副本按 `para_id` 对齐，登记缺段、增段、合并／拆分（`structure`）与页界差异。
  2. 逐段比较全部副本读数：原始层与对齐层分别统计；仅按登记规则忽略版式呈现差异，保留原始计数；不得归一化抹除潜在异文。
  3. 分类：`wording`／`punctuation`／`numeral`／`name`／`footnote`／`table`／`structure`／`typesetting_only`／`scan_artifact`；版式与扫描伪影单列，文字差异逐条进入 D 组。
  4. 生成 `baseline/witnesses/<volume>/variants.tei.xml`（TEI P5 第 13 章，parallel segmentation，`<app>`／`<lem>`／`<rdg>`／`<witness>`）；以 Rust 工具机械投影 `variants.jsonl` 并按 `para_id` 排序；`summary.md` 记统计。
  5. 工具链试金石：正式批量前以 ≥3 段做 TEI↔JSONL 投影、计数守恒与 XML 校验试金石（归 C0）；样本不过即停并修工具。
* **验收**：每卷每页每段均有读数矩阵（缺页／缺段有状态说明）；每页／每段原始差异数＝各类已分类数之和，未分类为 0；TEI 与 JSONL 记录数守恒；生成 `results/c*-diff-summary.json`；工具试金石通过。
* **证据**：`_sources/critical/align/<copy_id>.json`、`_sources/critical/variants/volN.raw.jsonl`、`baseline/witnesses/<volume>/variants.tei.xml`、`variants.jsonl`、`summary.md`、`results/c*-diff-summary.json`、命令与试金石输出。

### D 组：异文逐条裁定（已批准；待执行；本轮不执行）

各卷任务 `D1`–`D8` 对应卷 I–VIII；`D9` 勘误登记；`D10` 升级用户裁定。

* **输入**：对应卷 C 组差异清单与 TEI／JSONL 记录；`spec.md` §1.2、§3.4；ADR-0130。
* **任务**：
  1. 对每条文字差异（或同源成组差异，组内逐页／逐段列出）建立裁定记录：`variant_id`（`v<卷>-p<印刷页>-<序号>`）、`para_id`、各副本读数、`kind`、`verdict`、`authority_basis`、`chosen_reading`、`status`、`evidence`。
  2. **默认初版初印读法**；1929 订正二印与后印更正逐条审查，仅在证据充分时采纳后印读法（`author_revision`／`printing_correction`）；证据不足或冲突记 `unresolved` 并挂起。
  3. 初版初印自身误植（`original_misprint`）可采纳有证据的他本更正，并在 `baseline/errata/` 记原读法与更正依据；否则 `unresolved`。
  4. `unresolved` 逐条整理为待裁清单交用户；未裁定前不得写正本。
  5. 裁定写回 TEI 正本并重投影 JSONL；禁止绕过 TEI 直接改 JSONL。
* **验收**：所有文字差异 record 覆盖率 100%；`decided` 条有 `chosen_reading` 与证据；`unresolved` 条全部处于 `escalated`；无静默改字（每条入正本的字词差异可回溯到 `variant_id`）；TEI↔JSONL 一致。
* **证据**：`baseline/witnesses/<volume>/variants.tei.xml`、`variants.jsonl`、`summary.md`；`baseline/errata/`；`results/d*-adjudication-summary.json`；待裁清单。

### E 组：`en/` 正本装配与门禁（已批准；待执行；本轮不执行）

#### 001-E0 既有 000 阶段试点页归并（补遗，2026-12-20）

* **状态**：已批准（2026-12-20，D-12）；待执行。
* **对象**：`en/Volume_I_The_First_Thirteen_Centuries_of_Our_Era/01_Introduction.md`（000 阶段印刷页 1–11 试点，115 行）与 `baseline/transcription/vol1/{pages,layout}.jsonl`（各 11 行）。
* **任务**：按初版初印基准（ADR-0130）与 rev 2／3 体例逐页核对上述试点：页锚、脚注键、边注、段落与 `pages/layout` 台账；列出差异与处置候选（保留／补改／按 E 流程重做／替换）；报用户逐项批准后实施；未获批前不得覆盖或重写既有文件与台账（§0.2 第 4 条）。
* **验收**：`results/e0-legacy-pilot-review.md` 含 11 页逐页核对表、差异计数、建议与批准记录；既有文件哈希前后对比；若重做则按 E1–E8 流程留证。
* **证据**：上述报告、diff 与哈希、用户批准记录；未获批前零改动。

各卷任务 `E1`–`E8` 对应卷 I–VIII；`E9` 全书门禁。

* **输入**：D 组 `decided` 裁定、页级与段落台账、`rules/00-book-project.md` §2–§4。
* **任务**：
  1. 按卷／章装配 `en/<Volume_Folder>/<NN>_<English_Title>.md`；仅使用已裁定读法；写页锚注释、脚注标记与定义、边注加粗短句、表格与图注。
  2. **页数注释**：每个印刷页界落 `<!-- p.N -->`／`<!-- p.xii -->`／`<!-- scan.N -->`；章／文件起始页页锚置于第一行文字之前；其余页界置于上一页最后文字与下一页第一字之间（必要时可置于词内）；以初版初印文字基准本印刷页为准，不标译文页码，不写页码猜测。
  3. 同步／补齐 `baseline/transcription/<volume>/pages.jsonl` 与 `layout.jsonl`（字段按 `baseline/README.md`）；页锚集合、台账印刷页集合与脚注键一致。
  4. 对装配结果运行 markdownlint（只读、`--no-globs "en/**/*.md"`）与 `thorndike check repo`；如有错，回退到装配规则或按 `rules` 处置，不得为过门禁改规则或放宽配置。
* **验收**：对应卷 `en/` 文件齐全、H1 与命名合体例；markdownlint 0 error；`check repo` 相关检查 0 error；无中文、无未登记 `[unclear]`／`[?]`、无未裁定读法；页锚与台账守恒。
* **证据**：`en/` 文件、台账、机检输出入 `results/e*-lint.txt`、diff 统计。

### F 组：验收、独立复算与收口（已批准；待执行；本轮不执行）

* **F1 覆盖复算**：独立重算全部已登记副本×页数、B 组页覆盖率、段落覆盖率与缺／重页；核对 A4 登记未被覆盖、A7 新增登记合法。
* **F2 差异闭合复算**：核对 C 组原始差异数与 D 组裁定记录数、TEI 与 JSONL 记录数守恒；未裁定为 0 或全部经用户批准；核对初版初印权威执行情况（1929 订正不得静默覆盖初印）。
* **F3 门禁复跑**：markdownlint、`thorndike check repo`、Lean 重编译（`Thorndike001.lean` 不变性核验）、标准矩阵引用核验。
* **F4 禁译与边界核验**：`git diff` 证明 `zh/` 未改；`_sources` 未入库；排除项未被迁入对照；无本地 OCR／LLM 调用记录。
* **F5 收口报告**：`results/001-final-report.md`：各卷页数／段落数／差异统计／裁定统计、未决清单、复算差异、标准基线落实、候选与新增副本、遗留项与交给下一阶段（翻译仅在用户批准时启动）的输入。
* **验收**：F1–F4 复算与主记录一致（差异须归因）；F5 报告可供用户逐项复核；所有任务状态与 `tasks.md` 一致。

### G 组：登记维护与台账同步（按批准执行）

* **G1 `baseline/sources.json` 元数据校正**：**已执行**（2026-12-17 随 000 复核／ADR-0127；提交 `7d9f52b`）；卷 II 核验状态、卷 III–V 实际印次注记、卷 VI–VIII 初印状态已写入；`check sources` 43 本口径通过。
* **G2 版权／版次证据留档**：把既有 `_sources/audit/baseline_verification-2026-12-16.md` 与抽校结论接入最终报告引用；不重复抄录哈希；部分完成，待 F5。
* **G3 文字基准与规则同步**：**本批完成**（2026-12-18）：ADR-0130、`rules/00-book-project.md` §1.2、`baseline/README.md`、`baseline/sources.json` 注记与 `specs/000` 历史注记同步；A4 `copy-registry.json` 保持原貌。

## 4 交付顺序与批准点

1. **已完成（rev 2 本批）**：A1 rev 2 文档重写、A3 机检、A6 PDF 候选清单、G3 文字基准／规则同步、ADR-0130 落地；不改 `en/`、`zh/`、`baseline/transcription/` 已有台账、`copy-registry.json`。
2. **已获批准（2026-12-20，D-12），待执行**：A7 候选取用、下载／借阅与登记（按 `2026-12-18-pdf-candidates.md` 逐项）；优先初始初印高清卷 III／VII／VIII 与卷 I–II 初印优选本。
3. **B 组（进行中；后续批次已获批准（D-12），待执行）**：2026-12-18 起已开工，卷 VI 底本 `vol6_arlima` 扫描页 1–12 已完成（ok=5、blank=7）；后续批次按建议卷 VI→I→II→IV→V→III→VII→VIII 推进（低清卷待高清页图或初印优选本）；每卷转写完成即报页／段覆盖。
4. **已获批准（D-12），待执行**：C 组（先 C0 工具链试金石，再 C1–C8 逐段比较）与 D 组（D1–D10 逐条裁定）按卷推进；`unresolved` 列表交用户逐条裁定。
5. **已获批准（D-12），待执行**：E 组（先 E0 既有试点归并，再 E1–E9 装配正本）与 G 组登记维护，F 组独立复算与收口；翻译阶段须另获批准才可启动。
6. **2026-12-20 rev 3 复核补遗**：仅修订四件套文本、补基准钉、新增 C0／E0 补遗任务并记录用户 D-12 全部批准（状态转“已批准（待执行）”，仍不执行任何任务）；详见 `results/2026-12-20-001-full-review.md` 与本日志 2026-12-20 条。

## 5 版本与复核补遗记录

| 版本 | 日期 | 说明 |
| ---- | ---- | ---- |
| rev 1 | 2026-12-16 | 立项、Lean 证明与四件套 |
| rev 2 | 2026-12-18 | 文字基准统一初版初印、逐段比较、TEI P5＋JSONL、标准矩阵、页锚、A6／A7 |
| rev 2 同步 | 2026-12-19 | 规则三次再基线引用同步（不执行） |
| rev 3 | 2026-12-20 | 全量复核补遗修订（不执行）：宪法 v1.1.1／ADR-0134–0136 同步；R-01–R-14→R-01–R-15；新增 C0、E0；补脚注键、台账口径与边界；更新交付顺序与基准钉；用户 D-12 全部批准（状态转“已批准（待执行）”） |
