# 001 任务书：多版本直读转写、逐段校勘与 `en/` 学术底本建立（rev 15，含 2027-01-02 执行补遗）

* 出单：2026-12-16（用户指令）；**rev 2 重写：2026-12-18**（适配 ADR-0127–0130 与规则再基线）；2026-12-19 文本同步（ADR-0131／0132，不执行任务）；**rev 3 全量复核补遗修订：2026-12-20（不执行任务）**；**rev 4 底本升级：2026-12-21（D-13／ADR-0138／0140）**；**rev 5 多轮独立直读与多语种结构存储修订：2026-12-21（D-14；同步 D-13 的 57 本口径）**；**rev 6 审计整改剩余任务编入：2026-12-21（D-15；新增 H 组 H1–H6，不执行新任务）**；**rev 7 全局勘误表、默认正确文本原则与俄语译本对照：2026-12-22（D-16／D-17／D-18；新增 I、J 组；修订 R-07／R-08；卷 IV 收口 8＋50＝58）**；**rev 8 八路并行与文本层见证：2026-12-23（ADR-0147～0150；平衡八路 lane；新增 K 组 K1–K3；节点 65→68；卷 IV 改印页当量）**；**rev 9 内容形态适配：2026-12-23（D-19；新增 R-20–R-26、§1.1（细则全文 `content-forms.md`）与 L 组 L1–L4；节点 68→72；不执行任务）**；**rev 10 L1 收口：2026-12-24（D-20；八卷普查六类 `not_applicable`；节点 72、已完成 21；不执行新任务）**；**rev 11 页边段落小标题重分类与字段迁移：2026-12-26（D-22；页边短文字不是注释；`layout.jsonl` `margin_notes`→`margin_headings`，`en/` 保持段首加粗 run-in；不执行新任务）**；**rev 12 撤销 D-20 与 L1 重开：2026-12-30（D-24；V1.2 批 A 作废重做；节点 72、已完成 20）**；**rev 13 D-06 文档同步：2026-12-31（补登 D-21／D-23；ADR-0159 取代 OCR 成对条款；L1 重开与 L2–L4 恢复状态；卷四 p.261 表台账落地）**；**rev 14 子代理去上限化口径同步：2026-12-31（ADR-0176；实例数／并发数／波次数不设上限；`lane-phase.json` 状态源；`batch-log.jsonl` 单一事实源；不改任务节点）**；**rev 15 放行门口径统一与 D-25 裁定落实：2027-01-02（ADR-0187～0189；R-26 改为 K2 单门放行＋L1 真实页试金石随 lane 首遇补做；V1.2 七页按 R-17 裁定批准；新增 `rounds markdown` 导出；不改任务节点）**；编号：`specs/001-critical-en-base-text`
* **状态**：A1–A6 已完成（A1 随 rev 2、rev 3、rev 5、rev 6、rev 7、rev 8、rev 9 更新）；A5 试金石已完成；B6 卷 VI 首批（扫描页 1–12）已完成（单轮直读；rev 5 起须按新流程补足结构＋≥3 轮独立直读）；B 组其余批次进行中／已批准（待执行）；A7、C1–C8、D1–D10、E0／E1–E9、F1–F5 于 2026-12-20 经用户全部批准（D-12），转**已批准（待执行）**；**C0 已于 2026-12-21 完成**；**B0 多轮工具链随 rev 5 执行（2026-12-21，试金石完成，证据补齐 2026-12-22）**；G1 已随 000 复核完成，G2 部分完成、G3 完成；**H 组：H1（2026-12-23）、H2（2026-12-22）、H3（2026-12-23）、H4–H6（2026-12-23）完成**；**rev 7 新增 I 组（全局勘误表）与 J 组（俄语译本对照）：I1 完成（2026-12-22），J1–J3 完成（2026-12-22 初成、2026-12-30 改判部分完成、2027-01-01 按 ADR-0170 回填完成），I2、J4 待执行**；**rev 9 新增 L 组（内容形态适配）：L1 由 D-24 重开（D-20 撤销，卷四 p.261 实证整页旋转排表；契约／Schema／工具／夹具已就位，卷四 p.261 表台账已建），L2–L4 恢复随 B／E／F 执行**；节点 **72**、已完成 **23**（2027-01-01 J1–J3 回填口径，以 `spec.md` 状态行为准）；B1–B8 改由平衡八路 lane（V1.1／V1.2、V2.1／V2.2、V3+4、V5+8、V6、V7）承接（rev 8）；K1 已完成（2026-12-23）；K2／K3 已完成（2026-12-28）
* 正本关系：本文件是任务正文与操作规则；`spec.md` 管方向、需求、标准基线与验收定义；`plan.md` 管阶段顺序与回退；`tasks.md` 是任务勾选摘要；`execution-log.md` 记执行证据（只追加）。冲突时以本文件任务定义与 `rules/00-book-project.md` 为准
* 上位与依据：宪法（v1.3.0）、`rules/00-book-project.md`、`rules/01`、`02`、`04`、`05/rust-engineering.md`、`06`、`07`、`08`、`09`、`10`、`11`；`baseline/sources.json`、`baseline/alt-sources.json`、`baseline/toc.json`；`_sources/audit/baseline_verification-2026-12-16.md`；ADR-0127、0128、0129、**ADR-0130**、ADR-0131、ADR-0132、ADR-0134、ADR-0135、ADR-0136、ADR-0137、ADR-0138、ADR-0139、ADR-0140、ADR-0141、ADR-0142、ADR-0143、**ADR-0144、ADR-0145、ADR-0146**、ADR-0147、ADR-0148、ADR-0150、ADR-0153、ADR-0157、ADR-0158、ADR-0159、ADR-0160、ADR-0161、ADR-0162、ADR-0163、ADR-0164、ADR-0165、ADR-0166、ADR-0167、ADR-0168；`baseline/errata/errata.jsonl`、`baseline/ru-sources.json`、`baseline/ru-paragraphs.jsonl`；`specs/081-sep-cn-full-reuse-and-flow-rehearsal/`、`specs/082-quality-debt-remediation/`；2026-12-16、2026-12-18、2026-12-19、2026-12-20、2026-12-21、2026-12-22、2026-12-23、2026-12-25 与 2026-12-29–2026-12-30 用户裁定（`spec.md` §0.2，D-14–D-24）
* 承办：主会话（`rules/06-governance.md` ADR-0034 主代理单干；子代理期间性授权见 ADR-0176 与 `specs/001-critical-en-base-text/results/lane-phase.json`，子代理只做单轮独立直读、不裁定、不写库；旧 OCR 成对调用条款已由 ADR-0159 取代（2026-12-29），其数字上限与类型限定由 ADR-0176 取代（2026-12-31））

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
| B | 逐副本全页转写（会话模型直读；结构先行＋≥3 轮独立直读） | B0 前置＋B1–B8 | B0 通过 ≥3 页试金石；A 组；L1 契约／Schema／工具已就位（真实页试金石随 lane 首遇内容形态页补做，ADR-0187）；B1–B8 可按卷串行／分批 |
| C | 逐段对齐与版本比较（TEI P5＋JSONL） | C0 前置＋C1–C8 | C0 通过 ≥3 段试金石；卷比较需对应卷 B 完成 |
| D | 异文逐条裁定 | D1–D10 | 对应卷 C 完成 |
| E | `en/` 正本装配与页锚 | E0 试点归并＋E1–E9 | E0 经批准；对应卷 D 完成且 E9 门禁 |
| F | 验收、复算与收口 | F1–F5 | B–E 全部 |
| G | 登记维护与台账同步 | G1–G3 | 与 E 同批或另行批准 |
| H | 2026-12-21 安全审计与质量整改收尾（补遗，用户指示并入 001） | H1–H6 | 审计 R1–R11（ADR-0141／0142）已完成项为前提；H1 依赖卷 I 1923 底本，H2 依赖卷 VI 首批中间产物；H4 依赖 H1–H3；H5 依赖 H4；H6 提交范围须用户确认 |
| I | 全局勘误表（rev 7，D-16） | I1–I2 | I1 建表与工具（已完成）；I2 随 B／C／D 组逐段比较全量登记差异，D 组裁定闭合后汇总核对 |
| J | 俄语出版译本对照（rev 7，D-17） | J1–J4 | J1 工具与契约；J2／J3 转换与 1:1 段落守恒；J4 翻译阶段英俄交叉比较与对齐账（随翻译阶段另批） |
| K | PDF 文本层剥离与见证本（rev 8，ADR-0150） | K1–K3 | K1 工具与契约（双轨抽取／剥离／投影／校验）；K2 按卷流水剥离与对拍，某卷全绿方放行同名 lane；K3 登记与 F4 门禁 |
| L | 内容形态适配（rev 9／rev 12，D-19／D-24） | L1–L4 | L1 **重开**（D-24：D-20 撤销，卷四 p.261 实证整页旋转排表；契约、Schema、Rust 工具、夹具已就位，卷四 p.261 表台账已建）；L2–L4 恢复随 B、E、F 执行，不另开批次 |

## 1 铁律（任何组不得违反）

