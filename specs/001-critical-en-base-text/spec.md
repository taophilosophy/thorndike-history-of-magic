# 001 — 多版本直读转写、逐段校勘与 `en/` 学术底本建立

* 编号：`specs/001-critical-en-base-text`；立项日期：2026-12-16；**rev 2 重写：2026-12-18**；2026-12-19 文本同步（ADR-0131／0132）；**rev 3 全量复核补遗修订：2026-12-20（不执行任务）**；**rev 4 底本升级：2026-12-21（D-13）**；**rev 5 多轮独立直读与多语种结构存储修订：2026-12-21（D-14／ADR-0143）**；**rev 6 审计整改剩余任务编入：2026-12-21（D-15；新增 H 组 H1–H6，不执行新任务）**；**rev 7 全局勘误表、默认正确文本原则与俄语译本对照：2026-12-22（D-16／D-17／D-18；新增 I、J 组；D-06 文字基准部分由 D-16 修订）**；**rev 8 八路并行与文本层见证：2026-12-23（ADR-0147～0150；平衡八路 lane；新增 K 组 K1–K3；节点 65→68；卷 IV 改印页当量）**；**rev 9 内容形态适配：2026-12-23（D-19；新增 L 组 L1–L4、R-20–R-26 与 §2.3 第 8–14 条；节点 68→72；不执行任务）**；**rev 10 L1 收口：2026-12-24（D-20；八卷普查未发现六类内容形态，逐卷记 `not_applicable`；节点 72、已完成 21；不执行新任务）**；**rev 11 页边段落小标题重分类与字段迁移：2026-12-26（D-22；页边短文字不是注释；`layout.jsonl` `margin_notes`→`margin_headings`，`en/` 保持段首加粗 run-in；不执行新任务）**；**rev 14 子代理去上限化与授权口径同步：2026-12-31（ADR-0176；R1–R14；不改任务节点）**；**2027-01-01 执行补遗（不改 rev 号与任务定义）**：J1–J3 按 ADR-0170 复绿回填完成、已完成 20→23；L1 维持 D-24 重开、L2–L4 随 B／E／F 待执行（清理 D-20 残留表述）；V1.2 断词 40 对旧未决销案；**rev 15 放行门口径统一与 D-25 裁定落实：2027-01-02（ADR-0187～0189；R-26 改为 K2 单门放行＋L1 真实页试金石随 lane 首遇补做；V1.2 批 A 七页按 R-17 裁定批准；新增 `rounds markdown` 导出；不改任务节点）**
* **状态**：**rev 15（2027-01-02）**：落实 D-25（用户“批准所有建议”）——放行门口径统一为“K2 全绿放行 lane；L1 契约／Schema／工具前置已就位；真实页试金石随 lane 首遇内容形态页补做，补做前内容形态页 `content_status` 不得标 `ok`、不得入 E”（ADR-0187／rev 15）；V1.2 批 A `scan 60–66` 七页按 R-17 裁定批准归一后工作底本（ADR-0188）；新增 `thorndike rounds markdown` 逐轮 Markdown 导出（ADR-0189）；T-4 隔离脚本 30 天保留期不豁免；节点 72、已完成 **23** 不变。**rev 14（2026-12-31）**：子代理实例数／并发数／波次数去上限化、并行期状态源 `lane-phase.json`、`batch-log.jsonl` 单一机器事实源（`batch-log.md` 由 `thorndike lane log render` 生成）、`check subagent-policy` 门禁（ADR-0176）；rev 14 时点节点 72、已完成 20；2027-01-01 执行补遗回填 J1–J3 后已完成 **23**。**rev 12（2026-12-30）**：D-20 撤销（D-24）致 L1 重开、L2–L4 恢复；V1.2 批 A 按 §7-4 作废重做并达 7/7 共识；ADR-0149 三字段落地；节点 72、已完成 **20**。rev 8（2026-12-23：落实八路并行执行覆盖层、新增 K 组 K1–K3（PDF 文本层剥离与见证本）、统一节点计数口径、卷 IV 改按印页当量计价）；**rev 9（2026-12-23：内容形态适配——表格、图像与其他媒体、数学公式与化学式、特殊字符及其他特别内容；新增 L 组 L1–L4；本修订只改规则与任务，不执行）**；执行进度：已完成 A1–A6、C0、B0、H1–H6、I1、G1、G3、K1、K2、K3，及 J1–J3（2027-01-01 按 ADR-0170 复绿回填完成）；节点 **72**、已完成 **23**（历史 15／17／18／19／20／24 为中间口径，以本条为准；A5 三页试金石计入 A5，B6 首批 12 页为旧单轮流程、不合 rev 5，不计节点完成，待重做）；B1–B8 为平衡八路 lane 主战场，rev 5 合规进度为零；A7 不挡卷 III／VII／VIII；C1–C8、D1–D10、E0／E1–E9、F1–F5 已批准待执行；I2、J4 待执行；L1 由 D-24 **重开**（D-20 撤销）；L2–L4 恢复随 B／E／F 执行；G2 部分完成
* 承办：主会话（`rules/06-governance.md` ADR-0034 主代理单干；子代理期间性授权见 ADR-0176 与 `specs/001-critical-en-base-text/results/lane-phase.json`，子代理只做单轮独立直读、不裁定、不写库；旧“成对调用 OCR1／OCR2（至多 10 对）”条款已由 ADR-0159 取代（2026-12-29），其数字上限与类型限定由 ADR-0176 取代（2026-12-31））
* 上位：`.specify/memory/constitution.md`（v1.3.0）、`rules/00-book-project.md`（本书覆盖层）、`rules/01`、`04`、`05/rust-engineering.md`、`06`、`07`、`08`、`09`、`10`、`11`、`baseline/sources.json`、`baseline/alt-sources.json`、ADR-0130、ADR-0131、ADR-0132、ADR-0134、ADR-0135、ADR-0136、ADR-0137、ADR-0138、ADR-0139、ADR-0140、ADR-0141、ADR-0142、ADR-0143、ADR-0144、ADR-0145、ADR-0146、ADR-0159、ADR-0160、ADR-0161、ADR-0162、ADR-0163、ADR-0164、ADR-0165、ADR-0166、ADR-0167、ADR-0168；`baseline/errata/errata.jsonl`、`baseline/ru-sources.json`；关联 `specs/081-sep-cn-full-reuse-and-flow-rehearsal/`、`specs/082-quality-debt-remediation/`
* 文件关系：`ren-wu-shu-001.md` 为任务正文与操作规则；本文件管方向、需求、标准基线与验收定义；`plan.md` 管阶段顺序与回退；`tasks.md` 为任务勾选摘要；`execution-log.md` 为只追加执行记录。冲突时以本文件任务定义与 `rules/00-book-project.md` 为准；规则冲突时以覆盖层与 ADR 为准
* 用语（GB/T 1.1-2020）：**应**＝要求，**宜**＝推荐，**可**＝允许

## 0 方向声明（`rules/08-intent-first.md` §1）

### 0.1 用户指令（原文要点）

2026-12-16：

> “我的要求是 OCR 所有版本，进行原文比较，先建立纯洁干净，符合学术要求的 en 底本 markdown（必须 markdownlint 通过，严格的逐条判断适配），中文翻译工作除非批准，一律禁止。不计成本代价。以上建立任务书 001 及其 specs 四件套，进行 lean 证明，但是不执行完全版本的具体任务。禁止任何本地大模型行为作为铁律，禁止使用本机资源进行 OCR，一律使用会话模型直通，禁止下载离线模型。适配 sep cn 项目既有所有有关任务书规则等等。”

2026-12-18：

> “更新，重写任务书001及其四件套，适配存储库规则变化。我的要求是OCR 所有版本逐段比较差异校对，不计成本，比具体比较格式采用国标和国际标准规范。最后 en markdown 要带页数注释（所有版本页数一样？学术上是初版初印？）联网查询更多pdf。有问题必须问我。”

2026-12-20：

> “全量复核补遗修订001任务书，但不执行”

2026-12-21：

> “修订任务书001，每页必须先分析结构，语言不止是英语，为了保证准确性，每页必须重复ocr3次，必要时随时可再加轮次。每轮结果按标准规范比较存储。或者提出你的建议，不计成本代价，力求最佳，有问题联网查询，有需要决策的问我”

**意图复述**：以会话模型直读全部已登记扫描本（现为 58 本，经批准可扩充），逐页转写并逐段比较所有版本的差异，逐条裁定后装配纯洁、学术可引、带印刷页锚注释的 `en/` Markdown 底本；全程零信任、全量、可复核，中文翻译继续冻结。rev 3（2026-12-20）为全量复核补遗；rev 5（2026-12-21，D-14）要求每页先完成结构分析（ALTO 4.4），每页至少 3 轮独立会话直读（可自动加轮），按 BCP 47／ISO 15924 标注多语种／多文字，并以 TEI P5＋ALTO 4.4＋JSONL 标准比较存储。

### 0.2 裁定登记