| 编号 | 铁律 |
| ---- | ---- |
| R-01 | **禁止任何本地大模型行为**：不部署、不调用、不下载本地／离线 LLM 或其权重；不把任何本机模型用于 OCR、辨识、补全、翻译或裁定 |
| R-02 | **禁止使用本机资源进行 OCR**：不得运行 Tesseract、PaddleOCR、ABBYY、EasyOCR、Kraken 等 OCR 引擎或脚本；不得读取 PDF 内嵌文本层、IA `_djvu.txt`、Gutenberg、前次 OCR 结果作为底稿、候选或裁定依据 |
| R-03 | **会话模型直通**：所有文字辨读、转写、对照、裁定、译文均须由当前会话模型直接读取扫描页图完成；页图渲染（非 OCR）与哈希、页数、diff 统计、XML/JSON 校验属允许的本机机械操作 |
| R-04 | **禁止下载离线模型**：不得为 OCR／语言任务下载任何本地模型权重或运行环境；Lean 证明工具链不属此列（已获用户选择 Lean 4 形式化） |
| R-05 | **中文翻译冻结**：除用户明确批准，禁止一切 `zh/` 翻译、改写、补译；本轮及 B–F 组不得写入 `zh/` |
| R-06 | **所有已登记副本全量**：现为 8 底本＋50 对校本共 58 本（2026-12-22 卷 IV 收口，ADR-0144；A4 原台账 43 本保持原貌，新增见 `copy-registry-addendum-2026-12-21.json` 与 `copy-registry-addendum-2026-12-22.json`）；经 A7 批准新增的副本自动纳入；ABBYY 5 个与 calibre 电子书不纳入；不得先筛后弃、不得抽样跳本 |
| R-07 | **默认正确文本按重印／再版（D-16／ADR-0145 修订 ADR-0130）**：以重印／再版读法为默认正确文本（按各卷已核验最新订正重印／再版；重印互异时全部登记并逐条裁定）；初版初印底本保留页锚与异文证据；1929 订正二印及各后印次逐条登记、不得多数票或整体套改 |
| R-08 | **差异全登记、不静默改字**：初印读法照录并登记于 `baseline/errata/errata.jsonl` 与见证；正本采用默认正确文本；手滑类（语法疏忽、重复、漏字、拼写／排印）直接改正、通常不出注；仅实质性差异或残留错误出注；所有差异均须登记，不得静默改写；不确定用 `[unclear]`／`[?]` 并挂起，不得猜补 |
| R-09 | **纯洁 `en/`**：正本仅原文与规定标记；无中文、无译注、无 OCR 噪声、无未裁定异文；markdownlint 只读全绿，不得放宽规则或对 `en/` 运行 `--fix` |
| R-10 | **入库边界**：PDF 与逐副本中间产物留 `_sources/`，不入 Git；Git 只收规则内的台账、裁定记录与正本 Markdown |
| R-11 | **可追溯**：每条裁定与每次批次记录来源副本、扫描页、印刷页、段落 id、TEI/JSONL 记录、页图位置、会话批次与时间；不得无证据断言 |
| R-12 | **页数注释（页锚）**：`en/` 每个印刷页界使用 `rules/00-book-project.md` §2.4 规定的 `<!-- p.N -->`／`<!-- p.xii -->`／`<!-- scan.N -->`；以初版初印文字基准本的印刷页标签为准，不以 PDF 页序代替；未印页码页用 `scan.N`，推定标签只入 `notes` |
| R-13 | **逐段比较**：C 组以段落为比较单元（保留页级对齐）；每段均有读数矩阵与差异记录；不得以页级汇总或抽样代替逐段比较 |
| R-14 | **标准与工具纪律**：比较格式按 `spec.md` §3.5 标准矩阵执行；TEI P5 为校勘正本，JSONL 为投影；新增工具用 Rust（禁止 `unsafe`），不新增 Python，落点在 `thorndike-core/`（不改 `sep-core/` 上游独立副本，ADR-0134；2026-12-21 安全审计经用户批准 R6–R9／ADR-0141 的 `sep-core/` 本地安全补丁及 H3 余项除外）；不宣称虚假 ISO/GB 合规；不改 SEP-CN |
| R-15 | **逐页结构分析先行**：每页转写前必须由会话模型直接看页图完成版式结构分析并写入 `layout.jsonl`；至少覆盖页眉／页脚、页码位置、正文栏数、段落缩进与分段标志、页边段落小标题侧别与原折行、脚注分栏与续接、表格／图版、页界断句断词、空白页／非原书页；结构分析未完成的页不得标 `ok`，不得以正文转写代替结构核对 |
| R-16 | **结构记录标准格式（ALTO 4.4）**：每页结构分析除 `layout.jsonl` 外，须按 ALTO XML 4.4（Library of Congress，`alto-4-4.xsd`，命名空间 `http://www.loc.gov/standards/alto/ns-v4#`）落 `alto/<scan_page>.xml`：`Page` 的 `PHYSICAL_IMG_NR`、`PRINTED_IMG_NR`、`LANG`／`OTHERLANGS`，`TextBlock`／`TextLine`／`String` 的 `LANG`、`BASEDIRECTION`（RTL 用 `rtl`）与阅读顺序；坐标以像素记录并与页图尺寸一致；结构记录未完成者不得开始正文转写，不得标 `ok` |
| R-17 | **每页 ≥3 轮独立直读**：每页文字辨读须由 ≥3 个相互独立的会话轮次完成；每轮须在新的独立会话／上下文中执行，不得读取、提示或复用其他轮次结果与既有转写；每轮独立完成结构分析＋全页转写（含脚注、页边段落小标题、表格、图注、非原书页登记），结果按 `rounds/rNN/` 分开存储；每轮元数据须含 `copy_id`、`scan_page`、`printed_page`、`round`、`session_id`、`model`、起止时间（ISO 8601）、`image_sha256`、`layout_sha256`、`languages`、`scripts`、`output_sha256`、`status`。**自动加轮**：任两轮差异、`[unclear]`／`[?]`、结构不一致、语言／文字归属歧义、低清或非拉丁文字页，须自动追加轮次，不设固定上限，直至全部轮次一致或交用户裁定；≥3 轮一致或经用户裁定后方可标 `ok`。OCR／图片识别子代理调用按现行口径：旧“成对调用 OCR1／OCR2（至多 10 对）”条款已由 ADR-0159 取代（2026-12-29），其数字上限与类型限定由 ADR-0176 取代（2026-12-31）——实例数、并发数、波次数不设上限，OCR1–OCR10 仅作角色标签、可用类型以宿主暴露为准，期间性授权以 `lane-phase.json` 为准且 ≤ 2027-03-31；子代理单轮独立直读、只读、不比较、不裁定、不落库 |
| R-18 | **多语种与多文字标注**：语言不限于英语；每页、每 block、每行与必要词级均按 BCP 47（RFC 5646／RFC 4647）标注语言标签（如 `en`、`la`、`fr`、`de`、`it`、`grc`、`he`、`ar`、`syc`、`cop`、`hy`），以 ISO 639 代码（ISO 639:2023 及 ISO 639-3 代码）为语言子标签、ISO 15924:2022 四位字母为文字子标签（如 `grc-Grek`、`he-Hebr`、`ar-Arab`）；**原文文字为主、标准化转写为辅**：保留原文字符（希腊文、希伯来文、阿拉伯文、叙利亚文、科普特文、亚美尼亚文等），转写（ISO 9／233／259／843／15919 或 ALA-LC，按文种）仅作辅助字段，不得替代原文；RTL 文本按 Unicode UAX #9 处理并记 `BASEDIRECTION=rtl`；Unicode 未编码字符以 TEI `<g>`／`<charDecl>` 登记；不做不可逆归一化，原始串与规范化串并存 |
| R-19 | **标准存储与比较**：逐页与逐轮结果按 **TEI P5 v4.12.0**（章 12 转写／章 13 校勘／章 15 表格·公式·图形／章 5 字符与字形）＋**ALTO XML 4.4**（版面结构与每轮）＋**JSONL（ISO/IEC 21778:2017）** 三件套存储；UTF-8、NFC 比较键（Unicode UAX #15）、UAX #29 词／字素边界、UTS #10 仅排序、ISO 8601-1:2019 时间、SHA-256 哈希；落点 `_sources/ocr/<copy_id>/rounds/rNN/`（每轮 `alto.xml`、`round.jsonl`）、`rounds-compare.jsonl`（逐页逐轮差异与共识）、`recognition.tei.xml`（轮次校勘正本）；差异按 `layout`／`wording`／`punctuation`／`numeral`／`name`／`footnote`／`table`／`table_structure`／`figure`／`caption`／`formula`／`chemical`／`symbol`／`glyph`／`structure`／`script`／`language`／`transliteration`／`scan_artifact` 分类，原始层与规范化层分别计数，不得抹除原始串；比较由 Rust 工具机械执行，不承担辨字 |
| R-20 | **内容形态先分类、全登记**：每页结构分析须同时登记 `content_types` 与 `content_regions`（表格、图版、地图、图表、图示、公式、化学式、符号串、乐谱、装饰、非原书页、其他）及区域坐标、阅读顺序、旋转与状态；不得把表格、图版、公式、符号串当普通正文静默带过；未分类者记 `other` 并停页请示 |
| R-21 | **表格结构保真**：表格以 TEI P5 §15.1 `<table>`／`<row>`／`<cell>` 为结构正本（跨行跨列 `@rows`／`@cols`）；`en/` 一律 Markdown 表；无表头用空表头，不得把首行数据提升为表头；跨行跨列内容置左上、被跨格留空、跨度只入台账；单元格内折行合并为单空格并留台账；跨页表单表连续，页锚内联于单元格词界；不得重复表头、拆表或造“续表”文字 |
| R-22 | **图像只裁原图、不重绘**：内容性图像只从页图原像素裁切；禁重绘、生成式补绘、去网、上采样、调色（必要色彩管理须留痕）；资产入 `en/assets/<volume>/` 并登记 `manifest.json`（哈希、裁切框、像素尺寸、来源页、权利状态）；装饰、藏书票、馆藏章、条码、水印、铅笔注不入正文 |
| R-23 | **公式与化学式按印本**：数学式、化学式、反应式、炼金符号按印本字符与排布转写；禁现代化、换算、演算、配平、分子量计算与 IUPAC 规范化；TeX 只入台账 `tex` 辅助字段，不入 `en/`；结构式按图版处理 |
| R-24 | **特殊字符以码位为准**：非 ASCII、符号、合字、缩写符、变音符与 RTL 文字按原字形与码位转写；禁近形替换、静默展开、删变音符、NFKC；未编码者以 TEI `<g>`／`<charDecl>` 登记，`en/` 未决前挂起；PUA／控制字符／U+FFFD 不得入正文 |
| R-25 | **不得以“排不出来”删改**：复杂表、旋转表、折页、谱表、占星盘、符印、未编码字等，纯文本不能保真时，应留台账、改用图版或挂起请示；不得改写、缩略、省略或以现代等价物替代 |
| R-26 | **内容形态门禁**：`content.jsonl`、`characters.jsonl`、`en/assets/<volume>/manifest.json` 与 `en/` 呈现须可机检；含内容形态的页面，内容记录未 `ok` 不得进入 E；F 组独立复算要求内容页覆盖率 100%、未解释符号 0、资产哈希 0 差、表格单元格守恒；**L1 契约／Schema／工具为 lane 前置（已就位）；真实页试金石随 lane 首遇内容形态页补做，补做前内容形态页 `content_status` 不得标 `ok`、不得入 E（ADR-0187）** |

### 1.1 内容形态适配总则（R-20–R-26）

1. **四原则**：印本保真先于现代可读性；结构先于文字；不得静默带过、静默改写或静默替代；台账可机检、裁定可追溯。
2. **分类码**（每页 `content_types`；一页可多码）：

| 码 | 名称 | 判据 | 主要处置 |
| -- | ---- | ---- | -------- |
| `text` | 纯文字 | 无表、图、式、符号群 | 常规转写 |
| `table` | 表格 | 有行列关系、格线或空白列位 | 细则 §2 |
| `figure` | 图像／图版 | 插图、版画、书影、地图、图表、占星盘、符印、折页图 | 细则 §3 |
| `formula` | 数学公式 | 运算符、关系符、分数、根式、上下标、度量算式 | 细则 §4 |
| `chemical` | 化学式／反应式 | 元素符号、分子式、反应箭头；结构式归 `figure` | 细则 §5 |
| `symbol_run` | 符号串 | 行星符、黄道符、相位符、炼金符、缩写符、计量符成组出现 | 细则 §6 |
| `music` | 乐谱 | 五线谱、纽姆谱或其它记谱 | 按 `figure`，只录题注 |
| `decoration` | 装饰 | 花饰、版头、尾饰、首字母、出版社标记 | 不入正文，仅 `layout` |
| `non_original` | 非原书 | 藏书票、馆藏章、条码、水印、铅笔注、贴签 | 不入正文，记遮挡 |
| `other` | 未分类 | 不能归入以上 | 停页请示，不得标 `ok` |

**台账**：`layout.jsonl` 增 `content_types`／`content_status`／`content_regions`；逐副本与逐卷增 `content.jsonl`（内容模型）、`characters.jsonl`（码位台账）、`en/assets/<volume>/manifest.json`（资产）；字段、枚举与状态口径见 `content-forms.md` §1。`pages.status` 只述文字；`layout.content_status` 另述内容形态完成度，两者均 `ok` 方可入 E。

**硬口径**：表格一律 Markdown 表（空表头、扁平跨度、跨页单表、页锚内联单元格）；图版只裁原图、不重绘、不上采样，资产与 manifest 同入库；公式／化学式按印本，不现代化、不配平、不演算，TeX 只入台账；特殊字符以码位为准，禁近形替换、静默展开、NFKC、PUA／控制字符；其他特别内容按 `content-forms.md` §7 分类，不能保真即挂起，不得删改。

**细则与工具**：全文见 `content-forms.md` §1–9（本任务书附件，与本节同等效力）；L1 据此建 JSON Schema 2020-12、`contracts/content-forms.md` 与 `thorndike content check`（命令名以契约为准），并以 ≥4 页试金石验证；L1 未过，lane 不得开工。

**门禁**：含内容形态的页面，`pages.status` 与 `layout.content_status` 均 `ok` 方可入 E；F 组复算内容页覆盖率 100%、表格单元格守恒、资产哈希 0 差、未解释符号 0；`other` 与未编码项为 0 或经批准。

## 2 五要素（ADR-0039／治理要求）

| 要素 | 本任务书落地 |
| ---- | ------------ |
| 作废条件 | 用户裁定停止或缩范围；R-01–R-04 任一条被放宽／违反；权威本不可得致无法逐条裁定；规则修订改变 `en/` 体例或文字基准；TEI／JSONL／内容台账不能守恒；内容形态被静默删改或以现代等价物替代；独立复算不一致且无法归因 |
| 基准钉 | 58 个（及经批准新增）PDF 的 SHA-256（`baseline/sources.json`＋`baseline/alt-sources.json`）、`rules/` 与 `.markdownlint-cli2.jsonc` 哈希、Lean `v4.37.0`、TEI P5 v4.12.0（章 5／12／13／15）、ALTO XML 4.4、ISO/IEC 21778:2017、JSON Schema 2020-12、Unicode UAX #15／#9／#29、BCP 47、标准矩阵版本、开工时 `git rev-parse HEAD` |
| 试金石 | A5 三页试金石已完成（卷 I p.12、III p.5、VIII p.5，单轮）；**B0 多轮与结构工具链试金石**（≥3 页、每页 ≥3 轮独立直读，含多语种／脚注／正文页与工具校验）于 2026-12-21 完成并留证；**L1 内容形态试金石**（≥4 页，覆盖 T1／T3 表、图版、公式／化学式、符号密集页；每页 ≥3 轮）为 lane 前置；C 组 TEI P5／JSONL 工具链采用前另做 ≥3 段试金石并留证；试金石不替代全量 |
| 独立复算 | F 组由非本批次执行会话或用户抽核：副本覆盖率、页／段覆盖率、差异定性闭合率、TEI↔JSONL 守恒、内容页覆盖率、表格单元格守恒、资产哈希、未解释符号、裁定记录、lint、Lean 重编译与 `en/` 页锚守恒 |
| 归因登记 | 发现错漏须归因到扫描质量／转写（会话读图）／段落切分／对齐／比较工具／裁定／装配／记录环节，记入 `execution-log.md` 或 `results/`；同一成因二次发案须升级防线 |

## 3 任务详述

### A 组：立项、基准、证明与 PDF 检索

#### 001-A1 任务书与四件套

* **状态**：完成（rev 1 2026-12-16；**rev 2 重写 2026-12-18**；**rev 3 复核补遗修订 2026-12-20**；**rev 4 底本升级 2026-12-21**；**rev 5 多轮独立直读修订 2026-12-21**）。
* **任务**：建立并维护本任务书、`spec.md`、`plan.md`、`tasks.md`、`execution-log.md`；登记 user 裁定与既有约束；rev 2 适配 ADR-0127–0130、逐段比较、TEI P5、标准矩阵、页数注释与 PDF 检索要求；rev 3 复核补遗（2026-12-20）同步宪法 v1.1.1、四次再基线 ADR-0134–0136 与 C0／E0 补遗任务（不执行）；rev 5（2026-12-21）落实 D-14：每页结构分析＋ALTO 4.4、每页 ≥3 轮独立直读与自动加轮、多语种／多文字标注、TEI／ALTO／JSONL 标准存储，并新增 B0 工具链前置任务。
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
* **证据**：`results/2026-12-18-trial-stones.md`；`_sources/ocr/<copy_id>/`。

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

#### 001-B0 多轮独立直读与多语种结构校验工具链（前置，rev 5 新增 2026-12-21）

* **状态**：完成（2026-12-21；工具链与试金石证据补齐 2026-12-22）。**试金石注**：3 页（卷 VI 扫描页 21／27／28）均 ≥3 个独立 `ok` 轮次（7／7／4），但轮次间仍有差异，`rounds compare` 判定 `consensus=false`、`needs_extra_round=true`，依 R-17 属自动加轮范围，不将页面标 `ok` 或计为转写完成；详见 `results/2026-12-21-b0-tool-trial.md`。工具以 Rust 落 `thorndike-core/`（禁 `unsafe`，不新增 Python，不改 `sep-core/`）。
* **任务**：实现并验证（1）轮次记录校验：`rounds check` 校验每轮 JSON（字段、状态、语言／文字标签、block 与 text 一致性）与每页 ≥3 个独立 `ok` 轮次、跨轮结构与文本一致性；（2）轮次比较：`rounds compare` 生成确定性的 `rounds-compare.jsonl`（逐页逐轮差异分类、共识与状态），同一输入两次输出字节一致；（3）ALTO 4.4 结构导出：`rounds alto` 由某页结构记录生成 ALTO 4.4 XML（`PHYSICAL_IMG_NR`、`PRINTED_IMG_NR`、`LANG`／`OTHERLANGS`、块／行／词与 `BASEDIRECTION`）；（4）以 ≥3 页真页（每页 ≥3 轮独立直读，含多语种缩略语页、拉丁文引文页、正文页）完成试金石并留证于 `results/b0-trial/`；工具不承担辨字，不得替代会话直读。
* **验收**：≥3 页试金石通过；每页 ≥3 个独立 `ok` 轮次且共识判定可复算；`rounds check`／`rounds compare`／`rounds alto` 单测与集成测试通过；同一输入两次比较输出字节一致；`cargo test --locked`、clippy、fmt、deny 通过；未改 `sep-core/`、`en/`、`zh/`、`baseline/transcription/`、`_sources/` 既有台账。
* **证据**：`thorndike-core/src/rounds.rs`、`results/b0-trial/`、`results/2026-12-21-b0-tool-trial.md` 与本日志 2026-12-21 条。

各卷任务 `B1`–`B8` 分别对应卷 I–VIII；每卷按登记副本数（现 10／14／5／5／5／7／7／5，共 58；卷 IV 底本＋4 对校）全部逐页处理；经批准新增副本同步纳入。

* **输入**：该卷全部已登记副本 PDF；`rules/00-book-project.md` §2；本任务书 R-01–R-26 与 §1.1／`content-forms.md`；`spec.md` §2、§3.1–§3.5。
* **任务**：
  1. 为每个副本建立 `copy_id` 与逐页页表：扫描页序、印刷页标签（无则 `scan.N`）、状态（`ok`／`unclear`／`missing`／`blank`）、页图来源参数；建立 `scan_page → printed_page` 对齐表。
  2. **每页先做版式结构分析**（页眉／页脚、页码、栏数、段落缩进、页边段落小标题侧别与折行、脚注分栏与续接、表格／图版、页界断句断词、空白页与非原书页），写入 `layout.jsonl` 与 ALTO 4.4 `alto/<scan_page>.xml`（R-16）；结构分析未完成者不得开始正文转写，不得标 `ok`，不得以正文转写代替结构核对。
  3. **内容形态登记**（R-20）：同一次结构分析中登记 `content_types`／`content_regions`（坐标、阅读顺序、旋转、`content_ref`／`asset_ref`）与 `content_status`；含表格、图版、公式、化学式、符号串、乐谱、装饰、非原书页者，先建 `content.jsonl`／`characters.jsonl` 记录，未完成不得标 `ok`；未分类记 `other` 停页请示。
  4. **每页 ≥3 轮独立直读**（R-17）：每轮在新的独立会话／上下文中由会话模型直接读取页图，完成结构分析＋内容形态登记＋全页转写，不得参考其他轮次或既有转写；逐轮结果与元数据写入 `rounds/rNN/`；由 `thorndike rounds check`／`rounds compare` 比较并输出 `rounds-compare.jsonl`；任两轮差异、`[unclear]`／`[?]`、结构或内容形态不一致、语言／文字歧义、低清或非拉丁页面自动加轮（无固定上限），直至全部一致或用户裁定。OCR 子代理调用按现行口径：旧“成对调用 OCR1／OCR2（至多 10 对）”条款已由 ADR-0159 取代（2026-12-29），其数字上限与类型限定由 ADR-0176 取代（2026-12-31）——实例数、并发数、波次数不设上限，OCR1–OCR10 仅作角色标签、可用类型以宿主为准，期间性授权以 `lane-phase.json` 为准且 ≤ 2027-03-31；子代理只执行单轮独立直读、只读、不比较、不裁定、不写仓库文件，主会话负责核对、裁定与留痕。
  5. **多语种标注**（R-18）：逐页、逐 block、逐行按 BCP 47 标注语言（ISO 639 代码）与 ISO 15924 文字；原文文字为主，转写（ISO 9／233／259／843／15919 或 ALA-LC）仅作辅助；RTL 按 UAX #9，ALTO `BASEDIRECTION=rtl`；非 Unicode 字符以 TEI `<g>`／`<charDecl>` 登记。
  6. **标准存储**（R-19）：每轮保留原始串、规范化串（NFC 比较键）与元数据（`session_id`、`model`、ISO 8601 时间、`image_sha256`、`layout_sha256`、`output_sha256`）；`recognition.tei.xml`（TEI P5 v4.12.0 章 5／12／13／15）为轮次校勘正本，`rounds-compare.jsonl`（ISO/IEC 21778）为机械投影；逐页文本可定位，包含脚注、页边段落小标题、表格、图注、前置页与非原文页登记。
  7. 每页同时做段落切分：按 `spec.md` §3.1 生成 `paragraphs.jsonl`，保留跨页段落 `page_span`、语言／文字标签与继续标记；表格、图版、公式、化学式、符号串各按其 `kind` 建段；段落文本与页文本可互相追溯。
  8. **内容形态转写**：按 `content-forms.md` §2–§7 完成表格、图版、公式、化学式与特殊字符；表格一律 Markdown 表并记 `table_model`；图版裁原图并登记候选资产；公式／化学式记 `printed_form` 与 `figure_positions`；特殊字符逐码位入 `characters.jsonl`；未编码、无法保真或权利未决者挂起，不得静默替代。
  9. 每完成一本即做页数对账（已转写页数＝PDF 页数；异常页逐条说明）、结构记录对账、轮次共识对账（每页 ≥3 个独立 `ok` 轮次且一致或经裁定）、段落对账（无丢段、无无主段）与内容形态对账（页级 `content_types`＝`content.jsonl`＋`characters.jsonl`＋manifest；未分类 0、未解释符号 0）。
  10. **脚注键与编号**：沿用 `fn<印刷页>-<原书序号>`；原书按章连续编号时保留原序号（如卷 III 印刷页 5 为 `fn5-7`，卷 VIII 印刷页 5 为 `fn5-3`…`fn5-6`），并满足页号前缀校验；跨栏／跨页续接按 `layout.jsonl` 成对字段记录。
* **验收**：该卷所有副本页覆盖率 100%；每页状态合法、无跳页；每页均有结构分析记录、ALTO 4.4 记录与内容形态登记；每页 ≥3 个独立 `ok` 轮次且轮次共识达成（或差异经用户裁定留档）；每个段落有 `para_id`、`kind` 与语言／文字标签；含内容形态的页面 `content_status=ok`；`[unclear]`／`[?]` 均挂记录；中间产物不入 Git。
* **证据**：`_sources/ocr/<copy_id>/pages.jsonl`、`pages.md`、`layout.jsonl`、`paragraphs.jsonl`、`content.jsonl`、`characters.jsonl`、`assets/`、`alto/`、`rounds/`、`rounds-compare.jsonl`、`recognition.tei.xml`、批次日志；`results/b*-coverage.json`。

### C 组：逐段对齐与版本比较（已批准；C0 完成 2026-12-21，C1–C8 待执行；本轮不执行）

#### 001-C0 比较工具链前置（补遗，2026-12-20）

* **状态**：**完成（2026-12-21）**。证据：`contracts/tei-jsonl.md`、`results/2026-12-21-c0-tool-trial.md`、`results/c0-trial/variants.tei.xml`、`results/c0-trial/variants.jsonl`、`thorndike-core/src/tei.rs`、`thorndike-core/src/cli.rs`。
* **任务**：在 `thorndike-core/` 以 Rust 实现（禁 `unsafe`，不新增 Python，不改 `sep-core/` 上游副本）：TEI P5 正本解析与良构／一致性校验、`variants.tei.xml → variants.jsonl` 机械投影、计数守恒与 `para_id` 校验、`thorndike check` 入口（命令名另定）；先以 ≥3 段样本试金石（含一处结构差异、一处跨页段落、一处多副本同读）并留证；工具不承担辨字，不得替代会话模型直读（R-02／R-03）。
* **验收**：≥3 段试金石通过；同一 TEI 两次投影字节一致；XML 良构与结构校验 0 error；TEI↔JSONL 记录数守恒；单测、`cargo test --locked`、`cargo clippy --all-targets --locked -- -D warnings -D unsafe_code`、`cargo deny check` 通过；新增依赖入 `deny.toml`／DEPENDENCIES.md；输出入 `results/`。
* **证据**：`results/2026-12-21-c0-tool-trial.md`、`contracts/tei-jsonl.md`、`results/c0-trial/`、工具源码与提交、机检输出；未写 `en/`、`zh/`、`baseline/transcription/`。