| 编号 | 日期 | 问题 | 用户裁定 | 状态 |
| ---- | ---- | ---- | -------- | ---- |
| D-01 | 2026-12-16 | “lean 证明”所指 | Lean 4 形式化证明（流程不变量与裁定规则，不证明原书内容） | 有效 |
| D-02 | 2026-12-16 | “OCR 所有版本”范围 | 全部有效扫描本（8 底本＋35 对校本＝43 本；2026-12-21 经 D-13 扩至 8＋49＝57 本，2026-12-22 经 D-18／ADR-0144 收口为 8＋50＝58 本）；ABBYY 5 个与 calibre 电子书不纳入 | 有效；经 A7 批准可扩充 |
| D-03 | 2026-12-16 | 异文裁定准则 | 卷 I–II 以 1929 订正二印、卷 III–VIII 以初版初印为文字基准 | **已被 D-06／ADR-0130 取代** |
| D-04 | 2026-12-16 | 本轮交付边界 | 只交立项包＋Lean 证明，不做页面转写，不改既有文件 | 历史有效；rev 2 重写按用户 2026-12-18 授权 |
| D-05 | 2026-12-18 | “OCR”手段 | 维持会话模型直读铁律；禁止本机 OCR、PDF 文本层、本地模型 | 有效 |
| D-06 | 2026-12-18 | 文字基准 | 八卷一律初版初印（I–II 1923、III–IV 1934、V–VI 1941、VII–VIII 1958）；1929 订正二印降为对校本（ADR-0130） | **文字基准部分被 D-16／ADR-0145 修订**：以重印／再版为默认正确文本，初印保留底本页锚与异文证据；其余留史 |
| D-07 | 2026-12-18 | 比较单元 | 逐段比较差异校对；保留页级对齐与页锚 | 有效 |
| D-08 | 2026-12-18 | 比较格式 | TEI P5 第 13 章校勘正本＋JSONL 投影；按国标／国际标准矩阵执行 | 有效 |
| D-09 | 2026-12-18 | `en/` 页数注释 | 保留 `<!-- p.N -->`／`<!-- p.xii -->`／`<!-- scan.N -->` 页锚；以文字基准本印刷页为准 | 有效 |
| D-10 | 2026-12-18 | 更多 PDF | 先出候选清单；下载、借阅、登记须逐项批准 | 有效；A6 已完成，A7 待批准 |
| D-11 | 2026-12-20 | 001 任务书复核 | 全量复核、补遗并修订 001 任务书四件套（rev 3），不执行任何 001 任务；补遗任务 C0、E0；同步宪法 v1.1.1、四次再基线与 ADR-0134–0136 | 有效 |
| D-12 | 2026-12-20 | 待批事项与标准补登 | 用户“全部批准继续”：批准 A7 候选取用、B 组其余批次、C0、C1–C8、D1–D10、E0、E1–E9、F1–F5 推进（状态转“已批准（待执行）”），并批准将 001 参照标准补入 `rules/standards.json`（ADR-0137）；批准不等于完成，仍按任务书逐项执行与验收 | 有效 |
| D-13 | 2026-12-21 | 1219 批次筛查与底本替换 | 用户复核后批准全部建议：删除 59 个重复／后印／截断／误命名文件；卷 I/II/III/V/VII/VIII 底本换为初版初印高清扫描；原 6 个底本移入 `alt/`；保留 11 个新对校本；有效扫描本扩为 8＋49＝57（ADR-0138／0140；历史对校本仅删缺陷本 `vol1_1923_duxiu.pdf`，卷 I/II 底本经完整性复核更正） | 有效 |
| D-14 | 2026-12-21 | 001 转写方法修订（结构先行、≥3 轮独立直读、多语种、标准存储） | 用户提出“每页必须先分析结构，语言不止是英语，每页必须重复ocr3次，必要时随时可再加轮次，每轮结果按标准规范比较存储”；经四项决策确认：① 会话模型直读 3 轮（维持 R-01–R-04，不用本地 OCR 引擎）；② 每轮独立会话／上下文、互不可见；③ TEI P5＋ALTO 4.4＋JSONL 存储；④ 原文文字为主、转写为辅，逐 span 标 BCP 47／ISO 15924，新增 B0 工具链前置＋≥3 页试金石（ADR-0143）。另：2026-12-31 前 OCR／图片识别子代理成对调用 OCR1／OCR2（至多 10 对，每对各不同任务，不成对余量给 OCR1），主代理通常不 OCR | 有效；OCR 子代理成对条款已被 ADR-0159 取代（2026-12-29） |
| D-15 | 2026-12-21 | 审计整改剩余任务编入 001 任务书 | 用户指示“把你的剩余的全部任务编入001任务书”；按 ADR-0141／0142 的审计范围，将剩余收尾任务编为 H 组 H1–H6：R4 卷 I p.1–11 1923 底本溯源核订、R5 卷 VI 首批 12 页台账入库与机检、R9 余项清点、全量门禁复验、文档与治理收口、审计改动集终审与提交；不改变既有 A–G 任务定义、文字基准与执行状态，不执行新任务 | 有效 |
| D-16 | 2026-12-22 | 全局勘误表与默认正确文本原则 | 用户指示建立全局勘误表两份（1 份结构化机读、1 份人读），所有差异均登记，格式符合标准规范；确立内部原则“以重印或再版的为默认正确文本，通常不必专门加注；明显的语法疏忽、重复、漏字等‘手滑’性质的错误在译文中直接改正，通常不必专门加注；仅对影响学术理解的实质性差异或残留错误出注”，并表现在表中。经确认：在修订 D-06／ADR-0130 文字基准为“重印／再版优先”的基础上，所有差异均进入勘误表，但仅实质性差异或残留错误出注；机读为 JSONL＋JSON Schema，人读由 Rust 工具生成；新增 001 I 组并立即实施 I1（ADR-0145） | 有效 |
| D-17 | 2026-12-22 | 俄语出版译本对照转换 | 用户在 `_sources/` 放置俄语出版译本 `1.fb2`（Книга I，第 1–12 章）、`2.fb2`（Книга II，第 13–23 章；Елена Ламанова 译，Клуб Касталия，2018）作翻译阶段交叉比较；裁定 `ru/` 入库公开、镜像 en/zh 卷结构并独立 `ru/SUMMARY.md`、转换保真 1:1＋可扩展对齐账、新增 001 J 组与 Rust `thorndike fb2` 工具（ADR-0146）；俄译本仅覆盖原书卷 I 第 1–23 章，第 24–34 章与本项目卷 II–VIII 无俄译 | 有效 |
| D-18 | 2026-12-22 | 卷 IV 收口、证据补齐与提交授权 | 用户批准：接手卷 IV 底本升级收口为 8＋50＝58（ADR-0144）；补齐 ADR-0143 与 B0 试金石证据；采用“先派 OCR1／OCR2 成对做 H1、同时做 H2／H3”的并行顺序；收口后按主题小步中文提交并推送、核对 `origin/main`（H6） | 有效 |
| D-19 | 2026-12-23 | 书中可能内容形态的专门适配 | 用户指示“修订001任务书，专门适配书中可能存在的 1、表格，图片或其他媒体内容。2、数学公式，化学式。3、特殊字符。4、其他需要特别注意的内容”；本修订据此新增内容形态分类、台账、呈现与门禁（R-20–R-26、§2.3 第 8–14 条、任务书 §1.1 与 `content-forms.md` §1–9、L 组 L1–L4），口径为印本保真、只裁原图、不重绘、不现代化、不近形替换、不以“排不出来”删改；本修订不执行任务 | 有效 |
| D-20 | 2026-12-24 | L1 内容形态普查与收口 | 用户 2026-12-24 “继续”（承接上一轮“拟记 `not_applicable` 待确认”的建议）：批准八卷六类内容形态记 `not_applicable`；L1 以“契约＋Schema＋工具＋合成夹具＋八卷 6,271 页普查”收口；L1 lane 前置门解除，K2 门独立生效；L2–L4 无对象，保留为保险；不写 `en/`、`zh/`、`baseline/transcription/` | **已撤销（D-24）** |
| D-21 | 2026-12-25 | OCR 产物即 Markdown 与分语言 markdownlint 剖面 | 用户采纳 ADR-0153：OCR 产物直接落 Markdown；根 `.markdownlint-cli2.jsonc` 为唯一配置（ADR-0121 演进）；分语言剖面 `.markdownlint/{base,en,ru,zh}.markdownlint.jsonc` 与 `.github/workflows/format.yml` 只读分语言作业；001 四件套增 Markdown 必产步骤与门禁（承 ADR-0153；本行为 D-06 同步补登） | 有效 |
| D-23 | 2026-12-29 | 目录排印错误登记与未列索引后印索引 | 用户 2026-12-29 裁定（ADR-0162）：原书目录（CONTENTS）自身排印错误为 `catalog_error`（各印同误，不属异文，`disposition=record_only`）；卷末未列索引与后印索引按实测收口（ADR-0164／0165）；卷四 `ERRATA AND ADDENDA` 附页并入目录（ADR-0166；本行为 D-06 同步补登） | 有效 |

| D-22 | 2026-12-26 | 页边短文字身份重判为页边段落小标题 | 用户 2026-12-26 批准：本书注释全部在页底（通常双栏、可跨栏续排）；页边与段首齐平的短文字不是边注／注释，而是**页边段落小标题（side-head）**。`layout.jsonl` 字段 `margin_notes`→`margin_headings`；`spec.md` 的段落 kind 增 `side_head`，真页边注用 `margin_note`；`en/` 继续以段首加粗 run-in 短句呈现；未来 `zh/` 按段落小标题呈现，不转脚注 | 有效 |
| D-24 | 2026-12-30 | 撤销 D-20，L1 重开 | 用户 2026-12-30 裁定（Q1 选项 A，“全部批准，今天全修”）：D-20 的 `not_applicable` 事实前提被证伪——卷四 1934 初印对开扫描页 139 右半（印刷 p.261）为整页 90° 旋转排表 `TABULA DE PROPORTIONE ORDINIS UNIVERSORUM`（四列 ESSE 轴×三行 ORDO 层级矩阵，上下轴标各四、左右行标各三），同页脚注 32 印 `For the chart see opposite page`。撤销全卷 `not_applicable`；L1 重开，L2–L4 恢复随 B／E／F 执行；卷四 p.261 立即建表台账（`baseline/transcription/vol4/`）；其余卷改以图形侧普查补检 | 有效 |
| D-25 | 2027-01-02 | 放行门口径统一、V1.2 七页裁定批准与 Rust Markdown 导出（“批准所有建议”） | 用户 2027-01-02“批准所有建议”：① 采纳 `2027-01-01-backfill-and-hyphen-closure.md` §3 建议 A——卷级 lane 放行唯以 K2 全绿为门，L1 契约／Schema／工具为 lane 前置（已就位），真实页试金石随 lane 首遇内容形态页补做，补做前内容形态页 `content_status` 不得标 `ok`、不得入 E（ADR-0187，rev 15）；② 采纳 ADR-0186 待裁定 1 选项 A——V1.2 批 A `vol1_1929_dli` scan 60–66 七页归一后工作读数经用户按 R-17 裁定批准为工作底本，保留 `raw/` 盲读原件为见证、另建独立裁定清单，不改 21 份现行轮次（ADR-0188）；③ T-4 隔离脚本 30 天保留期不豁免（维持隔离至条件满足）；④ 立项并以 Rust 实现 `thorndike rounds markdown`（替代隔离件 `md_rounds.py`，ADR-0189）；节点 72／已完成 23 不变 | 有效 |

### 0.3 目标

| 编号 | 目标 |
| ---- | ---- |
| G-01 | 对全部已登记有效扫描本，由**会话模型直接读取扫描页图**逐页转写；每页先完成版式结构分析并写入 `layout.jsonl` 与 ALTO 4.4 `alto/<scan_page>.xml`；每页至少 3 轮独立会话直读（差异或不确定时自动加轮）；按 BCP 47／ISO 15924 标注多语种与多文字；附页级台账与段落切分记录，覆盖 100% |
| G-02 | 以**段落**为比较单元、以印刷页为定位锚，建立跨版本逐段对齐与全量异文台账（TEI P5 正本＋JSONL 投影） |
| G-03 | 依 D-16／ADR-0145：以重印／再版读法为默认正确文本（代表最新订正重印；重印互异时逐条裁定），初版初印读法作为证据登记；手滑类直接改正不出注，仅实质性差异或残留错误出注；全部差异入 `baseline/errata/errata.jsonl`，不得多数票、抽样、批量套改 |
| G-04 | 装配纯洁、干净、学术可引的 `en/` Markdown 底本；每个印刷页界带规定页锚注释；通过 markdownlint 只读规则面与 `thorndike check repo` |
| G-05 | 维持 Lean 4 形式化证明（A2），机器验证流程不变量；证明边界如实声明 |
| G-06 | 全链可追溯：副本哈希、扫描页、印刷页、段落 id、TEI/JSONL 记录、会话批次、时间与证据路径 |
| G-07 | 建立并落实标准基线矩阵：TEI P5、ALTO 4.4、JSON（ISO/IEC 21778）、BCP 47、Unicode UAX #15／#9／#29／UTS #10、ISO/IEC 10646、ISO 639／15924、ISO 8601、ISO 690／GB/T 7714、GB/T 15834／15835、CY/T 266／158／124（参照）；如实区分适用、参照与不适用 |
| G-08 | 持续联网检索新增 PDF 候选；候选清单留档；经批准后扩充版本集合并纳入全量流程 |
| G-09 | 建立并维护全局勘误表（机器 `baseline/errata/errata.jsonl`＋JSON Schema；人读 `baseline/errata/errata.md` 由 `thorndike errata render` 生成，禁手改）；所有差异均登记，判定原则机检可判；随 B／C／D 组逐段比较持续补全 |
| G-10 | 俄语出版译本 `1.fb2`／`2.fb2` 转换为 `ru/` GitBook 结构（镜像卷结构、独立 `ru/SUMMARY.md`），转换保真 1:1（`baseline/ru-paragraphs.jsonl`）并提供英俄对齐账 Schema 与骨架，供翻译阶段交叉对照；俄译本不作为文字基准 |
| G-11 | 对书中可能出现的表格、图像与其他媒体、数学公式、化学式与炼金符号、特殊字符及其他特别内容（折页表／图、占星盘、幻方、符印、地图、谱系表、平行栏、行间注、乐谱、书影、索引、勘误插页等）建立分类、台账、呈现与门禁：每页先登记 `content_types`／`content_regions`，`content.jsonl`、`characters.jsonl`、`en/assets/<volume>/manifest.json` 可机检；`en/` 只按 §2.3 第 8–14 条、任务书 §1.1 与 `content-forms.md` §1–9 的表格／定宽块／图像链接呈现；不重绘、不增强、不现代化、不近形替换；未分类、未编码与不可保真项挂起请示 |

### 0.4 非目标