各卷任务 `C1`–`C8` 对应卷 I–VIII；输出 TEI P5 校勘正本与 JSONL 投影。

* **输入**：对应卷 B 组全副本转写／段落产物与 `content.jsonl`／`characters.jsonl`；`spec.md` §3.1–§3.5；ADR-0130／ADR-0145（D-16）。
* **任务**：
  1. 以初版初印文字基准本建立该卷权威段落骨架；各副本按 `para_id` 对齐，登记缺段、增段、合并／拆分（`structure`）与页界差异；表格按 `content_id`／单元格坐标对齐，图版按图版号与图注对齐，公式／符号按 `printed_form` 与码位对齐。
  2. 逐段比较全部副本读数：原始层与对齐层分别统计；仅按登记规则忽略版式呈现差异，保留原始计数；不得归一化抹除潜在异文；表格须比单元格文字与行列跨度，公式须比运算符／上下标／排布，符号须比码位，不得只比线性化文本。
  3. 分类：`layout`／`wording`／`punctuation`／`numeral`／`name`／`footnote`／`table`／`table_structure`／`figure`／`caption`／`formula`／`chemical`／`symbol`／`glyph`／`structure`／`script`／`language`／`transliteration`／`typesetting_only`／`scan_artifact`；版式与扫描伪影单列，文字、结构、符号与公式差异逐条进入 D 组。
  4. 生成 `baseline/witnesses/<volume>/variants.tei.xml`（TEI P5 第 13 章，parallel segmentation，`<app>`／`<lem>`／`<rdg>`／`<witness>`；表格／公式／图形按第 15 章）；以 Rust 工具机械投影 `variants.jsonl` 并按 `para_id` 排序；`summary.md` 记统计。
  5. 工具链试金石：正式批量前以 ≥3 段做 TEI↔JSONL 投影、计数守恒与 XML 校验试金石（归 C0）；含表格／公式的样本须另验单元格与公式结构守恒；样本不过即停并修工具。
* **验收**：每卷每页每段均有读数矩阵（缺页／缺段有状态说明）；表格、图版、公式、符号均有跨副本读数矩阵；每页／每段原始差异数＝各类已分类数之和，未分类为 0；TEI 与 JSONL 记录数守恒；生成 `results/c*-diff-summary.json`；工具试金石通过。
* **证据**：`_sources/align/<copy_id>.json`、`_sources/variants/volN.raw.jsonl`、`baseline/witnesses/<volume>/variants.tei.xml`、`variants.jsonl`、`summary.md`、`results/c*-diff-summary.json`、命令与试金石输出。

### D 组：异文逐条裁定（已批准；待执行；本轮不执行）

各卷任务 `D1`–`D8` 对应卷 I–VIII；`D9` 勘误登记；`D10` 升级用户裁定。

* **输入**：对应卷 C 组差异清单与 TEI／JSONL 记录；`spec.md` §1.2、§3.4；ADR-0130／ADR-0145（D-16）；全局勘误表 `baseline/errata/errata.jsonl`。
* **任务**：
  1. 对每条文字差异（或同源成组差异，组内逐页／逐段列出）建立裁定记录：`variant_id`（`v<卷>-p<印刷页>-<序号>`）、`para_id`、各副本读数、`kind`、`verdict`、`authority_basis`、`chosen_reading`、`status`、`evidence`。
  2. **默认取重印／再版读法（D-16）**：`chosen_reading` 默认与 `baseline/errata/errata.jsonl` 的 `default_text` 一致（各卷已核验最新订正重印／再版；重印互异时逐条裁定）；初印读法保存为证据；证据不足或冲突记 `unresolved` 并挂起。
  3. 分类与处置：手滑类（`slip_grammar`／`slip_duplication`／`slip_omission`／`slip_typo`）直接改正、不出注；实质性差异（`substantive`）与残留错误（`residual_error`）出注；纯排版差异（`typesetting_only`）仅登记；所有差异均登记入 `baseline/errata/errata.jsonl` 并保持 `classification`／`disposition`／`annotation_required` 一致；不得静默改写。
  4. `unresolved` 逐条整理为待裁清单交用户；未裁定前不得写正本。
  4.1 **AI 三读链（ADR-0149，2026-12-30 落地）**：常规条目由三读链终裁——一读、二读为不同子代理盲读（二读不得读一读产物与会话上下文；两读均不得以 `baseline/witnesses/textlayer/**` 为读法来源），第三读由主代理 100% 复核逐条（不得抽检）；三读全一致才落判，任一不一致转 `unresolved`，**禁止多数票**。裁定链登记入勘误表三字段 `adjudicator`／`second_read`／`escalation`；`adjudicator=ai_chain` 时 `evidence` 须含三读记录路径（`results/001-lane-V<n>/d-reads/<variant_id>.md`）。子代理禁写仓库文件，落盘仍由主代理完成。用户只收每卷七项定量摘要（`spec.md` §3.4；`results/d<卷>-adjudication-summary.json`）与 `unresolved` 全清单。
  5. 裁定写回 TEI 正本并重投影 JSONL；禁止绕过 TEI 直接改 JSONL；同步更新全局勘误表（D9／I2）。
  6. **内容形态裁定**：表格按单元格文字与结构分层（`table`／`table_structure`）；图版按图注与图版有无／错版／分段分层（`caption`／`figure`）；公式与化学式按 `printed_form`、运算符、上下标与元素顺序分层（`formula`／`chemical`）；符号按码位与字形分层（`symbol`／`glyph`）；重印现代化只在不改语义时记 `typesetting_only`，否则按 `substantive` 出注；不得以现代等价物整体替换。
* **验收**：所有文字、表格、图版、公式与符号差异 record 覆盖率 100%；`decided` 条有 `chosen_reading` 与证据；`unresolved` 条全部处于 `escalated`；无静默改字（每条入正本的字词／结构／符号差异可回溯到 `variant_id`）；所有差异已入全局勘误表且 `thorndike errata check` 通过；TEI↔JSONL 一致。
* **证据**：`baseline/witnesses/<volume>/variants.tei.xml`、`variants.jsonl`、`summary.md`；`baseline/errata/errata.jsonl`、`errata.md`；`results/d*-adjudication-summary.json`；待裁清单。

### E 组：`en/` 正本装配与门禁（已批准；待执行；本轮不执行）

#### 001-E0 既有 000 阶段试点页归并（补遗，2026-12-20）

* **状态**：已批准（2026-12-20，D-12）；待执行。
* **对象**：`en/Volume_I_The_First_Thirteen_Centuries_of_Our_Era/01_Introduction.md`（000 阶段印刷页 1–11 试点，115 行）与 `baseline/transcription/vol1/{pages,layout}.jsonl`（各 11 行）。
* **任务**：按初版初印底本与 D-16 默认正确文本原则（ADR-0130／ADR-0145）及 rev 2／3 体例逐页核对上述试点：页锚、脚注键、页边段落小标题、段落与 `pages/layout` 台账；列出差异与处置候选（保留／补改／按 E 流程重做／替换）；报用户逐项批准后实施；未获批前不得覆盖或重写既有文件与台账（§0.2 第 4 条）。
* **验收**：`results/e0-legacy-pilot-review.md` 含 11 页逐页核对表、差异计数、建议与批准记录；既有文件哈希前后对比；若重做则按 E1–E8 流程留证。
* **证据**：上述报告、diff 与哈希、用户批准记录；未获批前零改动。

各卷任务 `E1`–`E8` 对应卷 I–VIII；`E9` 全书门禁。

* **输入**：D 组 `decided` 裁定、页级与段落台账、`content.jsonl`／`characters.jsonl`／资产候选、`rules/00-book-project.md` §2–§4、`content-forms.md`。
* **任务**：
  1. 按卷／章装配 `en/<Volume_Folder>/<NN>_<English_Title>.md`；仅使用已裁定读法；写页锚注释、脚注标记与定义、页边段落小标题加粗短句、表格、图版链接与图注、公式与化学式。
  2. **页数注释**：每个印刷页界落 `<!-- p.N -->`／`<!-- p.xii -->`／`<!-- scan.N -->`；章／文件起始页页锚置于第一行文字之前；其余页界置于上一页最后文字与下一页第一字之间（必要时可置于词内，表格内置于跨页单元格词界）；以初版初印文字基准本印刷页为准，不标译文页码，不写页码猜测。
  3. **内容形态呈现**：表格按 `table_model` 装为 Markdown 表（空表头／扁平跨度／单表跨页）；图版裁图入 `en/assets/<volume>/` 并生成 `manifest.json`，`en/` 用 `../assets/<volume>/<file>` 链接与空 alt；公式与化学式按 `printed_form`，必要时用 `text` 围栏定宽块；不得插入 HTML、TeX 或未登记码位。
  4. 同步／补齐 `baseline/transcription/<volume>/pages.jsonl`、`layout.jsonl`、`content.jsonl`、`characters.jsonl`（字段按 `baseline/README.md` 与 `content-forms.md`）；页锚集合、台账印刷页集合、脚注键与内容记录一致。
  5. 对装配结果运行 markdownlint（只读、`--no-globs "en/**/*.md"`）、`thorndike check repo` 与 `thorndike content check`；如有错，回退到装配规则或按 `rules` 处置，不得为过门禁改规则或放宽配置。
* **验收**：对应卷 `en/` 文件齐全、H1 与命名合体例；markdownlint 0 error；`check repo` 相关检查 0 error；`content check` 0 error；无中文、无未登记 `[unclear]`／`[?]`、无未裁定读法；页锚与台账守恒；表格单元格、图版 manifest、符号码位守恒。
* **证据**：`en/` 文件、台账、`en/assets/<volume>/manifest.json`、机检输出入 `results/e*-lint.txt`、diff 统计。

### F 组：验收、独立复算与收口（已批准；待执行；本轮不执行）

* **F1 覆盖复算**：独立重算全部已登记副本×页数、B 组页覆盖率、段落覆盖率与缺／重页；核对 A4 登记未被覆盖、A7 新增登记合法；重算内容页覆盖率与 `content_types`／`content_regions` 覆盖。
* **F2 差异闭合复算**：核对 C 组原始差异数与 D 组裁定记录数、TEI 与 JSONL 记录数守恒；未裁定为 0 或全部经用户批准；核对 D-16 默认正确文本原则执行情况（重印／再版为默认正确文本，初印读法留证，所有差异入全局勘误表且无静默改写）；核对表格单元格、图版、公式与符号差异均已分类。
* **F3 门禁复跑**：markdownlint、`thorndike check repo`、`thorndike content check`、Lean 重编译（`Thorndike001.lean` 不变性核验）、标准矩阵引用核验；核对资产 manifest 哈希 0 差、裁切框不越页图、无上采样／重绘。
* **F4 禁译与边界核验**：`git diff` 证明 `zh/` 未改；`_sources` 未入库；排除项未被迁入对照；无本地 OCR／LLM 调用记录；`en/` 无 PUA／控制字符、无禁止 HTML／TeX、无未编码代理；**`witness check`（K3 并入）**：`thorndike --json witness check baseline/witnesses/textlayer/registry.json --archive _sources/archive/derived-pdfs.tar --originals _sources/archive/originals.tar` 退出 0、0 error、0 warning（`copies=48`、`archive_verified=48`、`originals_verified=48`、`pages_files=45`、`pages=39444`）。
* **F5 收口报告**：`results/001-final-report.md`：各卷页数／段落数／表格数／图版数／公式数／符号数／差异统计／裁定统计、未决清单、复算差异、标准基线落实、候选与新增副本、遗留项与交给下一阶段（翻译仅在用户批准时启动）的输入。
* **验收**：F1–F4 复算与主记录一致（差异须归因）；内容页覆盖率 100%、表格单元格守恒、资产哈希 0 差、未解释符号 0；F5 报告可供用户逐项复核；所有任务状态与 `tasks.md` 一致。

### G 组：登记维护与台账同步（按批准执行）

* **G1 `baseline/sources.json` 元数据校正**：**已执行**（2026-12-17 随 000 复核／ADR-0127；提交 `7d9f52b`）；卷 II 核验状态、卷 III–V 实际印次注记、卷 VI–VIII 初印状态已写入；`check sources` 43 本口径通过（2026-12-22 起为 58 本口径）。
* **G2 版权／版次证据留档**：把既有 `_sources/audit/baseline_verification-2026-12-16.md` 与抽校结论接入最终报告引用；不重复抄录哈希；部分完成，待 F5。
* **G3 文字基准与规则同步**：**本批完成**（2026-12-18）：ADR-0130、`rules/00-book-project.md` §1.2、`baseline/README.md`、`baseline/sources.json` 注记与 `specs/000` 历史注记同步；A4 `copy-registry.json` 保持原貌。

### H 组：2026-12-21 安全审计与质量整改收尾（补遗，rev 6；用户 2026-12-21 指示并入 001）

本组由用户 2026-12-21 指令“把你的剩余的全部任务编入001任务书”设立，承接全仓安全审计与质量审查（ADR-0141／ADR-0142）的剩余收尾。已完成项（R1–R3、R6–R8、R10、R11 立项及 R9 首批，见 ADR-0141／0142、`sep-core/BOOK-ADAPTATION.md` §4、`specs/082-quality-debt-remediation/`）不重复列任务；本组只收口尚未完成项，不改变 A–G 组任务定义、文字基准与 `zh/` 冻结约束。

#### 001-H1 卷 I p.1–11 1923 底本溯源核订（对应审计 R4）

* **状态**：**完成（2026-12-23）**。证据：`results/2026-12-21-vol1-p1-11-1923-provenance-review.md`（11 页页映表、结构核对全一致、36 脚注键与 14 条页边段落小标题一一对应、9 条异文候选移交 D 组）；直读证据 `state/audit-vol1-1923/`（OCR2 p.1–6、p.7–11 及独立复核、三轮定点精核；OCR1 通道故障留 `*.BLOCKED.md`）；未改 `en/` 正文。
* **任务**：
  1. 以 `baseline/sources.json` 的卷 I 1923 初版初印底本为准，核对扫描页 47–57 ↔ 印刷页 1–11、`pages.jsonl` 源哈希、`layout.jsonl` 结构记录、`en/Volume_I_The_First_Thirteen_Centuries_of_Our_Era/01_Introduction.md` 的页锚、页边段落小标题、脚注键与正文。
  2. 将 1923 底本与现有 `en/` 文本逐页比对，逐条登记异文候选（页、段、footnote 键、1923 读法、现有读法、类型、证据页图位置）；不得以 1929 后印读法静默覆盖 1923 读法。
  3. 产出 `results/2026-12-21-vol1-p1-11-1923-provenance-review.md`：含方法、底本／页图哈希、页映表、结构核对表、异文候选与未决事项；`pages.jsonl` 仅按 D-13 已批准的源哈希更新，不声称正文已按 rev 5 重转；若需改说明字段须逐项列 diff。
  4. 正文异文一律移交 001 D 组（D1／D9／D10）逐条裁定，未裁定前不写入 `en/`；本任务只做溯源核订与证据固定。
* **验收**：11 页逐页核对记录齐备；扫描页与印刷页映射、页锚、页边段落小标题、脚注键、源哈希核对可复算；异文候选逐条有页图证据并标明待 D 组裁定；`en/` 无未裁定改动；报告与哈希落 `results/`。
* **证据**：`results/2026-12-21-vol1-p1-11-1923-provenance-review.md`；`state/audit-vol1-1923/` 页图与裁片（不入库，仅本机复核）；`_sources/vol1_1923_umich.pdf`（SHA-256 `c67286b4…d477`）。

#### 001-H2 卷 VI 首批 12 页台账入库与机检（对应审计 R5）

* **状态**：**完成（2026-12-22）**。证据：`results/2026-12-21-vol6-ledger-migration.md`；`baseline/transcription/vol6/{pages,layout}.jsonl`（各 12 条）；`en/Volume_VI_The_Sixteenth_Century/00_Front_Matter.md`；`check transcription` 0 error、`check repo` 0 error、en 只读 lint 9 文件 0 issue。
* **任务**：
  1. 将 `_sources/ocr/vol6_arlima/{pages.jsonl,layout.jsonl}` 迁入 `baseline/transcription/vol6/`，核对 12 条记录（扫描页 1–12、`blank` 7 条、`ok` 5 条）与底本 `source_sha256` 一致。
  2. 依据 `pages.md` 装配 `en/Volume_VI_The_Sixteenth_Century/00_Front_Matter.md`：保留 H1，按原序落 `<!-- scan.1 -->`…`<!-- scan.6 -->`、`<!-- p.i -->`…`<!-- p.vi -->` 页锚及现有正文，不改写文字。
  3. 运行 `cargo run --locked --release -- check transcription`、`check repo` 与 `en/**/*.md` 只读 markdownlint，记录命令与输出；如因布局不符合检查器或语料限制确实无法入库，则另立 ADR 例外并同步 `BOOK-ADAPTATION.md`、`AGENTS.md`/任务文档进度口径，禁止“已完成”不可机检并存。
  4. 说明 B6 首批为 rev 5 前单轮旧流程产物，本任务只解决台账／骨架可机检，不将其追认为 rev 5 合规；其结构 ALTO 与 ≥3 轮独立直读缺口仍归 B 组后续批次。
* **验收**：`baseline/transcription/vol6/{pages,layout}.jsonl` 与 `en/Volume_VI.../00_Front_Matter.md` 入库一致；`check transcription` 0 error；`check repo` 相关门禁 0 error；en 只读 lint 0 issue；归因与 rev 5 缺口写明；无未批准改写文本。
* **证据**：`results/2026-12-21-vol6-ledger-migration.md`、命令输出与哈希；`baseline/transcription/vol6/`、`en/Volume_VI.../00_Front_Matter.md`。

#### 001-H3 sep-core 假绿与健壮性余项清点处置（对应审计 R9 余项）

* **状态**：**完成（2026-12-23）**。证据：`results/2026-12-23-r9-residual-review.md`；`sep-core/BOOK-ADAPTATION.md` §3；修补 `sep-core/src/checks/{math_zh,pairs,style}.rs` 与 `src/progress.rs`（缺输入／空扫 fail-closed），新增 3 组单测；`math_zh` 14／`pairs` 39／`style` 25／`progress` 13 项测试通过；实测 `seq check math-zh|style|pairs` 缺输入均退出 2（`E_INPUT`）、`progress` 缺基线退出 3（`E_BASELINE`）。
* **任务**：逐项核查并在“修复＋单测／回归”与“明确标为不适用／待适配并登记 082”之间作出处置，禁止未适配门禁空跑绿灯：
  1. `checks::math_zh`、`checks::style`／`pairs`、`checks::terms` 在缺输入、空输入或旧报告存在时的退出码、diagnostic 与 pass 状态；
  2. 五轴/六轴 `gate` 旧报告的时效与缺失输入处理（不以过期报告判绿）；
  3. `progress`、`stage_of`、`replay_state` 的缺失、损坏输入 fail-closed 行为；
  4. `catalog`、`stages` 等检查器的排序／确定性及缺失输入行为；
  5. 其余在 `sep check --all` 清单中依赖 SEP-CN 语料或目录布局者，按 `sep-core/BOOK-ADAPTATION.md` §3 与 `specs/082-quality-debt-remediation/` 分级登记为“不适用／待适配／有效”，并明确不得将 `sep check --all` 当作本书验收门禁。
* **验收**：逐项有结论、文件/函数落点与测试或拒因；能修者补测试并通过 `cargo test --locked`、`clippy`；不能修者已登记且无“空跑绿”文档表述；未扩大修改到未批准范围；`sep-core` 本地补丁仍按 ADR-0141 记录可回退。
* **证据**：`results/2026-12-23-r9-residual-review.md`、`sep-core/BOOK-ADAPTATION.md` §3／§4、`specs/082-quality-debt-remediation/spec.md` 更新。

#### 001-H4 全量门禁复验与覆盖率实测（审计收尾）

* **状态**：**完成（2026-12-23）**。证据：`results/2026-12-23-audit-gates.txt`。fmt／clippy／test（1,366 通过）／doc／deny 全绿；thorndike-core 行覆盖 90.63%（≥90%）、sep-core 73.54%（≥60%）；`sep termbase` 六项 ok；`check repo`／`check all`（58）ok；en 硬门 9 文件 0 issue；默认面基线 44,068／120；`zh/` 未改、`_sources`／`state` 未入库、无 `unsafe`／新增 Python。
* **任务**：按项目规则与 CI 同口径重跑并留输出：
  1. `cargo fmt --all -- --check`、`cargo clippy --all-targets --locked -- -D warnings -D unsafe_code`、`cargo test --locked`、`RUSTDOCFLAGS="-D warnings" cargo doc --no-deps --locked`、`cargo deny check`；
  2. `cargo llvm-cov` 行覆盖率，thorndike-core ≥90%、sep-core ≥60%（分 crate 统计口径与 CI 一致）；
  3. `sep --json termbase check --kind terms|persons --idempotent`、`sep --json termbase render --kind terms|persons --check`、`sep --json termbase check-md --kind terms|persons` 六项；
  4. `cargo run --locked --release -- check repo` 与本地全量 `check all`（58 本口径）；
  5. `bunx markdownlint-cli2 --config .markdownlint-cli2.jsonc --no-globs "en/**/*.md"` 硬门 0 issue；另记录默认规则面当前基线数字（不得以旧基线 717／103 或忽略告警面代替）；
  6. 检查 `zh/` 无改动、`_sources/`／`state/`／临时物未入库、无新增 Python 工具、无 `unsafe`。
* **验收**：全部命令结果、退出码、测试/覆盖率数字与日期落 `results/2026-12-23-audit-gates.txt`；任何失败按归因修复或如实登记，不修改门禁放水；覆盖率、测试计数用于 H5 文档更新。
* **证据**：`results/2026-12-23-audit-gates.txt`、命令输出；最终提交前再跑一次确认干净。

#### 001-H5 文档与治理收口（审计收尾）

* **状态**：**完成（2026-12-23）**。证据：`CHANGELOG.md` 新增与 Fixed 段；ADR-0141「验证结果」段；`thorndike-core/README.md`（覆盖率 90.63%、`errata`／`fb2`／`rounds` 命令）、`sep-core/BOOK-ADAPTATION.md` §2 测试计数（1,366 通过）；`rules/00` §6 新命令、`rules/05` markdownlint 基线 44,068／120、`README.md`／`AGENTS.md` 阶段口径（58 本／65 节点／已完成 18）；`execution-log.md` 历史口径勘误条。
* **任务**：
  1. `CHANGELOG.md` 增补 2026-12-21 安全审计与质量整改条目（摘要 R1–R11、ADR-0141／0142、H 组收尾）；
  2. `rules/adr/0141-全仓安全审计整改与sep-core本地安全补丁.md` 追加“验证结果”段（不改历史决策），记录 H4 的 fmt／clippy／test／doc／deny／覆盖率／termbase／check repo／markdownlint 实测；
  3. 清理活跃文档旧口径漂移：`60`／`52`／`35`／`43` 等历史数字与现行 `57` 本、`53`＋H 组节点口径逐处标注（历史 basename 不改写）；重点 `rules/00-book-project.md`、`rules/05/ci-workflows.md`、`AGENTS.md`、`README.md`、`thorndike-core/README.md`、`baseline/README.md`、`specs/README.md`、`rules/adr/README.md`；
  4. 更新 `sep-core/BOOK-ADAPTATION.md` §2 实测测试计数与 §3／§4 结论；更新 `thorndike-core/README.md` 覆盖率／检查计数；核对 `specs/082-quality-debt-remediation/spec.md` 与 ADR-0142 状态；
  5. 在 `specs/001-critical-en-base-text/execution-log.md` 追加历史口径勘误（2026-12-21 早先 D-13 文本曾记 60 本／52 节点，不重写原条，注明现行 **58** 本／**65** 节点，H1–H4 完成）；
  6. 核对 `baseline/README.md`、`RIGHTS.md`、`SECURITY.md`、`DEPENDENCIES.md` 与 ADR／标准登记无互相矛盾。