* 不做中文翻译、不写 `zh/`（除用户另行明确批准）；`zh/` 保持冻结。
* 不部署、不调用、不下载任何本地大模型、离线模型或模型权重；不运行 Tesseract、PaddleOCR、ABBYY、EasyOCR、Kraken 等 OCR 引擎；不读取 PDF 文本层、IA `_djvu.txt`、Project Gutenberg 等既有 OCR/转录文本作底稿、候选或裁定依据。
* 不纳 `_sources/reference/abbyy/` 5 个 ABBYY PDF 与 calibre 电子书；`_sources/witnesses/` 文本仅作事后第二见证，不进转写管线。
* 不对图像作重绘、生成式补绘、去网、上采样、调色（必要色彩管理须留痕）；不以现代公式重排历史公式，不作化学配平、分子量计算或 IUPAC 规范化；不以近形字符替换原字形，不以 PUA／控制字符／U+FFFD 充数，不以 NFKC／casefold 折叠合字与变音符。
* 不把表格、图版、公式、化学式或符号串当普通正文静默带过；不以“排不出来”为由删改、缩略或以现代等价物替代；不把花饰、藏书票、馆藏章、条码、水印、铅笔批注写入正文。
* 不把 `en/assets/` 当扫描件仓库：资产只收裁切图与 manifest，不收整页 PDF；`_sources/` 仍不入 Git。
* 除 2026-12-21 经 D-13／ADR-0138 批准的 6 卷底本替换外，不改 `baseline/sources.json` 的 PDF 哈希与扫描页图；不覆盖 `results/copy-registry.json`（A4 既成证据）；不改 `baseline/transcription/` 已有台账（后续新增另记）；本轮不向 `en/` 写入未裁定内容。
* 不改 `sep-core/`（SEP-CN 上游独立副本，ADR-0134；2026-12-21 安全审计经用户批准 R6–R9／ADR-0141 的本地安全补丁及 H3 余项除外）、`baseline/termbase/`（SEP-CN 快照，ADR-0135）与 `tools/data/`；不以 `sep`／`thorndike` 机检全绿代替会话直读与独立复算；如拟复用 `sep-core` 检查器须另立任务并遵守 `rules/08-intent-first.md` §10 试金石。
* Lean 证明不涉及原书内容正确性、OCR 准确率或历史学命题。
* 不宣称 TEI P5 或参照性 CY/T 标准为 ISO/GB 强制合规；不把 ISO/IEC 14651（字符串排序）冒充校勘标准；不伪造标准条款号。
* 不擅自下载或借阅候选 PDF；不修改 `C:\Users\ykla\Documents\SEP-CN` 任何文件。

### 0.5 整体验收判据（任务书全量执行完成时）

| 判据 | 二值条件 |
| ---- | -------- |
| 版本覆盖 | 全部已登记有效扫描本逐页转写；每本每页有 `ok`／`unclear`／`missing`／`blank` 状态，且每页有 `layout.jsonl` 结构分析记录与 ALTO 4.4 `alto/<scan_page>.xml`（结构分析未完成者不得开始正文转写、不得标 `ok`）；覆盖率 100%；无跳页；新增批准副本同步纳入 |
| 多轮与多语种 | 每页至少 3 个独立上下文 `ok` 轮次（`rounds/rNN/` 分存，元数据齐全）；轮次共识经 `thorndike rounds compare` 判定（差异、`[unclear]`／`[?]`、结构不一致、语言／文字歧义自动加轮，直至一致或用户裁定）；每页／block／行有 BCP 47 语言标签与 ISO 15924 文字标签；原文文字为主、转写为辅；RTL 按 UAX #9 标注 |
| 段落与比较 | 每卷每段均有跨副本读数矩阵（缺页有状态说明）；页级对齐与段落切分可复算；原始差异数＝已分类数（未分类 0）；逐段比较覆盖 100% |
| 裁定完备 | 所有文字差异有 TEI P5／JSONL 裁定记录与证据；默认正确文本按 D-16 为重印／再版读法（初印读法留证）；手滑类不出注、实质性差异或残留错误出注；`unresolved` 为 0 或全部经用户逐条批准留档 |
| 全局勘误表 | `baseline/errata/errata.jsonl` 通过 `thorndike errata check`；`baseline/errata/errata.md` 与渲染结果一致（`render --check`）；所有差异（含手滑、实质性、残留错误、纯排版）已登记、分类与判定一致，未分类 0 |
| 俄语对照 | `ru/` 与 `thorndike fb2 render --check` 一致；`baseline/ru-paragraphs.jsonl` 满足源 `<p>` 与渲染段 1:1 守恒；文件覆盖与缺口（第 24–34 章与卷 II–VIII 无俄译）如实登记；英俄对齐账 Schema 与骨架就位 |
| `en/` 纯洁与页锚 | `en/` 仅原文与规定标记；无中文、无译注、无 OCR 噪声、无未裁定标记；每印刷页界页锚与台账、初版初印印刷页一致；markdownlint 只读 0 error；`thorndike check repo` 0 error |
| 内容形态登记 | 每页有 `content_types`／`content_regions`；所有 `table`／`figure`／`formula`／`chemical`／`symbol_run`／`music` 区域有 `content.jsonl` 记录；`content_status` 与页级 `status` 分记，两者均 `ok` 方可入 E；未分类 `other` 为 0 或全部经用户批准；内容页覆盖率 100% |
| 表格保真 | 所有表格为 Markdown 表且行列数、单元格文本与 `table_model` 守恒；无表头表用空表头、无数据提升为表头；跨行跨列只记台账、不重复内容；跨页表单表连续、页锚在单元格词间断点；重复表头、拆表、造“续表”文字为 0；目录／索引未被强作表 |
| 图像与资产 | 每个内容性图版有 manifest 条目（哈希、裁切框、像素尺寸、来源页、权利状态）；文件哈希 0 差；裁切框落在页图内；无上采样、重绘、生成式补绘、去网或静默调色；装饰与非原书页未入正文；withheld 有记录 |
| 公式与化学式 | 所有公式／化学式／反应式有 `printed_form` 与台账记录；`en/` 无 TeX、无 `<sup>`／`<sub>`；上下标只在印本为真正上／下角时映射；无演算、换算、配平、分子量计算、IUPAC 规范化；未决项为 0 或经用户批准 |
| 特殊字符 | `characters.jsonl` 覆盖全部非 ASCII、符号、合字、缩写符、组合标记与非拉丁文字；PUA／控制字符／U+FFFD 为 0；近形替换、静默展开、删变音符与 NFKC 为 0；未编码项有 `<g>`／`<charDecl>` 或挂起记录 |
| 其他特别内容 | 折页、占星盘、幻方、符印、地图、谱系表、平行栏、行间注、乐谱、书影、索引、勘误插页、贴页、手写批注、印章、遮挡与混排页均已分类处置；`other` 为 0 或经批准；无法保真项停并请示而非删改 |
| 比较格式 | TEI P5 正本通过 XML 良构与 schema／一致性校验；JSONL 投影与 TEI 逐条守恒；字段与标准矩阵一致 |
| 标准基线 | 标准矩阵留档于 `results/`；引用含标准号、版本与条款号；判定“参照／不适用”者均有理由；不出现虚假合规声明 |
| 禁译守住 | `git diff -- zh/` 为空（除用户批准外）；`_sources/` 未入库；排除项未混入 |
| Lean | `bin/lean/Thorndike001.lean` 在钉定 Lean 4 版本编译通过、无 `sorry`；记录在 `results/lean-check.txt` |
| 证据链 | 阶段产物、计数、哈希、命令、会话批次与时间可复核；独立复算一致；A4 登记未被覆盖 |

## 1 版本集合、文字基准与页码口径

### 1.1 有效扫描本与动态扩充

有效副本现为 58 个：`baseline/sources.json` 的 8 个扫描底本＋`baseline/alt-sources.json` 的 50 个对校本；清单与 SHA-256 以登记为准（2026-12-21 经 D-13／ADR-0138／ADR-0140 复核为 57；2026-12-22 经 D-18／ADR-0144 卷 IV 收口为 58；此前 60 为中间口径）。`results/copy-registry.json` 为 2026-12-18 A4 既有台账，不重做、不覆盖；2026-12-21 新增／变更副本另见 `results/copy-registry-addendum-2026-12-21.json`（23 条变更），2026-12-22 卷 IV 收口见 `results/copy-registry-addendum-2026-12-22.json`，并已同步 `baseline/sources.json`／`baseline/alt-sources.json` 与校验。

**基准钉（2026-12-18 核对时刻）**：`HEAD`＝`da2e7c0b2c9e25d3f7ade4d4fd70266dce98e123`；`baseline/sources.json` SHA-256＝`9feb7d8479c8455a720e6b79ed0e0c4e2957f5f0f303ac87bd864f2cf34f0bed`；`baseline/alt-sources.json` SHA-256＝`ee672b91d9723a3349d24d761d0b1fc559f0a7a689dc2bfb008d9a1f56a88259`；`rules/00-book-project.md` SHA-256＝`3adfd73687604d2dccdc5a83b0e1ea6e02b1c8810428185928d6c784321817ca`。上述为 2026-12-18 历史 pin，保留原貌；2026-12-19 规则三次再基线（ADR-0131）与 2026-12-20 四次再基线（ADR-0134）后，新批开工前须按 `rules/00-book-project.md` §9.4 重新钉定 `HEAD`、`rules/00-book-project.md` 与相关规则哈希。

**基准钉（2026-12-20 复核时刻；未开工、仅留痕）**：`HEAD`＝`f77a9e6795975dc9a6064d3698105c358d7bebd7`（提交 `f77a9e6`）；`baseline/sources.json` SHA-256＝`9feb7d8479c8455a720e6b79ed0e0c4e2957f5f0f303ac87bd864f2cf34f0bed`（同 2026-12-18）；`baseline/alt-sources.json` SHA-256＝`ee672b91d9723a3349d24d761d0b1fc559f0a7a689dc2bfb008d9a1f56a88259`（同 2026-12-18）；`rules/00-book-project.md` SHA-256＝`125b2ab7671a73f13e920925264292bc619f5f12ad831cf26f7ec9313e16e337`；`.markdownlint-cli2.jsonc` SHA-256＝`07ce45c21ffbe2b9b89204f0531e661a48979b3e0744895bf0df314b7690f6b6`；`Cargo.lock` SHA-256＝`43ce572d56323fe70e79a82e5e3f2cf5e652e9978bce5f3ef43a5443d2abe4e3`；`results/copy-registry.json` SHA-256＝`aea189ffb657abec0e6a5402a3a990b362b2b2879e1830852f6c1b0a2d2ed6c8`（未变）。上述为全量复核时刻快照；每批开工前仍须按 `rules/00-book-project.md` §9.4 重新钉定。

| 卷 | 扫描底本（页图来源，实际印次） | `alt/` 数 | 合计 | 文字基准（D-06／ADR-0130） | 初版初印见证现状 |
| -- | ------------------------------ | --------: | ---: | -------------------------- | ---------------- |
| I | `_sources/vol1_1923_umich.pdf`（1923 初版初印） | 9 | 10 | 1923 Macmillan 初版初印 | 底本为 1923 初印（3211px）；alt 另有 9 本（含 1923 初印多本与 1929 订正二印） |
| II | `_sources/vol2_1923_dli.pdf`（1923 初版初印） | 13 | 14 | 1923 Macmillan 初版初印 | 底本为 1923 初印（3359px）；alt 另有 13 本（含 1923 初印多本与 1929 订正二印） |
| III | `_sources/vol3_1934_osu.pdf`（1934 初版初印） | 4 | 5 | 1934 Columbia UP 初版初印 | 底本为 1934 初印（3232px）；alt 另有 1960 第三印等 |
| IV | `_sources/vol4_1934_spread.pdf`（1934 初版初印，对开扫描） | 4 | 5 | 1934 Columbia UP 初版初印 | 底本为 1934 初印对开（393 图≈786 印页，ADR-0144）；alt 4 本（含 1960 第三印 `vol4_1960_dli`） |
| V | `_sources/vol5_1941_osu.pdf`（1941 初版初印） | 4 | 5 | 1941 Columbia UP 初版初印 | 底本为 1941 初印（3240px）；alt 另有 1959 第三印等 |
| VI | `_sources/vol6_arlima.pdf`（1941 初版初印） | 6 | 7 | 1941 Columbia UP 初版初印 | 底本为 600 dpi 初印；alt 另有 1941 初印（OSU）等 |
| VII | `_sources/vol7_1958_osu.pdf`（1958 初版初印） | 6 | 7 | 1958 Columbia UP 初版初印 | 底本为 1958 初印（3200px）；alt 另有 1958 低清与后印等 |
| VIII | `_sources/vol8_1958_osu.pdf`（1958 初版初印） | 4 | 5 | 1958 Columbia UP 初版初印 | 底本为 1958 初印（3216px）；alt 另有 1958 低清等 |
| 合计 | 8 个扫描底本 | 50 | **58** | 八卷均为初版初印 | 八卷底本均为初印；卷 IV 为初印对开 |