* **验收**：文档口径与 H4 实测一致；历史记录用只追加勘误，不篡改；文档体积与 markdownlint 只读通过；ADR-0141 验证段落与日志证据可互指；不再出现将未适配方门禁当有效绿门的表述。
* **证据**：上述文件 diff 与 `results/2026-12-23-audit-gates.txt`、`execution-log.md` 追加条。

#### 001-H6 审计改动集终审、提交与（经指示的）推送

* **状态**：**完成（2026-12-23）**。按主题 7 个中文一行提交（`8570200`／`3e5667a`／`a6df0f2`／`6dce66d`／`20f6ebf`／`94397e8`／`38d8ec9`）；推送 `origin/main` `18c155d..38d8ec9`，`HEAD`＝`origin/main`＝`38d8ec9`，工作树干净；未提交 `_sources/`／`state/`／构建产物，`zh/` 未改。
* **任务**：
  1. 终审 `git status`／`git diff` 与未跟踪文件，按来源区分本审计改动、并行会话 D-13／D-14 改动与既有历史改动；不把 `_sources/`、`state/`、临时裁片、构建产物或 `zh/` 改动带入提交；
  2. 按项目规则小步中文一行提交，只提交相关文件；提交前复核 `git diff --check`、工作树边界与必要门禁；
  3. 用户明确要求推送时再 `git push` 并核对 `origin/main` 同步；未获明确指令不得擅自提交／推送，不得改写历史；
  4. 提交后在 `results/2026-12-23-audit-gates.txt` 或日志追加 commit hash 与最终状态。
* **验收**：改动归属清晰、无越界文件、无敏感物；提交信息与范围合规；如推送则远端同步可核；未完成项在 H 组状态中如实保留。
* **证据**：`git log --stat`、`git status`、提交记录与推送输出。

### I 组：全局勘误表（rev 7，D-16／ADR-0145）

本组由用户 2026-12-22 指示设立：建立全局勘误表两份（1 份结构化机读、1 份人读），所有差异均登记，格式符合标准规范；确立“以重印或再版的为默认正确文本，通常不必专门加注；明显的语法疏忽、重复、漏字等‘手滑’性质错误在译文中直接改正、通常不必专门加注；仅对影响学术理解的实质性差异或残留错误出注”的内部原则，并写入任务书与勘误表。全局勘误表不是文字基准：`en/` 仍按 001 流程从底本与见证建立；勘误表登记并机检默认正确文本与出注判定。

#### 001-I1 全局勘误表规范、Schema、工具与建表（2026-12-22）

* **状态**：**完成（2026-12-22）**。
* **任务**：建立 `baseline/errata/errata.jsonl`（唯一机器事实源）与 JSON Schema 2020-12 `baseline/errata/errata.schema.json`；以 Rust 在 `thorndike-core/src/errata.rs` 实现 `thorndike errata check` 与 `thorndike errata render [--check]`（确定性、禁 `unsafe`、不新增 Python）；由工具生成人读 `baseline/errata/errata.md`（禁手改）；写入内部原则、字段字典、枚举与校验规则（`note` 仅 `substantive`／`residual_error` 且 `annotation_required=true`；`direct_correct` 仅 `slip_*`；`record_only` 仅 `typesetting_only`／`other`；`unresolved` 与 `status=unresolved` 成对；`default_text` 须等于默认来源读法；除 `typesetting_only`／`other` 外两读法须不同）；先录入卷 IV 已核实 4 条（E-0001–E-0004）；契约 `contracts/errata-jsonl.md`、说明 `baseline/errata/README.md`；同步 `rules/00-book-project.md` §1.2／§2.3、ADR-0145 与 001 四件套 rev 7。
* **验收**：`thorndike errata check` 通过（4 条，0 error）；`thorndike errata render --check` 一致；`cargo test --locked` 中 errata 单测通过；Markdown 只读 lint 0 issue；`rules/` 与任务书口径一致；标准引用（ISO/IEC 21778:2017、JSON Schema 2020-12、CY/T 170-2019 参照、GB/T 1.1-2020、ISO 8601-1:2019／GB/T 7408-2005）无虚假合规宣称。
* **证据**：`baseline/errata/{errata.jsonl,errata.schema.json,errata.md,README.md}`、`thorndike-core/src/errata.rs`、`specs/001-critical-en-base-text/contracts/errata-jsonl.md`、`results/2026-12-22-errata-i1.md`、`execution-log.md` 2026-12-22 条。

#### 001-I2 差异全量登记与维护（随 B／C／D 组）

* **状态**：待执行（随 B／C／D 组逐段比较推进；当前已登记 36 条（含卷 IV 22 条出版方自印勘误））。
* **任务**：随 B 组转写、C 组逐段比较与 D 组裁定，将初印与重印／再版之间及重印彼此之间的全部已核实差异（手滑、实质性差异、残留错误、纯排版／扫描伪影）逐条登记入 `baseline/errata/errata.jsonl`；按 D-16 判定 `classification`／`disposition`／`annotation_required`；`unresolved` 与 D10 待裁清单一致；每批后重跑 `thorndike errata check` 与 `render`，保持 `errata.md` 与机器源一致；与 `baseline/witnesses/` 互指。
* **验收**：D 组闭合时所有差异登记覆盖率 100%（无未登记差异、无无证据条目）；`thorndike errata check` 0 error；`render --check` 一致；未出注项与原则映射一致；计数与 `results/` 报告一致。
* **证据**：`baseline/errata/errata.jsonl`、`errata.md`、`results/` 各批登记统计、`execution-log.md`。

### J 组：俄语出版译本对照（rev 7，D-17／ADR-0146）

本组由用户 2026-12-22 指示设立：将 `_sources/1.fb2`（Книга I，第 1–12 章）与 `_sources/2.fb2`（Книга II，第 13–23 章；Елена Ламанова 译，Клуб Касталия，2018）转换为仓库根 `ru/` 的标准 GitBook 结构 Markdown，确保段落比较 1:1，供翻译阶段与 `en/` 交叉比较；俄译本仅作翻译参考，不作文字基准或异文裁定依据。俄译本仅覆盖原书卷 I 第 1–23 章；第 24–34 章与卷 II–VIII 无俄译，缺口如实登记。

#### 001-J1 俄语 FB2 契约与 Rust 工具（2026-12-22）

* **状态**：**完成（2026-12-22 初成；2026-12-30 因 `fb2 render --check` 红门按 ADR-0170 改判部分完成；2027-01-01 按 ADR-0170 复绿后下一次提交回填完成）**。
* **任务**：登记 `baseline/ru-sources.json`（`thorndike-ru-sources/v1`；两本 FB2 的 SHA-256、字节数、书目、译者、出版者、ISBN、章文件映射）；契约 `contracts/ru-fb2.md`；在 `thorndike-core/src/fb2.rs` 实现 `thorndike fb2 check <file>` 与 `thorndike fb2 render [--check]`（确定性、禁 `unsafe`、不新增 Python）；转换规则：标题 `#`／`##`、`<subtitle>` 并入正文首 `**边注**`、题词／诗歌引用块、`<emphasis>` 斜体、注释 `[^id]` 及文末定义、源 Markdown 特殊字符转义、`myheader`／`myfooter`／`empty-line`／`image` 不入正文；生成 `baseline/ru-paragraphs.jsonl` 1:1 段落清单；建立可扩展对齐账 `baseline/ru-en-alignment.schema.json` 与空骨架 `baseline/ru-en-alignment.jsonl`；`ru/README.md`、`ru/.gitbook.yaml`、`RIGHTS.md` 权利说明、`rules/layout.json` 与 `rules/01` 条目。
* **验收**：两本 FB2 单文件 `fb2 check` 通过；`fb2 render --check` 一致；每章源内容 `<p>` 数与渲染段数守恒（含脚注段数守恒）；`cargo test --locked` 中 fb2 单测通过；`ru/**/*.md` 只读 lint 0 issue；`thorndike check junk` 通过；`RIGHTS.md` 已声明俄译本权利。
* **证据**：`thorndike-core/src/fb2.rs`、`baseline/ru-sources.json`、`baseline/ru-paragraphs.jsonl`、`baseline/ru-en-alignment.schema.json`、`contracts/ru-fb2.md`、`results/2026-12-22-ru-fb2-conversion.md`、`execution-log.md` 2026-12-22 条。

#### 001-J2 卷 I 第 1–12 章转换与段落守恒（Книга I）

* **状态**：**完成（2026-12-22 初成；2026-12-30 因 `fb2 render --check` 红门按 ADR-0170 改判部分完成；2027-01-01 按 ADR-0170 复绿后回填完成）**。
* **任务**：由 `thorndike fb2 render` 生成 `ru/Volume_I_The_First_Thirteen_Centuries_of_Our_Era/` 下前言 `Book_I_Foreword.md` 与第 1–12 章文件（01–12）、卷前置页 `00_Front_Matter.md`；输出 `ru/SUMMARY.md` 对应条目；生成段落清单（书 1：865 块＝正文 786／题词 6／诗歌 1／脚注 72；边注 431）；核对 `fb2 render --check` 与章节号。
* **验收**：12 章＋前言＋前置页齐备；源 `<p>` 与渲染段 1:1 守恒；`baseline/ru-paragraphs.jsonl` 记录与文件哈希一致；lint 0 issue。
* **证据**：`ru/Volume_I_The_First_Thirteen_Centuries_of_Our_Era/`、`ru/SUMMARY.md`、`baseline/ru-paragraphs.jsonl`、`results/2026-12-22-ru-fb2-conversion.md`。

#### 001-J3 卷 II 第 13–23 章转换与段落守恒（Книга II）

* **状态**：**完成（2026-12-22 初成；2026-12-30 因 `fb2 render --check` 红门按 ADR-0170 改判部分完成；2027-01-01 按 ADR-0170 复绿后回填完成）**。
* **任务**：由 `thorndike fb2 render` 生成 `ru/Volume_I_The_First_Thirteen_Centuries_of_Our_Era/` 下前言 `Book_II_Foreword.md` 与第 13–23 章文件（13–23）；输出 `ru/SUMMARY.md` 对应条目；段落清单（书 2：507 块＝正文 449／题词 2／诗歌 1／脚注 55；边注 264）；核对 `fb2 render --check`。
* **验收**：11 章＋前言齐备；源 `<p>` 与渲染段 1:1 守恒；清单哈希一致；lint 0 issue。
* **证据**：`ru/Volume_I_The_First_Thirteen_Centuries_of_Our_Era/`、`ru/SUMMARY.md`、`baseline/ru-paragraphs.jsonl`、`results/2026-12-22-ru-fb2-conversion.md`。

#### 001-J4 翻译阶段交叉比较接入与英俄对齐账（随翻译阶段）

* **状态**：待执行（依赖翻译阶段启动获批与 `en/` 对应章节转写完成）。
* **任务**：在翻译阶段按章对照 `ru/` 俄译本；按 `baseline/ru-en-alignment.schema.json` 逐段补录 `baseline/ru-en-alignment.jsonl`（`one_to_one`／`split`／`merged`／`ru_only`／`en_only`／`unresolved`，附证据与状态）；俄译本仅作参考，不作为文字基准、异文裁定或译文底稿；不得据俄译本静默改写 `en/`；对齐差异与俄译误译记入翻译记录或勘误注记，必要时回报用户。
* **验收**：对齐账覆盖已翻译章节；每段有 `ru_para_id` 与 `en` 定位或明确 `unresolved`；无据俄译本改写 `en/` 的记录；版权与引用合规（`RIGHTS.md`）。
* **证据**：`baseline/ru-en-alignment.jsonl`、翻译批次记录、`execution-log.md`。

### K 组：PDF 文本层剥离与见证本（rev 8，ADR-0150）