排除项：`_sources/reference/abbyy/` 5 个 PDF（仅检索参考，不转写、不参与异文裁定）；`_sources/witnesses/` 的 PG 文本、IA `_djvu.txt`、calibre 电子书（第二见证本，不作底稿；正本完成后可作事后抽核线索）。

**版本扩充**：A6 已生成候选清单 `results/2026-12-18-pdf-candidates.md`；A7 由用户逐项批准下载／借阅／登记。凡经批准登记的副本，自动纳入 B 组全量转写与 C 组逐段比较，不因重复或清晰度低而跳读（但可在登记时说明其证据角色）。

### 1.2 文字基准与默认正确文本（D-16／ADR-0145 修订；原 ADR-0130）

1. **默认正确文本（D-16 修订）**：以重印或再版读法为默认正确文本（各卷取已核验的最新订正重印／再版；重印彼此互异时全部登记于 `baseline/errata/errata.jsonl` 并逐条裁定）。初版初印（卷 I–II 1923 Macmillan；卷 III–IV 1934 Columbia University Press；卷 V–VI 1941；卷 VII–VIII 1958）作为底本扫描记录与页锚基准，其读法逐条保存在 `baseline/errata/` 与 `baseline/witnesses/`，不得丢失。
2. **差异登记与出注原则**：所有差异（手滑、实质性差异、残留错误、纯排版差异）均须登记入全局勘误表；手滑类（语法疏忽、重复、漏字、拼写／排印）在译文中直接改正、通常不出注；仅对影响学术理解的实质性差异或残留错误出注；纯排版与扫描伪影单列、不出注。
3. **不作多数票**：裁定不得以副本数量多寡为理由；仅依版本证据、文本证据与上述原则。
4. **扫描伪影不是文字异文**：污损、透印、裁切、扫描扭曲、章印遮挡、装订遮挡等只登记为扫描状况，不据此改字。
5. **底本与权威分离**：底本扫描采用已登记初版初印本（2026-12-22 起八卷均为初印；卷 IV 为 1934 初印对开扫描，ADR-0144）；默认正确文本依上述见证序，二者不混同。

### 1.3 印刷页、PDF 页与 `en/` 页数注释

1. **印刷页码与 PDF 页数不是同一概念**。据书目记录，各卷初版与后印次的印刷页码为：I `xl + 835`、II `vi + 1036`、III `xxvi + 827`、IV `xviii + 767`、V `xxii + 695`、VI `xviii + 766`、VII `x + 695`、VIII `viii + 808`；1929 订正二印与初版同为 835／1036 页，1960 年代后印本亦沿用上述总页数。PDF 扫描页数则因封面、藏书票、空白叶、前置页与装订差异而不同（如卷 I 为 868／871／886／888／894 页），不得以 PDF 页序当作印刷页码。
2. **每副本独立映射**：每本副本建立 `scan_page → printed_page` 对齐表（`align.json`）；未印页码的页按 `rules/00-book-project.md` §2.4 用 `scan.N`，罗马数字印刷页写作 `p.xii` 样式；推定标签只入 `notes`，不得冒充印刷页锚。
3. **页锚以文字基准本为准**：`en/` 的 `<!-- p.N -->`／`<!-- p.xii -->`／`<!-- scan.N -->` 按初版初印文字基准本的印刷页标签放置；每章／每文件起始页页锚置于第一行文字之前；其余页界置于上一页最后文字与下一页第一字之间（必要时可置于词内）。
4. **是否每页页界一致不先验假定**：书目总页数相同不等于页界、断词、行款完全一致；C 组须逐页对齐实测，发现页界或分页差异按 `structure`／`typesetting_only` 记录并逐条处理。

### 1.4 并行执行单元（平衡八路）与 K 组前置（rev 8，ADR-0147／ADR-0150）

| lane | 承接 | 副本 | 页读（×3） | 占比 |
| ---- | ---- | ---- | ---------- | ---- |
| V2.1 | 卷 II 前 7 本（底本＋6 对校） | 7 | 22,128 | 14.7% |
| V2.2 | 卷 II 后 7 本对校 | 7 | 22,128 | 14.7% |
| V1.1 | 卷 I 前 5 本（底本＋4 对校） | 5 | 13,293 | 8.8% |
| V1.2 | 卷 I 后 5 本对校 | 5 | 13,293 | 8.8% |
| V6 | 卷 VI | 7 | 16,662 | 11.1% |
| V7 | 卷 VII | 7 | 15,102 | 10.0% |
| V3+4 | 卷 III → 卷 IV（卷内顺序） | 10 | 24,882 | 16.5% |
| V5+8 | 卷 V → 卷 VIII（卷内顺序） | 10 | 23,268 | 15.4% |
| 合计 | 平衡八路 | 58 | 150,756 | 100% |

* **执行覆盖层**：平衡八路；`V2`／`V1` 各切两段（两卷合计 47.0%），`III＋IV`、`V＋VIII` 各并一路（单卷仅 7.2–8.2%）；lane 不改任务节点定义，只改执行主体与写域。
* **并路规则**：`V3+4`、`V5+8` 卷内按序推进，**卷间不混写**；C／D／E 的汇合点仍按卷唯一。
* **页当量**：卷 IV 对开 393 图按 786 印页计（§1.1 表）；上表已折算。
* **放行门**：每卷须 K2 全绿（页数守恒、页图同哈希、双轨**词级 token 覆盖达该卷标定门槛**，见 ADR-0150 附表：卷 VI 0.99，卷 I／II 按实测降标）方可开该卷 lane（唯一卷级门，D-25／ADR-0187）；L1 已按 **D-24**（2026-12-30）重开（D-20 撤销：卷四 p.261 实证整页旋转排表）；L1 契约／Schema／工具为 lane 前置（已就位），真实页试金石随 lane 首遇内容形态页补做，补做前内容形态页 `content_status` 不得标 `ok`、不得入 E，内容形态门随 L2–L4 与 B／E／F 执行恢复（ADR-0187）；渲染源只许 `_sources/clean/`（ADR-0150）。卷 II／VI 底本无文本层，其见证本取自对校**多本交叉**（≥2 本、producer 不同），底本剥离记 no-op。
* **写域**：lane 只写本卷 `_sources/ocr/<copy_id>/`、`baseline/transcription/<vol>/`、`baseline/witnesses/<vol>/`、`baseline/errata/shards/errata-vol<NN>.jsonl`、`results/001-lane-V<n>/`；`en/`、`thorndike-core/`、`errata.jsonl`、两份登记与四件套由主会话单点（ADR-0147）。
* **关键路径**：最长段 16.5%（V3+4），B 段加速上限 150,756／24,882＝**6.1×**；按卷整包八路仅 3.41×。
* **冻结**：拆分期间冻结 `rules/`、两份 sources 登记与 lint 配置；变更须 ADR 并广播全部 lane。

## 2 转写规则（会话模型直读）

### 2.1 铁律（详见任务书 §1）

> 编号说明：以下 R-01–R-05 为规格层转写要点缩写，与任务书 §1 铁律编号表（R-01–R-26）不是同一张表，约束以任务书 §1 为准（rev 5 复核注；rev 9 同步 R-20–R-26）。

* **R-01**：一切辨读、转写、对照、裁定由当前会话模型（多模态直读页图）完成。禁止本地／离线 LLM、模型权重下载；禁止运行 OCR 引擎或读取 PDF 文本层与既有 OCR 结果作底稿、提示或裁定依据。
* **R-02**：本机仅可做非 OCR 的机械操作：哈希、页数读取、PDF 页渲染为图像、字节／行级 diff 统计、清单生成、XML/JSON 校验；不得让本机算法对文字作识别或补全。
* **R-03**：`zh/` 冻结；除用户明确批准，禁止任何翻译行为。
* **R-04**：所有已登记副本一律全量转写；不得先筛“最清晰的一本”跳过其他副本；不得以已有部分转写替代全量。
* **R-05**：逐条裁定；原读法与裁定依据必须留痕；不得静默改字或机械批量替换。

### 2.2 副本标识与中间产物布局

* 副本标识 `copy_id`＝PDF 文件名去扩展名（如 `vol1_1929_dli`），58 本内唯一；新增副本不得复用旧 `copy_id`。
* 逐副本中间产物（**不入 Git**）位于 `_sources/ocr/<copy_id>/`：
  * `pages.md`：逐页转写文本（保留页界与结构）；
  * `pages.jsonl`：页级记录，字段沿用 `baseline/README.md` 的 `pages.jsonl` 约定（`volume`、`scan_page`、`printed_page`、`status`、`notes`、`source_sha256`），另加 `copy_id`；
  * `layout.jsonl`：版式记录，字段沿用 `baseline/README.md` 的 `layout.jsonl` 约定（`running_head` 支持可选段、`margin_headings`（页边段落小标题）、`footnote_columns`、`footnotes`、`notes`），另加 `copy_id`；
  * `paragraphs.jsonl`：段落切分记录（见 §3.1），每行含 `volume`、`copy_id`、`scan_page`、`printed_page`、`para_id`、`kind`、`order`、`text`、`page_span`、`continues_from_previous`、`continues_to_next`、`status`、`notes`、`source_sha256`（rev 5 增 `languages`／`scripts`）。
  * `alto/<scan_page>.xml`：ALTO XML 4.4 版式结构记录（见 §2.3 第 0 条与任务书 R-16）。
  * `rounds/rNN/`：第 NN 轮独立直读结果（`round.jsonl` 及 ALTO 结构版本）；每轮元数据含 `copy_id`、`scan_page`、`printed_page`、`round`、`session_id`、`model`、起止时间（ISO 8601）、`image_sha256`、`layout_sha256`、`languages`、`scripts`、`output_sha256`、`status`。
  * `rounds-compare.jsonl`：`thorndike rounds compare` 生成的逐页逐轮差异分类与共识记录（确定性投影）。
  * `recognition.tei.xml`：轮次校勘正本（TEI P5 v4.12.0 章 12／13；`<app>` 承载轮次异读，`<witness>` 为轮次 id；表格／公式／图形按章 15，符号按章 5）。
  * `content.jsonl`：内容形态台账（rev 9，见 §2.3 第 8–14 条与任务书 §1.1）；逐区记录 `table`／`figure`／`formula`／`chemical`／`symbol_run`／`music` 的模型、呈现模式、状态与证据。
  * `characters.jsonl`：字符台账（rev 9）；每卷每个非 ASCII／符号／合字／缩写符／组合标记码位一条，含码位、Unicode 名称、区块、字形变体、出现位置、是否编码与 TEI `<g>`／`<charDecl>` id。
  * `assets/<asset_id>/`：内容性图版的裁切候选与裁切框记录（rev 9；最终裁图入 `en/assets/<volume>/`，中间候选不入 Git）。
* 逐副本转写以页为单位，但段落记录跨页合并；页图由 PDF 按原生分辨率渲染后直接交会话模型读取；**不得**开启或读取 PDF 文本层辅助辨识。渲染参数（DPI／矩阵）与来源页索引记入批次日志。
* **与 `rules/00-book-project.md` §2.5 的衔接**（rev 3 补）：B 组逐副本中间台账写在 `_sources/ocr/<copy_id>/{pages,layout,paragraphs,content,characters}.jsonl`（不入 Git，字段同 `baseline/README.md`）；`baseline/transcription/<volume>/{pages,layout,content,characters}.jsonl` 是 E 组装时按文字基准本（初版初印）生成的最终台账，字段同构且与 `en/` 页锚一一对应；B／C／D 阶段不写 `baseline/transcription/`。`en/assets/<volume>/manifest.json` 为公开资产台账，随 E 组装配生成（rev 9）。

### 2.3 逐页转写内容范围