* **目的**：把 58 本扫描的 PDF 文本层从转写链路中彻底摘出——生成无文本层的渲染副本，另把文本抽成结构化见证本，只供 C／D 比对参考。
* **铁律**：原件只读、不覆盖、不改名；见证本非权威（等同 PG 文本，只能触发回看页图）；页序不变、不删页；抽取不做辨字；B 组禁读禁写。
* **八项要点**：双轨对拍（纯 Rust 与 poppler 各一遍，逐页比，一致才入库）；明文单存（只存 `pages.jsonl`，`flow` 由 `witness project` 重建）；唯一渲染源（lane 只能从 textfree 副本渲染）；同权分级（底本与对校同权，按 producer 与乱码率分 ok／partial／garbage／disputed）；三档差异（none／minor／major，major 强制回看）；按卷流水放行；`disputed` 由主会话回判；见证本对翻译阶段只读开放（仅定位用词，不作译文依据）。
* **归一化**：仅 NFC，禁 NFKC／NFKD（兼容折叠会抹掉 D1 已裁的 `ﬁ`／`Æ` 连合字母证据）；不做 casefold、不纠正拼写、不删变音符；`pages` 层保留行末连字符。

#### 001-K1 工具、契约与探测

* **状态**：**完成（2026-12-23）**：58 本探测表 `yes` 46／`no` 12／`garbage` 0（`results/001-k1/2026-12-23-textlayer-probe.md`）；工具试金石（`results/001-k1-tool/2026-12-23-k1-tool-trial.md`）与 B 轨对拍账（`results/001-k1-btrack/2026-12-23-btrack.md`）出齐；契约与 `thorndike witness extract｜strip｜project｜check` 就位。
* **任务**：`thorndike witness extract｜strip｜project｜check`；契约 `contracts/textlayer-witness.md`；A／B 两轨实现；探测 58 本文本层存在性与 producer（`alt-sources.json` 已记 50 本中 40 有、10 无；**8 本底本无该字段，须优先实测**）。
* **验收**：2 本试金石（`vol6_arlima`＋`vol1_1923`，已有既成转写可对照）两轨跑通、对拍账出齐；58 本探测表出齐；`check repo` 不受影响。

#### 001-K2 全量剥离、抽取、对拍、清洗、归一化

* **状态**：**完成（2026-12-28）**：两波 58 本（45 本剥离／13 本 no-op），四项审计与页框 0 差异；ADR-0152 §3.4 附表 13 行标定（卷 IV 底本 `not_used`，词界缺陷已修、L6 0.2163→0.969 仍低于门槛）；259 页 `disputed` 回页图 0 例 `missing_line`，分类回写 122 `disputed_reviewed_no_missing`／71 `layout_complex_index`／64 `not_applicable`／2 `layout_special`；4 处 `unclear`／另案销案（`vol3_1934_zl-5c157f2b` p0802 倾斜透印附录、`vol4_1934_zl-6770f786` p0283 旋转拉丁表、`vol4_1934_zl-6770f786` p0006 镜像透印空白、`vol8_1958_zl-611995c7` p0006 灰底空白）；45 本 1,152 页渲染哈希 `unexpected=0`（`results/001-k2/2026-12-24-k2-vi-i-ii.md`、`results/001-k2-wave2/2026-12-24-k2-iii-iv-v-vii-viii.md`、`results/001-k2/2026-12-25-disputed-visual-review.md`、`results/001-k2/2026-12-28-disputed-disposition.jsonl`、`results/001-k2/2026-12-28-disputed-disposition.md`、`results/001-k2/2026-12-25-render-hash-audit.md`）；活动渲染正本已由 084-W／ADR-0158 统一 `_sources/clean/`。
* **任务**：按卷流水；卷 II／I／VI 先抽。剥离副本落 `_sources/clean/<copy_id>.pdf`（不入库）；页级见证落 `baseline/witnesses/textlayer/<copy_id>/pages.jsonl`（明文入库）；对拍账 `parity.jsonl`；差异账 `textlayer-diff/<vol>.jsonl`。
* **清洗**：删扫描封面文字、馆藏印记／书 plate、条码、水印、ABBYY 垃圾层、与相邻页逐字相同的页眉页脚、控制字符与私用区字符；**不**删正文、页边段落小标题、脚注、图题、印页数字；不删页、不改页序。
* **验收**：页数守恒；页图同哈希（每副本抽查 ≥20 页＋全部异常页）；**双轨词级 token 覆盖达该卷标定门槛**（ADR-0150 条 4.5／附表）；`disputed` 逐页有回看记录；`witness check` 全绿。某卷全绿即放行同名 lane。

#### 001-K3 登记与门禁

* **状态**：**完成（2026-12-28）**：45 本入册 39,444 页＋`baseline/sources.json` `text_layer` 补登 8 条（2026-12-24，`results/001-k3/2026-12-24-witness-registry.md`）；`witness registry` 48 条重塑与 `witness check` 跑绿（086，2026-12-27）；`witness check --archive` 48/48 归档校验（2026-12-28）；`witness check` 并入 F4 边界核验（F4 定义增列命令与判据，实测退出 0、0 error／0 warning，`results/2026-12-28-k3-f4-witness-gate.md`；F4 整体执行随 F 组）。
* **任务**：按实测补登 `baseline/sources.json`／`alt-sources.json` 的 `text_layer` 字段；`witness check` 并入 F4 边界核验。
* **验收**：登记与实测一致；`check repo`／F4 通过；`_sources/` 未入库、原件 mtime 未变。
* **回退**：删 `textfree/` 与 `witnesses/textlayer/`，撤 `witness` 四命令与契约，001 回落 rev 7；原件自始未改。

### L 组：内容形态适配（rev 9，D-19）

本组由用户 2026-12-23 指示设立：专门适配书中可能存在的表格、图像与其他媒体、数学公式、化学式、特殊字符及其他特别内容。细则正本为 `content-forms.md`；本组只建契约、工具、试金石并把规则落到 B／E／F 的既有任务，不另开批次。

#### 001-L1 内容形态契约、Schema、Rust 工具与 ≥4 页试金石（前置）

* **状态**：**重开（2026-12-30，D-24）**：契约、三份 Schema、`thorndike content check` 与合成夹具已就位（24 项单测）；D-20 的“八卷 6,271 页六类全 `not_applicable`”已由卷四 p.261 整页旋转排表证伪（`results/2026-12-30-d20-supersede-l1-reopen.md`）；卷四 p.261 表台账已建（`baseline/transcription/vol4/{pages,layout,content,characters}.jsonl`）；真实页试金石随 lane 首遇内容形态页补做。
* **rev 10 记（D-20，已撤销）**：D-20 关于“六类不存在故不执行真实试金石”的前提已被 D-24 推翻；合成夹具继续用于工具回归，不冒充真实页。
* **任务**：
  1. 写 `contracts/content-forms.md`：`content.jsonl`、`characters.jsonl`、`en/assets/<volume>/manifest.json` 的字段字典、枚举、`render_mode`、错误码、页锚例外与 `content check` 命令面；与 `content-forms.md` §1–§9 逐条对应。
  2. 写 JSON Schema 2020-12（`content.schema.json`、`characters.schema.json`、`assets-manifest.schema.json`），落 `contracts/` 或 `baseline/transcription/` 旁；Schema 与字段字典一致。
  3. 在 `thorndike-core/` 以 Rust 实现 `thorndike content check`（禁 `unsafe`、不新增 Python、不改 `sep-core/`）：校验 `layout.content_types`／`content_regions` 覆盖、`content.jsonl` 必填字段与 `render_mode`、表格行列／单元格与 Markdown 表守恒、`characters.jsonl` 码位合法且无 PUA／控制／代理／非字符、资产文件存在与哈希／裁切框、`en/` 禁止形态、页锚集合与 `page_break` 一致；只做机械校验，不承担辨字。
  4. 选 ≥4 个真实书页做试金石：① T1／T3 表格，② 图版／折页／地图，③ 公式或化学式，④ 符号密集页（行星符／炼金符／缩写符／RTL）；每页按 R-17 完成 ≥3 个独立 `ok` 轮次与结构分析；样本不全则扩样；经普查确认某类不存在者记 `not_applicable` 并附证据。
  5. 产出 `results/l1-trial/`：页图裁片索引、`content.jsonl`、`characters.jsonl`、`manifest.json`、`en/` 预览片段、`content check` 输出与两次运行字节一致的记录；不写 `en/`、`zh/`、`baseline/transcription/`。
* **验收**：契约与三份 Schema 齐备且字段一致；`content check` 单测、`cargo test --locked`、clippy、fmt、deny 通过；≥4 页试金石覆盖实际存在的类别，不存在类别有 `not_applicable` 证据；`content check` 0 error，预览 markdownlint 0 issue；表格单元格、图版哈希、符号码位三类守恒可复算；同一输入两次校验字节一致；未改 `sep-core/`、`en/`、`zh/`、`baseline/transcription/`。
* **证据**：`contracts/content-forms.md`、三份 Schema、`thorndike-core/src/content.rs`（名称以契约为准）、`results/l1-trial/`、`results/2026-12-24-l1-tooling.md`、`results/2026-12-24-l1-page-survey.md`、本日志 2026-12-23 条。
* **回退**：撤 `content` 子命令、契约、Schema 与 L1 证据目录；001 回落 rev 8；不触及既成台账。

#### 001-L2 随 B lane 的内容形态登记与转写

* **状态**：恢复执行（D-24，2026-12-30：D-20 撤销）；随 B1–B8／lane V1.1–V7，每卷 C 前完成。
* **任务**：按 `content-forms.md` §1–§7，在各卷逐页结构分析中登记 `content_types`／`content_regions`／`content_status`；生成逐副本与逐卷 `content.jsonl`／`characters.jsonl` 与图版裁切候选；表格记 `table_model`，图版记 `figure_model` 与候选资产，公式／化学式记 `printed_form` 与 `figure_positions`，符号逐码位登记；未编码、无法保真、权利未决者挂起并记原因；不写 `en/`、`zh/`。
* **验收**：该卷内容页覆盖率 100%；`other` 为 0 或经批准；表格、图版、公式、符号均有台账；未解释符号 0；`content check` 对本卷 0 error；与 `layout.jsonl`、`paragraphs.jsonl` 对账一致。
* **证据**：`_sources/ocr/<copy_id>/{content,characters}.jsonl`、`assets/`、`baseline/transcription/<vol>/{content,characters}.jsonl`、`results/l2-vol<N>.json`。

#### 001-L3 随 E 的内容形态装配与资产入库

* **状态**：恢复执行（D-24，2026-12-30：D-20 撤销）；随 E1–E9，E9 前完成。
* **任务**：按 `table_model` 装 Markdown 表；按 `figure_model` 裁图入 `en/assets/<volume>/` 并生成 `manifest.json`，`en/` 用 `../assets/<volume>/<file>` 链接与空 alt；公式／化学式按 `printed_form`，必要时用 `text` 围栏定宽块；同步 `baseline/transcription/<vol>/{layout,content,characters}.jsonl`；图版权利状态同步 `RIGHTS.md` 与 manifest；不写 `zh/`。
* **验收**：`en/` 表格单元格、图版 manifest、公式／符号呈现与台账守恒；markdownlint 0 error；`content check` 0 error；无 HTML／TeX／PUA／控制字符；页锚与台账守恒。
* **证据**：`en/` 文件、`en/assets/<volume>/`、`manifest.json`、`results/e*-content.txt`。

#### 001-L4 随 F 的内容形态门禁与独立复算

* **状态**：恢复执行（D-24，2026-12-30：D-20 撤销）；随 F1–F5，F5 前完成。
* **任务**：独立复算内容页覆盖率、表格单元格守恒、图版 manifest 哈希与裁切框、公式／化学式 `printed_form` 覆盖、`characters.jsonl` 未解释符号与未编码项、`en/` 禁止形态；核对 `other`、`withheld`、挂起项均有批准或记录；结果并入 `results/001-final-report.md`。
* **验收**：内容页覆盖率 100%；表格单元格守恒；资产哈希 0 差；未解释符号 0；`other`／未编码项为 0 或经批准；复算差异均有归因。
* **证据**：`results/l4-content-recount.json`、`results/001-final-report.md`、F 组命令输出。

## 4 交付顺序与批准点