0. **逐页结构分析先行（硬性）**：每页转写前必须先由会话模型直接看页图完成**版式结构分析**，结果写入 `layout.jsonl` 与 ALTO 4.4 `alto/<scan_page>.xml`；结构分析至少包括：页眉／页脚结构与页码位置、正文栏数与栏宽、段落缩进与分段标志、页边段落小标题的侧别／原折行／段落锚点、脚注栏数（0／1／2）与栏流、跨栏与跨页续接、表格与图线、图版与图注、页界断句断词、空白页／非原书页标识、块／行阅读顺序与坐标、每块／行语言与文字（BCP 47＋ISO 15924）及方向（`BASEDIRECTION`）。结构分析未完成的页不得开始正文转写，不得标记 `ok`，不得以正文文字转写代替版式核对。
0a. **每页 ≥3 轮独立直读（rev 5 硬性）**：每页文字须由至少 3 个独立会话／上下文轮次分别直读得到（互不可见其他轮次与既有转写）；每轮独立完成结构分析＋全页转写；由 Rust 工具 `thorndike rounds check`／`rounds compare` 校验并输出 `rounds-compare.jsonl`；任两轮差异、`[unclear]`／`[?]`、结构不一致、语言／文字歧义、低清或非拉丁文字页自动追加轮次（无固定上限），直至全部一致或交用户裁定。OCR／图片识别子代理调用按现行口径：旧“成对调用 OCR1／OCR2（至多 10 对）”条款已由 ADR-0159 取代（2026-12-29），其数字上限与类型限定又由 ADR-0176 取代（2026-12-31）——实例数、并发数、波次数不设上限，OCR1–OCR10 仅为角色标签、可用类型以宿主暴露为准，期间性授权以 `lane-phase.json` 为准且 ≤ 2027-03-31；子代理只执行单轮独立直读、不比较、不裁定、不写仓库文件，主会话负责核对、裁定与留痕。
0b. **多语种与多文字（rev 5 硬性）**：语言不限于英语。每页、每 block、每行按 BCP 47（RFC 5646／RFC 4647）标注（如 `en`、`la`、`fr`、`de`、`it`、`grc`、`he`、`ar`、`syc`、`cop`、`hy`），语言子标签取 ISO 639 代码（ISO 639:2023 及 ISO 639-3），文字子标签取 ISO 15924:2022 四位字母（如 `grc-Grek`、`he-Hebr`、`ar-Arab`）；**原文文字为主、标准化转写为辅**：保留希腊文、希伯来文、阿拉伯文、叙利亚文、科普特文、亚美尼亚文等原文字符；转写（ISO 9／233／259／843／15919 或 ALA-LC，按文种）仅作辅助字段 `translit`，不得替代原文；RTL 文本按 Unicode UAX #9 处理并在 ALTO 标 `BASEDIRECTION="rtl"`；Unicode 未编码字符以 TEI `<g>`／`<charDecl>` 登记；不得做不可逆归一化，原始串（`raw`）与 NFC 比较键（`nfc`）并存。
1. **全部书页**：从扫描第 1 页到末页逐页处理，包括封面、藏书票（注明非原文页）、前置页、章首、正文、脚注、页边段落小标题、图表、图版说明、附录、书目、索引与排印空白页。空白页记 `status: blank`，缺失页记 `missing`，不得跳过不计。
2. **原文存真**：保留原书拼写、大小写、标点（含弯引号、长 s、合字展开与否的原始字形判定）、连字符、变音符号、希腊文、拉丁文、希伯来文等；原书误植照录并登记，不得静默改正。
3. **页边段落小标题（side-head；不是注释）**：按 `rules/00-book-project.md` §2.3 转写为对应段首加粗短句；同时在逐副本版式记录保留其侧别与原折行，供 `layout.jsonl` 的 `margin_headings` 使用。原书脚注全部为页底脚注（通常双栏、可跨栏续排），在 `footnote_columns`／`footnotes` 中记录。
4. **脚注**：保留编号、正文位置与脚注文本；键名 `fn<印刷页>-<原书序号>`（原书按章连续编号时保留原序号：卷 III 印刷页 5 为 `fn5-7`，卷 VIII 印刷页 5 为 `fn5-3`…`fn5-6`），并满足页号前缀校验；跨栏／跨页按版式台账规则记录。
5. **表格与图版（总则）**：表格一律转写为 Markdown 表（结构保真，不重排语义；空表头、跨行跨列、单元格内折行与跨页页锚按第 9 条处理）；图版按原位置登记图注，内容性图版裁图另存 `en/assets/<volume>/` 并在 `manifest.json` 记录来源页、裁切框、哈希与权利状态（第 10 条）。
6. **不可辨处**：记 `[unclear]`（完全不可辨）或 `[?]`（存疑读法），并在页级记录中注明位置与替代候选；不得猜补。最终 `en/` 中应为 0（除非用户逐条批准保留）。
7. **非原书页面元素**：图书馆藏书票、章印、铅笔批注、扫描批次条码等不进入原文正文；只在页级记录 `notes` 中说明其对文字的遮挡。
8. **内容形态分类先行（R-20）**：每页结构分析须同时给出 `content_types` 与 `content_regions`（表格、图版、地图、图表、图示、公式、化学式、符号串、乐谱、装饰、非原书页、其他），并在 `layout.jsonl` 记录区域坐标、阅读顺序、旋转与状态；未分类者记 `other` 并停页请示，不得以普通正文静默带过。每页内容形态完成度另记 `content_status`，与文字 `status` 分开；两者均 `ok` 方可进入 E 组。
9. **表格（R-21）**：表格以 TEI P5 §15.1 `<table>`／`<row>`／`<cell>` 为结构正本（跨行跨列用 `@rows`／`@cols`）；`en/` 一律用 Markdown 表。无印刷表头者用空表头行，不得把首行数据提升为表头；跨行跨列内容置于左上单元格、被跨单元格留空，跨度只入台账；单元格内多行合并为单空格，原折行入台账；跨页表保持单表，页锚按 §1.3 置于单元格内词间断点；不得重复表头、拆表或造“续表”文字。
10. **图像与其他媒体（R-22）**：只从页图原像素裁切内容性图像，禁重绘、生成式补绘、去网、上采样、调色（必要色彩管理须留痕）；资产入 `en/assets/<volume>/`，`manifest.json` 记 `asset_id`、来源页、`copy_id`、裁切框（像素）、旋转、色彩、哈希、字节、像素尺寸、图注位置与权利状态；`en/` 以 `![](../assets/<volume>/<file>)` 链接并转录原图注（写法见 `content-forms.md` §3），空 alt，不写描述性文字；装饰、藏书票、馆藏章、条码、水印、铅笔注不入正文，只记遮挡。
11. **数学公式（R-23）**：按印本字符、运算符与排布转写；禁现代化、换算、演算与改错；行内式用 Unicode 数学字符；多行、叠式、矩阵与需要对齐的式子用 `text` 定宽块（仅限此类），块内保留原空格与换行；上下标仅在印本为真正上／下角且 Unicode 有同形码位时使用，否则挂起；TeX 只可入台账 `tex` 辅助字段，不得入 `en/`。
12. **化学式与炼金符号（R-23）**：分子式、经验式按印本元素顺序、大小写、下标、上标、括号、结晶点与电荷转写，不按 Hill 序重排、不作配平与分子量计算；反应式保留原箭头与条件位置；结构式按图版处理；炼金符号用 Unicode Alchemical Symbols（U+1F700–U+1F77F）或 TEI `<g>`／`<charDecl>`，不得以行星符或近形符替代；不适用 IUPAC 规范化。
13. **特殊字符（R-24）**：非 ASCII、符号、合字、缩写符、变音符与非拉丁文字按原字形与码位转写；禁近形替换、静默展开、删变音符与 NFKC；拉丁变音符与希腊文用 NFC 预组合，合字／缩写符／上下标／符号不分解；希伯来、阿拉伯、叙利亚等组合标记保留原序，NFC 仅作比较键；PUA、控制字符、U+FFFD 与私用区码位不得入 `en/`；未编码字符以 `<g>`／`<charDecl>` 登记并挂起。
14. **其他特别内容（R-25）**：折页表、折页图、占星盘、幻方、符印、地图、谱系表、平行栏、行间注、乐谱、书影、广告与出版社书目、索引、勘误插页、贴页、手写批注、印章、装订遮挡、透印、混排页等，按 `content-forms.md` §7 分类处置；不得以“排不出来”删改、缩略或以现代等价物替代；未分类或无法保真者停并请示。

### 2.4 正本 `en/` 的“纯洁干净”定义

1. 文件只含英文原文转写（含标题、正文、脚注定义、Markdown 表、图注、必要图版链接、印本公式与化学式）、规定标记（`<!-- p.N -->`／`<!-- p.xii -->`／`<!-- scan.N -->`（含表格单元格内页锚）、`[^fn…]` 标记与定义、星号强调／加粗段落小标题、公式用 `text` 语言围栏定宽块、`../assets/<volume>/<file>` 图版链接）以及经裁定的原文读法。
2. 不含任何中文、译者注、解释性按语、OCR 输出残片、页码猜测、未登记的 `[unclear]`／`[?]`、页锚注释以外的 HTML 标签（含 `<sup>`／`<sub>`／`<br>`）、TeX 的 `$…$` 或 `\(…\)`、PUA／控制字符／U+FFFD、编辑性方括号或非原书印出的“（续）”类标记、隐藏文本、未裁定异文。
3. 版式与命名遵守 `rules/00-book-project.md` §3：卷文件夹固定英文名；章文件 `NN_English_Title.md`；每文件一个 H1；英文 H1 为章题／卷题。
4. 应通过 `.markdownlint-cli2.jsonc` 只读规则面（不得对 `en/` 运行 `--fix`，不得为 `en/` 关闭或放宽规则）与 `thorndike check repo`（含 `pages`／`transcription` 与文档体积门禁）。
5. 原书页界注释按 `rules/00-book-project.md` §2.4 与 §1.3 精确放置；页级日志与 `baseline/transcription/<volume>/pages.jsonl`、`layout.jsonl` 对齐。
6. 若某处在全部已登记副本中均不可辨，须先提交用户；获准后才可在正本保留标记并同步登记 `baseline/errata/`。

## 3 逐段对齐、版本比较与裁定

### 3.1 对齐单元、段落账本与位置编码

* **双层对齐**：保留“副本扫描页 → 印刷页”页级对齐表；比较主单元为**段落**（paragraph）。页级对齐只负责定位与页锚守恒，逐段比较负责语义与文字差异。
* **段落定义**：正文以原书首行缩进／分段标记为界；标题、引文段、列表项、脚注、页边段落小标题、表格（按行或单元格）、表注、图版、图题／图注、公式、化学式、符号串、目录、索引、广告页各为独立结构单元，以 `kind` 区分（`body`／`heading`／`quote`／`list`／`footnote`／`side_head`／`margin_note`／`table`／`table_note`／`figure`／`caption`／`formula`／`chemical`／`symbol`／`toc`／`index`／`advert`）。目录、索引与广告页用专门 `kind`，不得强作表格。跨页段落合并为一个段落对象，以 `page_span` 记录跨页位置（含页与字符偏移）。
* **`para_id` 编码**：`v<卷>-p<印刷页标签>-<两位段序>`（如 `v1-12-03`）；前置无印刷页用 `v<卷>-scan<扫描页>-<两位段序>`；`para_id` 在同一卷内唯一且稳定。同一段落跨页时以起始页编码，后续页通过 `page_span` 引用。
* **每副本段落账本**：`paragraphs.jsonl` 记录该副本的段落切分、文本、页跨度、状态；每卷另建权威段落骨架（由初版初印基准本先建），所有副本按内容／位置对齐到该骨架，缺段记 `missing`，多段记 `inserted` 或 `structure` 差异，不得静默删除。
* **对齐顺序**：先同页内按 `order` 对齐；跨页段落按 `page_span` 续接；结构差异（段落合并／拆分）单独记录 `structure`，保留两侧原始切分，不得为对齐而改写文本。

### 3.2 逐段比较与差异抽取

1. **原始文本不改写**：存储文本保留原始字符（UTF-8，不做 Unicode 归一化覆盖）；用于对齐的比较键可采用 NFC（UAX #15）等无损映射，但原始串必须同时保留，任何归一化规则须列明并可逆，**不得以归一化抹除潜在异文**。
2. **两层差异统计**：
   * 原始层：逐副本逐段原始字符/词元比较；
   * 对齐层：只忽略明列的版式／呈现差异（行末断词、换行空白、连字字形呈现等），每条规则登记在案；忽略项仍须保留原始层计数，不得吞掉未检查差异。
3. **差异分类**：`layout`／`wording`／`punctuation`／`numeral`／`name`／`footnote`／`table`／`table_structure`／`figure`／`caption`／`formula`／`chemical`／`symbol`／`glyph`／`script`／`language`／`transliteration`／`structure`／`typesetting_only`／`scan_artifact`。版式层与扫描伪影单列计数；文字、结构、符号与公式层差异逐条进入裁定。
4. **逐段覆盖**：每卷每印刷页每段均有读数矩阵（缺页、缺段有状态说明）；每页／每段原始差异数＝各类已分类数之和，未分类为 0。
5. **不得抽样**：`不计成本` 落实为全量逐段比较；不得用抽样、跳段或“全部采用某印次”的批量口径代替逐条判断。

### 3.3 比较记录格式：TEI P5 正本＋JSONL 投影

1. **TEI P5 正本**：每卷校勘记录以 TEI P5（Guidelines for Electronic Text Encoding and Interchange，Version 4.12.0，2026-07-28）第 13 章 Critical Apparatus 为正本，落 `baseline/witnesses/<volume>/variants.tei.xml`：
   * 使用 `<listWit>` 与 `<witness xml:id="...">` 登记全部见证副本；
   * 每条异文用 `<app xml:id="...">`，内含 `<lem wit="#...">` 与 `<rdg wit="#...">`（§13.1.1–13.1.2），以 `<rdgGrp>` 归并同读法；
   * 以段落为同步片段采用 parallel segmentation（§13.2.3）；结构性缺段用 `<gap>` 或等价机制，具体以 TEI 合法元素表达并写入 `<encodingDesc><variantEncoding>`；
   * `type`／`ana` 承载 `kind`，`resp`／`cert` 承载证据强度与责任者；多副本同读法合并列出全部 `wit`；
   * 记录位置以 `para_id` 与印刷页坐标双重锚定（`loc` 或 `from`／`to`），确保段落重排时仍可追溯；
   * 表格用 TEI P5 第 15 章 §15.1 `<table>`／`<row>`／`<cell>`（跨行跨列 `@rows`／`@cols`）；公式用 §15.2 `<formula notation="printed">`（在 `<encodingDesc>` 声明 `printed` 为印本转写记号）；图形用 §15.4–15.6 `<figure>`／`<graphic>`（`@url` 指向 `en/assets/<volume>/`）；符号用第 5 章 `<g>`／`<charDecl>`（与 `content-forms.md` §2–§6 对应）。
2. **JSONL 投影**：`baseline/witnesses/<volume>/variants.jsonl` 由 TEI 正本机械投影生成，供 `thorndike` Rust 工具与统计使用；一行一个 `app`／差异条目，字段至少：`variant_id`、`volume`、`printed_page`、`para_id`、`kind`、`readings`（含 `copy_id` 列表）、`verdict`、`authority_basis`、`chosen_reading`、`status`、`evidence`、`tei_xpath`。
3. **单一事实源**：TEI 是校勘记录唯一正本；JSONL 禁手改，生成脚本与校验器以 Rust 实现（`thorndike-core/`，禁止 `unsafe`，不新增 Python，不改 `sep-core/` 上游副本；ADR-0141 批准的 `sep-core/` 本地安全补丁除外）；同一 TEI 两次投影须字节一致。
4. **页码与副本状态**：`baseline/witnesses/<volume>/summary.md` 供人读摘要，统计各副本覆盖率、页界差异、差异分类计数与未裁定清单；与 JSONL、TEI 计数守恒。
5. **工具约定（001-C0，2026-12-21）**：TEI XML 与 JSONL 字段映射、错误码与命令面见 `contracts/tei-jsonl.md`。校验命令 `thorndike tei check <FILE>`；投影命令 `thorndike tei project <FILE> --out <JSONL>`（按 `(para_id, variant_id)` 排序，同一 TEI 两次投影字节一致；校验失败不写盘）。工具只做校勘记录的机械校验与投影，不承担辨字或裁定。

### 3.4 裁定规则（D 组）

* **逐条裁定**：每条文字差异（或同源成组差异，组内逐页／逐段列出）建立裁定记录；`variant_id` 格式 `v<卷>-p<印刷页>-<序号>`，跨页／前置页同样唯一。
* **默认正确文本（D-16／ADR-0145 修订）**：`chosen_reading` 默认取重印／再版读法（与 `baseline/errata/errata.jsonl` 的 `default_text` 一致；按各卷已核验最新订正重印／再版，互异时逐条裁定）；初版初印读法保存为证据（`first_printing.text`、`baseline/witnesses/`），不得丢失。
* **分类与出注**：手滑类（`slip_grammar`／`slip_duplication`／`slip_omission`／`slip_typo`）在译文中直接改正、不出注；实质性差异（`substantive`）与残留错误（`residual_error`）出注；纯排版差异（`typesetting_only`）仅登记；所有差异均入全局勘误表。`verdict` 取值保留 `author_revision`／`printing_correction`／`original_misprint`／`later_misprint`／`scan_artifact`／`unresolved`。
* **表格差异分层**：单元格文字差异记 `table`；行列增减、跨行跨列、表头层级、合并／拆分与页界落点记 `table_structure`；空单元格与破折号、空白与缺格不得混淆；不得为对齐而补行、补列或重复表头。
* **图版差异分层**：图注文字差异记 `caption`；图版有无、错版、换图、折页分段与裁切差异记 `figure`；扫描污损、网纹与套印偏移记 `scan_artifact`；不得仅凭像素相似度判为同图，须以图版号、图注与相邻页序为证。
* **公式与符号差异**：公式排布、运算符、上下标与化学式元素顺序／大小写差异记 `formula`／`chemical`；码位或字形差异记 `symbol`／`glyph`；重印把历史记号现代化时，只有不改变语义的纯排印差异记 `typesetting_only`，否则按 `substantive` 逐条裁定，不得整体套用现代写法。
* **1929 订正二印与各后印**：其 corrections 逐条进入比较、登记与裁定；按 D-16 作为默认正确文本来源，但仍须逐条留读法与证据，不得跳过登记或整体套改。
* **原书误植**：初印自身误植、重印已更正者记为手滑类并直接改正（`default_text` 取重印读法）；重印仍残留或重印未改者记 `residual_error` 并出注；无证据分歧记 `unresolved` 挂起。
* **待裁升级**（ADR-0149，2026-12-30 落地）：常规条目由 AI 三读链终裁（一读、二读不同子代理盲读，第三读主代理 100% 复核；三读全一致才落判，任一不一致转 `unresolved`，禁止多数票）；`unresolved` 逐条整理候选读法、各副本证据与建议，交用户逐条裁定；未裁定前不得写入 `en/`。裁定链承载于勘误表三字段 `adjudicator`（`ai_chain`／`user`／`legacy`）、`second_read`（`agent`／`model`／`chosen_reading`／`agrees`）、`escalation`（`none`／`to_user_pending`／`to_user_decided`）；历史条目缺失等同 `legacy`，不补三读记录。`adjudicator=ai_chain` 时 `evidence` 须含三读记录路径（`results/001-lane-V<n>/d-reads/<variant_id>.md`）。
* **记录落点**：`baseline/witnesses/<volume>/variants.tei.xml`、`variants.jsonl`、`summary.md`；全部差异另入全局勘误表 `baseline/errata/errata.jsonl`（机器）与 `errata.md`（生成人读）。
* **书末索引、书目、附录**是否作为正本 `en/` 交付章节待用户裁定；全量转写与对照仍按全页执行。

### 3.5 适用标准与筛查结论（`rules/08-intent-first.md` §13，ADR-0042）

已按 `rules/README.md` 规范性引用标准清单筛查并联网核验。**筛查结论**：不存在直接规定“跨版本异文比对格式”的单一 ISO/GB 标准；本任务采用 TEI P5 第 13 章作为校勘正本的学术事实标准，辅以下列国标／国际标准约束编码、元数据、日期、引用与误差分类；对不直接适用者如实标注“参照”或“不适用”，不宣称 ISO/GB 合规。

| 领域 | 标准／规范（版本） | 条款／要点 | 本任务落地 | 适用判定 |
| ---- | ------------------ | ---------- | ---------- | -------- |
| 规则与规格起草 | GB/T 1.1-2020 | 文件结构与助动词分级 | 本任务书与规格的“应／宜／可” | 适用（参照） |
| 字符编码与归一化 | ISO/IEC 10646:2020；Unicode UAX #15 | UCS 字符集；NFC／NFD 等价 | 正本 UTF-8；比较键用 NFC，原始串保留 | 适用（编码与比较键） |
| 字符串排序 | ISO/IEC 14651:2025；UTS #10 | 国际串排序与比较方法 | 仅用于索引／清单排序；**不用于异文比对** | 部分适用 |
| 校勘正本 | TEI P5 Guidelines v4.12.0 第 13 章 | §13.1 `<app>`／`<lem>`／`<rdg>`／`<witness>`；§13.2.3 parallel segmentation | `variants.tei.xml` 正本与 JSONL 投影 | 学术事实标准（非 ISO/GB） |
| 学术编辑原则 | MLA Guidelines for Editors of Scholarly Editions | 文本选择、校勘、校对计划与准确性 | 版本说明、校勘记录与复算 | 参考（学术规范） |
| 标点 | GB/T 15834-2011 | 标点符号用法 | 中文说明与报告；不规范化英文原书标点 | 适用（中文文档）；不用于英文转写 |
| 数字 | GB/T 15835-2011 | 出版物上数字用法 | 报告、统计与候选清单数字体例 | 适用（报告） |
| 编校差错分类 | CY/T 266-2023 | §5 表 1–3 差错判定与计错 | 差异分类与 `kind` 映射参照 | 参照（面向中文图书） |
| 数字出版审校 | CY/T 158-2017 | §5.5.3 对校、本校、他校、理校 | 逐段对校方法说明 | 参照 |
| 古籍整理 | CY/T 124-2015 | §5.1 底本；§5.2 校本；§5.3 校勘记 | “文字基准本／对校本／校勘记”术语参照 | 参照（对象不同） |
| 参考文献与引证 | ISO 690:2021；GB/T 7714-2025 | 信息与文献引用规则 | 候选清单、证据与报告引用 | 适用（引用） |
| 日期时间 | ISO 8601-1:2019；GB/T 7408.1-2023 | 日期时间表示 | `steps.at`、批次与清单时间 | 适用 |
| 语言与文字代码 | ISO 639:2023（含 ISO 639-3 代码）；ISO 15924:2022；BCP 47（RFC 5646／RFC 4647） | 语言代码；文字名称代码；语言标签语法与匹配 | 逐页／block／行 `xml:lang`／`LANG` 与 `languages`／`scripts` 元数据 | 适用（元数据） |
| 多文字处理 | Unicode UAX #9（Revision 52，Unicode 18.0.0）；Unicode UAX #29（Revision 49，Unicode 18.0.0） | 双向算法；字素／词／句边界 | RTL 方向标注；词／字素级差异切分 | 适用（比较与标注） |
| 版面结构与转写 | ALTO XML 4.4（Library of Congress，2023-04-07，`ns-v4`）；TEI P5 v4.12.0 第 12 章 | ALTO `Page`／`TextBlock`／`TextLine`／`String`，`LANG`／`OTHERLANGS`／`BASEDIRECTION`、阅读顺序；TEI 转写与 `<g>`／`<charDecl>` | 每页 `alto/<scan_page>.xml` 与逐轮结构；TEI 转写标记 | 行业事实标准（非 ISO/GB） |
| 表格结构与体例 | CY/T 170-2019（C34）；TEI P5 v4.12.0 §15.1；ALTO 4.4 `ComposedBlock` | 表号／表题／表头／表注顺序（参照）；`<table>`／`<row>`／`<cell>`、`@rows`／`@cols`；ALTO 无 `Table` 元素，表格区域以 `ComposedBlock` 记 | `table_model`、Markdown 表、空表头与单元格跨度规则 | 参照（CY/T，面向中文出版物）；学术事实标准（TEI） |
| 插图与图版 | CY/T 171-2019（C35）；TEI P5 v4.12.0 §15.4–15.6；ALTO 4.4 `Illustration` | 图号／图题／图注（参照）；`<figure>`／`<graphic>`；`Illustration` 区域 | 图版分类、图注位置、资产 manifest、折页分段 | 参照（CY/T）；学术事实标准（TEI）；行业事实标准（ALTO） |
| 数学公式 | TEI P5 v4.12.0 §15.2；ISO 80000-1:2022（C18，仅量／单位总则） | `<formula notation="printed">`；量、单位与符号的一般原则；**ISO 80000-2／-9 未登记，不作规范性引用** | `formula_model`、印本线性化、`text` 定宽块、上下标映射 | 学术事实标准（TEI）；ISO 80000-1 仅适用量／单位；公式转录无直接适用 ISO/GB |
| 化学式与炼金符号 | 检索未发现直接适用于历史印本化学记号转录的 ISO/GB 标准；IUPAC 命名与符号建议仅作学术参照（未登记） | — | 印本元素顺序／大小写／上下标／箭头保真；不配平、不规范化 | 无直接适用；留筛查结论 |
| 特殊字符与文字 | ISO/IEC 10646:2020（C93）；Unicode UAX #15（C94）／#9（C104）／#29（C103）；ISO 15924:2022（C62）；BCP 47（C102）；TEI P5 v4.12.0 第 5 章 | UCS 码位；NFC；双向算法；字素边界；文字代码；`<g>`／`<charDecl>` | `characters.jsonl`、码位台账、RTL 标注、未编码字符登记 | 适用（编码、标注与比较） |
| 图像文件与裁切 | 检索未发现规定“历史印刷品图版裁切”的 ISO/GB 标准；PNG／JPEG 仅作容器格式使用（未登记） | — | 原像素裁切、无上采样／重绘、哈希与裁切框登记 | 无直接适用；不宣称合规 |
| 机器可读存储 | ISO/IEC 21778:2017（JSON，2023-03-06 确认） | JSON 语法（JSONL 每行一个 JSON 文本） | `rounds-compare.jsonl`、`rounds check` 输入／输出与既有 JSONL 投影 | 适用（序列化语法） |
| 记录管理 | ISO 15489-1:2016；GB/T 26162-2021 | 文件管理与可追溯 | 证据留存、只追加日志 | 适用（过程） |
| 规格与信息项 | ISO/IEC/IEEE 29148:2018；15289:2019 | 需求与生命周期信息项 | 本规格与证据五属性 | 适用（参照） |
| 翻译评估 | ISO 5060:2024；ISO 17100:2015 | 笔译服务与评估 | 仅在后续翻译阶段适用 | 不适用（本阶段转写／校勘） |
| OCR 质量 | 检索未发现直接适用的历史印刷品英文 OCR 准确率 ISO/GB 标准；ISO/IEC 30116 为 OCR-B 字符印刷质量，不适用 | — | 以 100% 会话直读、逐页／逐段复核与独立复算保证质量 | 无直接适用；留筛查结论 |