1. **已完成（rev 2 本批）**：A1 rev 2 文档重写、A3 机检、A6 PDF 候选清单、G3 文字基准／规则同步、ADR-0130 落地；不改 `en/`、`zh/`、`baseline/transcription/` 已有台账、`copy-registry.json`。
2. **已获批准（2026-12-20，D-12），待执行**：A7 候选取用、下载／借阅与登记（按 `2026-12-18-pdf-candidates.md` 逐项）；优先初始初印高清卷 III／VII／VIII 与卷 I–II 初印优选本。
3. **B 组（进行中；后续批次已获批准（D-12），待执行）**：2026-12-18 起已开工，卷 VI 底本 `vol6_arlima` 扫描页 1–12 已完成（ok=5、blank=7；H2 台账入库 2026-12-22）；后续批次按 lane 推进（见 §1.4），**每卷须 K2 全绿方可开 lane；L1 契约／Schema／工具已就位，真实页试金石随 lane 首遇内容形态页补做，补做前内容形态页不得标 `ok`／不得入 E（ADR-0187）**；每卷转写完成即报页／段／内容形态覆盖；现行为 8＋50＝58 本口径。
4. **已获批准（D-12），待执行**：C 组（先 C0 工具链试金石，再 C1–C8 逐段比较）与 D 组（D1–D10 逐条裁定）按卷推进；`unresolved` 列表交用户逐条裁定。
5. **已获批准（D-12），待执行**：E 组（先 E0 既有试点归并，再 E1–E9 装配正本）与 G 组登记维护，F 组独立复算与收口；翻译阶段须另获批准才可启动。
6. **2026-12-20 rev 3 复核补遗**：仅修订四件套文本、补基准钉、新增 C0／E0 补遗任务并记录用户 D-12 全部批准（状态转“已批准（待执行）”，仍不执行任何任务）；详见 `results/2026-12-20-001-full-review.md` 与本日志 2026-12-20 条。
7. **2026-12-21 rev 5（D-14）**：每页结构分析（ALTO 4.4）＋每页 ≥3 轮独立直读＋自动加轮＋多语种／多文字标注＋TEI P5／ALTO 4.4／JSONL 标准存储；新增 **B0** 工具链前置任务并执行 ≥3 页试金石；R-16–R-19；节点数 52→53。
8. **2026-12-21 rev 6（D-15）**：按用户“把你的剩余的全部任务编入001任务书”指示新增 **H 组 H1–H6**（R4 卷 I p.1–11 溯源核订、R5 卷 VI 台账入库、R9 余项清点、全量门禁复验、文档收口、审计改动集终审提交）；本修订只编入任务与状态，不执行新任务；节点数 53→59（H1 执行中，其余待执行）。
9. **2026-12-22 rev 7（D-16／D-17／D-18）**：建立全局勘误表（I 组：I1 完成、I2 随 B／C／D 组）；俄语译本 `ru/` 对照转换与 1:1 段落清单（J 组：J1–J3 完成、J4 随翻译阶段）；修订 D-06 文字基准为 D-16 默认正确文本原则；卷 IV 底本收口 8＋50＝58；H2 完成；节点数 59→65；随后 H1（2026-12-23）与 H3（2026-12-23）完成，已完成 17（原 8＋C0＋B0＋H1＋H2＋H3＋I1＋J1–J3）。
10. **2026-12-23 rev 8（ADR-0147～0150）**：八路并行执行覆盖层 `V1`–`V8` 与写域矩阵；errata 按卷分片与号段；D 组 AI 终裁（一读／二读／第三读）；新增 K 组 K1–K3（PDF 文本层剥离与见证本）；节点 65→68、已完成 20；卷 IV 改按印页当量；本修订只改文本与结构，不执行新任务。
11. **2026-12-23 rev 9（D-19）**：新增 R-20–R-26 与 §1.1（细则全文 `content-forms.md` §1–§9），专门适配表格、图像与其他媒体、数学公式、化学式、特殊字符及其他特别内容；新增 L 组 L1–L4（L1 为 lane 前置，L2 随 B、L3 随 E、L4 随 F）；节点 68→72、已完成 20；本修订只改规则与任务，不执行新任务，不改 `en/`、`zh/`、`rules/`、`baseline/transcription/`。
12. **2026-12-24 rev 10（D-20）**：L1 收口——八卷 6,271 页三路普查未发现六类内容形态，逐卷记 `not_applicable`；L1 门解除，K2 门独立；L2–L4 无对象保留；节点 72、已完成 21；不执行新任务。
13. **2026-12-26 rev 11（D-22）**：页边短文字身份纠正为“页边段落小标题（side-head）”，`layout.jsonl` 字段 `margin_notes`→`margin_headings`，`en/` 保持段首加粗 run-in；不执行新任务（记录见 `spec.md` 与 `execution-log.md` 2026-12-26 条）。
14. **2026-12-30 rev 12（D-24）**：撤销 D-20，L1 重开、L2–L4 恢复随 B／E／F；卷四 p.261 实证整页 90° 旋转排表；V1.2 批 A 作废重做（21 份 R-17 全字段）；节点 72、已完成 20。
15. **2026-12-31 rev 13（D-06 同步）**：补登 D-21／D-23；ADR-0159 取代 OCR 成对条款注落到承办、R-17 与 §189 条；L1 重开与 L2–L4 恢复状态；卷四 p.261 表台账落地 `baseline/transcription/vol4/`；`check transcription` 增预转写卷告警 `W_TR_LEDGER_PRE_EN`。
16. **2027-01-02 rev 15（D-25／ADR-0187～0189）**：按用户“批准所有建议”统一放行门口径（R-26、§4 第 3 条与 B 组依赖行改为“K2 全绿放行 lane＋L1 契约／Schema／工具前置已就位＋真实页试金石随 lane 首遇内容形态页补做、未补做前内容形态页不得标 `ok`／不得入 E”）；V1.2 批 A `scan 60–66` 七页按 R-17 裁定批准归一后工作底本（ADR-0188）；新增 `thorndike rounds markdown` 导出（ADR-0189）；T-4 隔离脚本维持保留期不豁免；节点 72、已完成 23 不变。

## 5 版本与复核补遗记录

| 版本 | 日期 | 说明 |
| ---- | ---- | ---- |
| rev 1 | 2026-12-16 | 立项、Lean 证明与四件套 |
| rev 2 | 2026-12-18 | 文字基准统一初版初印、逐段比较、TEI P5＋JSONL、标准矩阵、页锚、A6／A7 |
| rev 2 同步 | 2026-12-19 | 规则三次再基线引用同步（不执行） |
| rev 3 | 2026-12-20 | 全量复核补遗修订（不执行）：宪法 v1.1.1／ADR-0134–0136 同步；R-01–R-14→R-01–R-15；新增 C0、E0；补脚注键、台账口径与边界；更新交付顺序与基准钉；用户 D-12 全部批准（状态转“已批准（待执行）”） |
| rev 4 | 2026-12-21 | 底本升级：1219 批次筛查后卷 I/II/III/V/VII/VIII 换为初版初印高清扫描，原 6 底本降为对校，新增 11 对校本；经 ADR-0139／0140 复核，有效扫描本 8＋49＝57（D-13；中间口径 60 仅见历史记录） |
| rev 5 | 2026-12-21 | 落实 D-14（并同步 D-13 的 57 本口径）：每页结构分析＋ALTO 4.4（R-16）；每页 ≥3 轮独立直读与自动加轮（R-17）；多语种／多文字标注（R-18）；TEI P5／ALTO 4.4／JSONL 标准存储与比较（R-19）；新增 B0 工具链前置与 ≥3 页试金石；节点 53 |
| rev 6 | 2026-12-21 | 落实 D-15：按用户指示将安全审计与质量整改剩余任务编入 H 组（H1–H6），不执行新任务；同步 ADR-0141／0142、`sep-core` 例外口径与节点口径 53→59；H1 记执行中，其余待执行；证据见 `execution-log.md` 2026-12-21 条与 `results/`（H 组待生成） |
| rev 7 | 2026-12-22 | 落实 D-16／D-17／D-18：新增 I 组（全局勘误表 I1/I2）与 J 组（俄语译本对照 J1–J4）；修订 R-07／R-08 为 D-16 默认正确文本原则；卷 IV 收口 8＋50＝58；H2 完成；节点 59→65（已完成 15）；证据 `results/2026-12-22-errata-i1.md`、`results/2026-12-22-ru-fb2-conversion.md`、`results/2026-12-21-vol6-ledger-migration.md`、`execution-log.md` 2026-12-22 条 |
| rev 8 | 2026-12-23 | 落实八路并行与文本层见证：平衡八路 lane 执行覆盖层与写域（ADR-0147）；errata 按卷分片与号段（ADR-0148）；D 组 AI 终裁（ADR-0149）；新增 K 组 K1–K3（ADR-0150）；节点 65→68（已完成 20）；卷 IV 改印页当量；证据 `results/2026-12-23-001-parallel-lane-proposal.md`、`results/2026-12-23-001-k-group-textlayer-witness-proposal.md`、`execution-log.md` 2026-12-23 条 |
| rev 9 | 2026-12-23 | 落实 D-19：新增 R-20–R-26 与 §1.1，细则全文 `content-forms.md` §1–§9（表格 Markdown 保真、图版只裁原图、公式／化学式按印本、特殊字符码位、其他特别内容分类）；新增 L 组 L1–L4（L1 契约／Schema／工具／≥4 页试金石为 lane 前置）；节点 68→72、已完成 20；证据 `content-forms.md`、`spec.md` §2.3 第 8–14 条、`execution-log.md` 2026-12-23 条 |
| rev 10 | 2026-12-24 | 落实 D-20：L1 收口（契约／Schema／工具／夹具＋八卷 6,271 页普查，六类 `not_applicable`）；L1 门解除、K2 门独立；L2–L4 无对象保留；节点 72、已完成 21；证据 `results/2026-12-24-l1-content-census.md`、`results/2026-12-24-l1-not-applicable.json` |
| rev 11 | 2026-12-26 | 落实 D-22：页边短文字不是注释，改称“页边段落小标题（side-head）”；`layout.jsonl` 字段 `margin_notes`→`margin_headings`，`en/` 保持段首加粗 run-in；不执行新任务；证据 `results/2026-12-26-margin-headings-reclassification.md` |
| rev 12 | 2026-12-30 | 撤销 D-20（D-24），L1 重开、L2–L4 恢复随 B／E／F；V1.2 批 A 作废重做；节点 72、已完成 20；证据：`results/2026-12-30-d20-supersede-l1-reopen.md`、`results/2026-12-30-v12-batch-a-void-and-redo.md` |
| rev 13 | 2026-12-31 | D-06 文档同步：补登 D-21／D-23；ADR-0159 取代 OCR 成对条款注落三处；L1／L2–L4 状态修正；卷四 p.261 表台账落地；证据：`baseline/transcription/vol4/`、`results/2026-12-30-d20-supersede-l1-reopen.md` |
| rev 14 | 2026-12-31 | 子代理去上限化与授权口径同步（ADR-0176）：实例数／并发数／波次数不设上限；`lane-phase.json` 并行期状态源；`batch-log.jsonl` 单一机器事实源（`batch-log.md` 生成）；旧成对条款改指 ADR-0159／ADR-0176；不改任务节点；证据：`lane-phase.json`、`rules/adr/0176-子代理授权总则与去上限化.md`、`results/2026-12-31-subagent-policy-adr-0176.md` |
| rev 15 | 2027-01-02 | 落实 D-25（用户“批准所有建议”）：按 ADR-0187 统一放行门口径——R-26、§4 第 3 条与 B 组依赖行改为“K2 全绿放行 lane；L1 契约／Schema／工具前置已就位；真实页试金石随 lane 首遇内容形态页补做，未补做前内容形态页 `content_status` 不得标 `ok`、不得入 E”；同批记 ADR-0188（V1.2 七页裁定批准）、ADR-0189（`rounds markdown`）；节点 72、已完成 23 不变；证据：rules/adr/0187-L1内容形态门随lane首遇补做与R-26放行门口径统一.md、results/2027-01-01-backfill-and-hyphen-closure.md、execution-log.md 2027-01-02 条 |