> 登记核对注（rev 5，2026-12-21；ADR-0143 补登）：本表所列 ISO/IEC 10646、Unicode UAX #15、ISO/IEC 14651／UTS #10、MLA Guidelines、CY/T 158-2017、CY/T 124-2015 与 ISO 639 系列已由 **ADR-0137** 补登（C93–C100）；ALTO XML 4.4、BCP 47（RFC 5646／RFC 4647）、Unicode UAX #9／#29、ISO/IEC 21778:2017 已由 **ADR-0143** 补登（C101–C105）；ISO 639 系列以 ISO 639:2023（现行，2023-11，代替 ISO 639-1/-2/-3/-5/-4）为准，旧 ISO 639-3:2007 已撤销（参见 `rules/standards.json` C100 更新）。UAX #15（Unicode 18.0.0，Revision 58，2026-08-12）、UAX #9（Revision 52，2026-09-01）、UAX #29（Revision 49，2026-09-01）、UTS #10（Revision 55，2026-08-31）、ISO/IEC 21778:2017（2023-03-06 确认）与 ALTO 4.4（2023-04-07 发布）已联网核对；TEI P5 v4.12.0（2026-07-28，revision 113e933e2）为学术事实标准（非 ISO/GB）。本表为任务内参照，不宣称 ISO/GB 合规。

rev 9 补注（2026-12-23）：ISO 80000-2（数学符号）与 ISO 80000-9（物理化学量与单位）**未登记于 `rules/standards.json`**，IUPAC 建议亦非 ISO/GB 标准；本任务因此不将其作规范性依据，只在术语与报告层面参考。若后续要把公式／化学式规则升格为规范条款，须另立 ADR 补登并同步 `rules/standards.json`。CY/T 170-2019／171-2019 已登记为 C34／C35，本书只作“参照”，不宣称中文出版物体例合规。

**机检与工具**：TEI XML 良构／一致性与 JSONL 投影守恒校验由 Rust 实现并纳入 `thorndike check`（新增检查器须另立任务并遵守零信任；不得以机检全绿替代人审）。差异人工／会话判断记录须可复核。

## 4 `en/` 装配与门禁

1. 装配输入仅限已裁定 `decided` 的段落与页读法；任何 `unresolved` 段落不得进入交付正本。
2. 按 `rules/00-book-project.md` §3 的卷文件夹与章文件切分；每章起始页页锚在该页首行之前；其余页锚按原文词间断点放置；页锚使用初版初印印刷页标签（D-09）。
3. 脚注定义置于章末（沿用现有 `en/` 体例），脚注键与正文标记一一配对，保留原书编号；页边段落小标题加粗短句与 `layout.jsonl` 一致；表格与图注按 §2.3 第 9–10 条处理。
4. **内容形态呈现**：表格只用 Markdown 表（空表头、跨行跨列、单元格折行、跨页页锚按 §2.3 第 9 条与 `content-forms.md` §2）；图版用 `../assets/<volume>/<file>` 链接并转录原图注，资产与 `manifest.json` 同步入库；公式与化学式按印本字符与排布，必要时用 `text` 围栏定宽块；`en/` 不出现 `<sup>`／`<sub>`／`<br>`、TeX 或 PUA／控制字符。
5. 机检门（全部必须绿）：
   * `bunx markdownlint-cli2 --config .markdownlint-cli2.jsonc --no-globs "en/**/*.md"` 只读通过（不得 `--fix` 改写 `en/`）；
   * `cargo run --locked --release -- check repo`（`summary`／`quotes`／`doc-size`／`junk`／`pages`／`transcription`）；
   * `thorndike content check`（L1 交付；校验 `content.jsonl`、`characters.jsonl`、资产 manifest 与 `en/` 呈现；命令名以 L1 契约为准）；
   * 自定义只读统计：页数守恒、页锚与台账一致、段落覆盖率、TEI↔JSONL 计数守恒、内容形态覆盖率、表格单元格守恒、未裁定标记为 0；统计工具以 Rust 实现在 `thorndike-core`（另行立任务），输出入 `specs/001-critical-en-base-text/results/`。
6. 本轮 rev 3（2026-12-20 复核补遗修订）不改 `en/`、`zh/`、`baseline/transcription/` 已有台账；既有卷 I 试点 11 页（`en/Volume_I_The_First_Thirteen_Centuries_of_Our_Era/01_Introduction.md` 与 `baseline/transcription/vol1/`）与骨架文件的归并单列为补遗任务 **E0**，2026-12-20 经用户批准（D-12，待执行），在正式批次中按新基准流程核对或重做／替换并留证。

## 5 Lean 4 形式化证明

### 5.1 目的与边界

* 证明对象是**任务书流程的抽象模型**，不是原书文本内容、OCR 准确率、页数／段落准确性或历史学命题。
* 模型以 Lean 4 核心库（`Init`）书写，不依赖 Mathlib；工具链钉为 Lean `v4.37.0`；证明不得含 `sorry`／`admit`。
* 源码：`specs/001-critical-en-base-text/bin/lean/Thorndike001.lean`；编译记录：`specs/001-critical-en-base-text/results/lean-check.txt`。
* rev 9 的内容形态规则（§2.3 第 8–14 条、任务书 §1.1 与 `content-forms.md` §1–9）不改变本节证明边界；其机械校验由 L1 的 Rust 工具与 F 组独立复算承担，不以 Lean 证明替代内容形态核对。

### 5.2 模型与必证定理

模型元素：`Copy`（副本：`cid`、`vol`、`pages`、`isBaseline`）、`Reading`（副本对某页的读数）、`Verdict`（裁定类型）、`Action`（流程动作）、`DistinctTexts`（一页的异文读数集合）。必证定理（名称与 Lean 源码一致）：

| 定理 | 含义（对应任务书规则） |
| ---- | ---------------------- |
| `existsUnique_of_length_one`／`baseline_unique` | 每卷筛出的底本列表恰为 1 项时，存在唯一底本 |
| `plan_covers` | 比较计划包含副本全集中的每个副本（不得漏本） |
| `allPages_covers` | 全量转写计划覆盖每个副本的每一页（不得漏页） |
| `distinct_len_two` | 若两个副本对同一页的读数不同，则异文表至少列 2 种读法（异文不得被合并抹平） |
| `adjudicateWith_witnessed` | 裁定所采用的读数必来自该页至少一个副本的实际读数（不得臆造文字） |
| `translate_requires_approval` | 未获翻译批准时 `translate` 动作不可放行（中文翻译冻结） |

说明：定理以抽象谓词表达“应然规则”；不替代对实际 PDF 的页／段核对。rev 2 的逐段比较以页级模型为抽象下界，段落覆盖率由 C/F 组机检与独立复算保证。

## 6 假设、依赖与风险

* **假设**：现有 58 个 PDF 与登记哈希一致；A7 新增候选经用户批准后下载／借阅并重算哈希；初版初印见证可通过现有 alt 与新增候选获得；各印次印刷总页数一致仅为书目线索，页界／分页须实测。
* **依赖**：会话模型多模态读图能力；Lean `v4.37.0`；Rust `thorndike-core`（新增 TEI 解析／投影／校验器时须加依赖并过 `cargo deny`；新增工具只落 `thorndike-core/`，不得修改 `sep-core/` 上游副本，ADR-0134；ADR-0141 批准的 `sep-core/` 本地安全补丁及 H3 余项除外）；`markdownlint-cli2`；无本地 OCR／LLM 依赖。
* **风险与缓解**：
  * 底本清晰度分级 → 八卷底本均为初版初印高清（D-13／ADR-0138）；III／VII／VIII 原“低清初印”风险条已失效，A7 仅作增量补充、不构成开工前置；不能辨读处挂起请示，不猜读；
  * 文本层见证的两轨盲区 → 双轨能发现分歧，发现不了“两轨同错”（原件 CMap 错标）；`major` 与数字差异一律回页图，不以见证本为终据（ADR-0150）；
  * 剥离副本损坏页图 → 每副本页图同哈希放行，不一致即禁用并回退原件（ADR-0150）；
  * 八路并发写冲突 → 单树并行下同一时刻只允许一个会话跑 `git add／commit`，门禁只跑本卷域，ledger 与登记面由主会话单点维护（ADR-0147）；
  * 底本可能是本地重包件 → 卷 I／III／V／VII／VIII 五本底本为 2026-12-18／19 本机 PDFKit 重包，`sources.json` 记的 SHA-256 为派生字节而非上游原始下载字节；上游复现须回原始件，已在各卷 `verification.notes` 如实登记（2026-12-23 探测）；
  * 图版权利与仓库体积 → 依 `RIGHTS.md`（作者作品在中国境内公有领域）只裁必要图像区域，manifest 记权利与来源；权利人异议或体积失控时撤图留图注、转 `withheld`，不擅自重绘替代；
  * 复杂表不可尽排 → 一律 Markdown 表，空表头／扁平跨度／单元格折行合并均留台账；嵌套表、表内图、非行列结构者按图版或挂起，不改写、不省略；
  * 符号近形误判 → 码位台账＋二读＋页图放大核对；行星符／炼金符／希腊拉丁近形字不得凭轮廓替换，未编码即 `<g>`／挂起；
  * 重印现代化记号 → 逐条比较语义，纯排印差异记 `typesetting_only`，改变语义者按 `substantive` 裁定；不得整体套用现代化学式或现代数学记号；
  * 表格内页锚被误删／移位 → 页锚随单元格词界内联，`check transcription`／L1 工具校验页锚集合与 `table_model` 的 `page_break` 记录；
  * 定宽块被误读为代码 → 仅公式使用 `text` 围栏，台账记 `render_mode=fixed_width` 与理由；页锚不得置于围栏内；
  * 内容形态工具假绿 → L1 试金石＋F 组独立复算，不以 `content check` 全绿代替会话直读；
  * 初印与 1929 订正二印差异量大 → 全量逐条记录与裁定，不以批量口径替代；
  * 段落切分歧义 → 以原书排版标记为准，边界有疑义的记录 `notes` 并保持原始切分；跨页段落用 `page_span` 可核；
  * 标准误用 → 标准矩阵明确“适用／参照／不适用”，机械校验引用格式，禁止虚假合规声明；
  * 长任务漂移 → 页／段级台账、批次日志、独立复算；规则变化 → 重钉基准并登记。

## 7 作废与重评条件

1. 用户裁定停止全量对照、缩小副本范围或撤回 ADR-0130 文字基准时，本规格相应改版或废止。
2. 后续 `rules/` 对 `en/` 体例、页锚、副本登记、表格口径或标准基线作实质修订，或内容形态规则（§2.3 第 8–14 条、任务书 §1.1 与 `content-forms.md` §1–9）改变导致 `en/` 呈现方式变更时，本规格按新裁定改版。
3. Lean 工具链／核心库变更导致证明不再通过时，应重钉版本或暂停“已机器验证”宣称。
4. 任何机器检查器或对比工具被放宽、绕过或输出与原始证据不符时，相关批次作废重做并记归因。
5. 2026-12-19 规则三次再基线（ADR-0131）与六轴工具复用路线（ADR-0132）、2026-12-20 四次再基线至 SEP-CN `9c61660f9`（ADR-0134）与术语人名库快照（ADR-0135）／流程规格复刻（ADR-0136）及 rev 3 全量复核补遗，均仅同步本规格文本引用与补遗任务，不改变本规格任务定义、权威序与验收，不执行任务；后续规则若改变 `en/` 体例或页锚口径，按第 2 条重评。

## 8 版本记录

| 版本 | 日期 | 说明 | 证据 |
| ---- | ---- | ---- | ---- |
| rev 1 | 2026-12-16 | 立项与 Lean 证明 | `execution-log.md` 2026-12-17 条 |
| rev 2 | 2026-12-18 | 初版初印基准（ADR-0130）、逐段比较、TEI P5＋JSONL、标准矩阵、页锚、A6／A7 | `execution-log.md` 2026-12-18 条 |
| rev 2 文本同步 | 2026-12-19 | 规则三次再基线（ADR-0131／0132）引用同步 | `execution-log.md` 2026-12-19 条 |
| rev 3 | 2026-12-20 | 全量复核补遗（不执行）：同步宪法 v1.1.1 与四次再基线 ADR-0134–0136；补基准钉（2026-12-20）；修正任务书 R-01–R-14→R-01–R-15；新增补遗任务 C0（TEI 工具链）与 E0（000 试点归并）；补台账口径衔接、脚注键口径与边界声明；第二轮复核补标准登记缺口注（F-15）与 A1 状态（F-16）；第三轮记录用户 D-12 全部批准（待批任务转“已批准（待执行）”）与 ADR-0137 标准补登 C93–C100 | `results/2026-12-20-001-full-review.md`、`execution-log.md` 2026-12-20 条 |
| rev 4 | 2026-12-21 | 1219 批次筛查后底本升级：卷 I/II/III/V/VII/VIII 换为初版初印高清扫描，原 6 底本降为对校，新增 11 对校本；有效副本经 ADR-0139／0140 复核最终 8＋49＝57（D-13／ADR-0138；中间口径 60 仅见历史记录） | `results/copy-registry-addendum-2026-12-21.json`、`_sources/audit/screening_1219-2026-12-21.md`、`_sources/audit/baseline_replacement-2026-12-21.md` |
| rev 5 | 2026-12-21 | 落实 D-14（ADR-0143）：每页结构分析＋ALTO 4.4；每页 ≥3 轮独立直读＋自动加轮；多语种／多文字标注（BCP 47＋ISO 15924，原文为主、转写为辅）；TEI P5＋ALTO 4.4＋JSONL 标准存储与比较；新增 B0 工具链前置与 ≥3 页试金石（2026-12-21 完成）；节点 52→53 | `results/2026-12-21-b0-tool-trial.md`、`results/b0-trial/`、`execution-log.md` 2026-12-21 条 |
| rev 6 | 2026-12-21 | 落实 D-15：按用户指示将安全审计与质量整改剩余任务编入 H 组（H1–H6）；同步 ADR-0141／0142 引用、`sep-core` 例外口径与节点 53→59；不执行新任务 | `execution-log.md` 2026-12-21 条、`results/` H 组证据（待生成） |
| rev 7 | 2026-12-22 | 落实 D-16／D-17／D-18：建立全局勘误表（JSONL＋JSON Schema＋生成人读）、修订 D-06 文字基准为“重印／再版默认正确文本”并确立“手滑直改不出注、仅实质性差异或残留错误出注”；新增 I 组（I1/I2）与 J 组（J1–J4，俄语译本 `ru/` 对照与 1:1 段落清单）；卷 IV 底本收口为 8＋50＝58；节点 59→65 | `baseline/errata/`、`ru/`、`baseline/ru-sources.json`、`results/2026-12-22-errata-i1.md`、`results/2026-12-22-ru-fb2-conversion.md`、`results/2026-12-21-vol6-ledger-migration.md`、`execution-log.md` 2026-12-22 条 |
| rev 8 | 2026-12-23 | 落实八路并行：平衡八路 lane 执行覆盖层与写域矩阵（ADR-0147）、新增 K 组 K1–K3（文本层剥离与见证本，ADR-0150）、errata 按卷分片与号段（ADR-0148）、D 组 AI 终裁（ADR-0149）；统一节点计数 65→68、已完成 20；卷 IV 改按印页当量；§1.1 表卷 IV 行与合计 57→58 校正；§6 废止“低清初印 III／VII／VIII”风险条 | `results/2026-12-23-001-parallel-lane-proposal.md`、`results/2026-12-23-001-k-group-textlayer-witness-proposal.md`、`execution-log.md` 2026-12-23 条 |
| rev 9 | 2026-12-23 | 落实 D-19 内容形态适配：新增 R-20–R-26、§2.3 第 8–14 条（表格／图像与媒体／数学公式／化学式与炼金符号／特殊字符／其他特别内容）、`content.jsonl`＋`characters.jsonl`＋`en/assets/manifest.json` 台账、L 组 L1–L4；同步 L1 为 lane 前置、标准筛查结论与 F 组内容形态复算；节点 68→72；不执行任务 | `execution-log.md` 2026-12-23 条、本规格 §2.3 第 8–14 条、任务书 §1.1 与 `content-forms.md` §1–9 |
| rev 10 | 2026-12-24 | 落实 D-20：L1 收口——八卷 6,271 页三路普查未发现 `table`／`figure`／`formula`／`chemical`／`symbol_run`／`music`，逐卷记 `not_applicable`；L1 由 lane 前置门转为已收口；L2–L4 无对象保留；节点 72、已完成 21；不执行新任务 | `results/2026-12-24-l1-content-census.md`、`results/2026-12-24-l1-not-applicable.json`、`execution-log.md` 2026-12-24 条 |
| rev 11 | 2026-12-26 | 落实 D-22：页边与段首齐平的短文字重判为**页边段落小标题（side-head，不是注释）**；`layout.jsonl` 字段 `margin_notes`→`margin_headings`；`spec.md` 段落 kind 增 `side_head`／`margin_note`；`en/` 保持段首加粗 run-in，未来 `zh/` 按段落小标题处理 | `results/2026-12-26-margin-headings-reclassification.md`、`execution-log.md` 2026-12-26 条 |
| rev 12 | 2026-12-30 | 撤销 D-20（D-24），L1 重开、L2–L4 恢复随 B／E／F；V1.2 批 A 按 §7-4 作废重做（21 份记录 R-17 全字段、`rounds check` 21/21、`compare` 7/7 共识）；ADR-0149 三字段落地（§3.4 待裁升级条）；节点 72、已完成 **20**（L1 退回“重开”、J1–J3 改判“部分完成”） | `results/2026-12-30-d20-supersede-l1-reopen.md`、`results/2026-12-30-v12-batch-a-void-and-redo.md`、`results/2026-12-30-j1-j3-status-and-fb2-fix.md` |
| rev 13 | 2026-12-31 | D-06 文档同步：补登 D-21／D-23，ADR-0159 成对 OCR 取代注落到承办与 §2.3 0a，卷四 p.261 表台账落地（`baseline/transcription/vol4/{pages,layout,content,characters}.jsonl`），`check transcription` 增预转写卷告警 `W_TR_LEDGER_PRE_EN` | `baseline/transcription/vol4/`、`results/2026-12-30-d20-supersede-l1-reopen.md`、`results/2026-12-30-vol4-p261-table/` |
| rev 14 | 2026-12-31 | 子代理去上限化与授权口径同步（ADR-0176）：实例数／并发数／波次数不设上限；`lane-phase.json` 为并行期唯一状态源；`batch-log.jsonl` 单一机器事实源、`batch-log.md` 由 `thorndike lane log render` 生成；`check subagent-policy` 门禁并入 repo/all；旧成对条款改为指向 ADR-0159／ADR-0176；不改任务节点 | `lane-phase.json`、`rules/adr/0176-子代理授权总则与去上限化.md`、`results/2026-12-31-subagent-policy-adr-0176.md` |
| rev 14 执行补遗（不升 rev 号） | 2027-01-01 | J1–J3 按 ADR-0170 复绿回填“完成”（节点 72、已完成 20→23）；L1 维持 D-24“重开”、L2–L4 维持随 B／E／F 待执行（不伪标完成）；清理四件套／AGENTS／specs README／lane 计划中 D-20“已收口”与 `not_applicable` 预填残留；合并行断词 40 对（已作废旧批）按 ADR-0169 销案并重生成 `rounds-compare.jsonl`；已批裁定勘误清单 7 条另行核准落地（见 2027-01-01 核准报告）；R-26 与 `plan.md` §2.7 放行门口径冲突登记待裁；随后原始性核查查明 V1.2“7/7 共识”系改写 `raw/` 158 行并统一盖写 `session_id`／时间后所得（`raw/` 原生 0/7），已更正表述为“归一后一致、待用户按 R-17 裁定，不得标 `ok`”（ADR-0186） | `results/2026-12-30-j1-j3-status-and-fb2-fix.md`、`results/2027-01-01-backfill-and-hyphen-closure.md`、`results/2026-12-30-approved-rulings-errata-list.md`、`execution-log.md` 2027-01-01 条 |
| rev 15 | 2027-01-02 | 落实 D-25（用户“批准所有建议”，ADR-0187～0189）：① 放行门口径统一——卷级 lane 唯以 K2 全绿为门，L1 契约／Schema／工具前置已就位，真实页试金石随 lane 首遇内容形态页补做，补做前内容形态页 `content_status` 不得标 `ok`、不得入 E（ADR-0187；同步 R-26、B 组依赖、`tasks.md`、`plan.md`、本规格 §1.4）；② V1.2 批 A `scan 60–66` 七页归一后工作读数经用户按 R-17 裁定批准（ADR-0188，独立裁定清单 `results/001-lane-V1.2/2027-01-02-batch-a-user-adjudication.json`）；③ 新增 `thorndike rounds markdown` 导出并生成 21 份逐轮 Markdown 草稿（ADR-0189）；④ T-4 隔离脚本 30 天保留期不豁免；节点 72、已完成 23 不变 | `rules/adr/0187-L1内容形态门随lane首遇补做与R-26放行门口径统一.md`、`rules/adr/0188-V1.2批A七页按R-17用户裁定批准.md`、`rules/adr/0189-rounds-markdown逐轮导出与md-draft落地.md`、`results/2027-01-01-backfill-and-hyphen-closure.md`、`execution-log.md` 2027-01-02 条 |
