# 001 — 多版本直读转写与 `en/` 学术底本建立

* 编号：`specs/001-critical-en-base-text`；立项日期：2026-12-16
* **状态**：rev 1 立项（本轮只交付任务书、本规格与 `plan.md`／`tasks.md`／`execution-log.md` 四件套，及 Lean 4 形式化证明；**不执行**逐页转写与 `en/` 写入）
* 承办：主会话（`rules/06-governance.md` ADR-0034 主代理单干）
* 上位：`.specify/memory/constitution.md`、`rules/00-book-project.md`、`rules/02-style.md`、`rules/04-translation-workflow.md`、`rules/07-academic-norms.md`、`rules/08-intent-first.md`、`rules/09-process-standard.md`、`baseline/sources.json`
* 任务正文：`ren-wu-shu-001.md`；执行顺序与回退：`plan.md`；任务清单：`tasks.md`；执行记录：`execution-log.md`
* 用语（GB/T 1.1-2020）：**应**＝要求，**宜**＝推荐，**可**＝允许

## 0 方向声明（`rules/08-intent-first.md` §1）

### 0.1 用户指令（2026-12-16）

> “我的要求是 OCR 所有版本，进行原文比较，先建立纯洁干净，符合学术要求的 en 底本 markdown（必须 markdownlint 通过，严格的逐条判断适配），中文翻译工作除非批准，一律禁止。不计成本代价。以上建立任务书 001 及其 specs 四件套，进行 lean 证明，但是不执行完全版本的具体任务。禁止任何本地大模型行为作为铁律，禁止使用本机资源进行 OCR，一律使用会话模型直通，禁止下载离线模型。适配 sep cn 项目既有所有有关任务书规则等等。”

### 0.2 本轮逐项裁定（用户答复）

| 编号 | 问题 | 用户裁定 |
| ---- | ---- | -------- |
| D-01 | “lean 证明”所指 | **Lean 4 形式化证明**：把任务书流程不变量与裁定规则写成 Lean 4 定理并机器验证；不证明原书内容或史实 |
| D-02 | “OCR 所有版本”范围 | **全部有效扫描本**：8 个登记底本＋`_sources/alt/` 35 个副本，共 **43 个 PDF**；ABBYY 5 个与 calibre 电子书不纳入 |
| D-03 | 异文裁定准则 | **底本为准，逐条裁定**：卷 I–II 以 1929 订正二印、卷 III–VIII 以初版初印为文字基准；其他印次/扫描为异文见证；每处异文登记并依证据裁定，不得静默改字 |
| D-04 | 本轮交付边界 | **只交立项包＋Lean 证明**：不做任何页面实际转写，不改 `en/`、`baseline/transcription/`、`baseline/sources.json` |

既有约束（`rules/00-book-project.md`）：中文翻译除非用户明确批准一律禁止；PDF 不入 Git；不得修改 `C:\Users\ykla\Documents\SEP-CN`；不得使用既有 OCR 或转录文本作底稿。

### 0.3 目标

| 编号 | 目标 |
| ---- | ---- |
| G-01 | 对 43 个有效扫描本，全部由**会话模型直接读取扫描页图**逐页转写；每一步留有页级台账与证据 |
| G-02 | 以印刷页为单元做跨版本原文比较，产出全量异文台账；每处差异逐条定性、逐条裁定，不得以多数票、抽样或批量替换代替 |
| G-03 | 依裁定后的权威读法装配**纯洁、干净、学术可引**的 `en/` Markdown 底本，并使之通过既有 `markdownlint` 规则面与结构门禁 |
| G-04 | 把任务书的流程不变量与裁定规则形式化为 Lean 4 模型并给出机器可验证明（本轮完成） |
| G-05 | 全部产物可追溯到扫描页、副本哈希、裁定依据与会话批次；不掺入 `zh/` 中文翻译内容 |

### 0.4 非目标

* 不做中文翻译、不写 `zh/`（除非用户另行明确批准）。
* 不下载或调用任何本地离线 LLM 模型；不用本机 OCR 引擎（Tesseract、PaddleOCR、ABBYY 等）、不以 PDF 内嵌文本层或任何既有 OCR/TXT 作底稿或裁定依据。
* 不纳 `_sources/reference/abbyy/` 的 5 个 ABBYY PDF 与 calibre 电子书作转写或对照对象。
* 不改 `baseline/sources.json`、`baseline/transcription/` 已有台账与 `en/` 既有文件（本轮；后续批次执行须另行批准）。
* Lean 证明不涉及原书内容正确性、OCR 准确率统计或历史学命题；只是任务书流程规则的机器检查。

**既有改动归属（2026-12-18 补注）**：提交 `7d9f52b`（2026-12-17 17:34 CST）同时收纳两类产物：①本任务书 A1–A3 的 `specs/001-critical-en-base-text/` 文件与 Lean 证明；②`baseline/README.md`、`baseline/sources.json`、`baseline/transcription/vol1/{pages,layout}.jsonl`、`en/Volume_I_The_First_Thirteen_Centuries_of_Our_Era/01_Introduction.md`（印刷页 8–11 转写）与 `zh/.../01_Introduction.md`（回退为 H1 骨架）。后者属 000 启动工程的翻译暂停回退、页级／版式台账与底本版次修复（见 `specs/000-book-project-bootstrap/execution-log.md` §6–§7、`specs/000-book-project-bootstrap/results/2026-12-17-full-review.md` F-09，后由 ADR-0127 第 7 条确认），**不属**本任务书 D-04 的“本轮交付边界”。证据：`git show --stat 7d9f52b` 及上述日志。

### 0.5 整体验收判据（任务书全量执行完成时）

| 判据 | 二值条件 |
| ---- | -------- |
| 版本覆盖 | 43 个有效扫描本全部逐页转写，副本覆盖率 100%，每本每页有 `ok`/`unclear`/`missing` 状态记录；与副本清单可对账 |
| 对照完备 | 每卷每印刷页均有跨副本读数矩阵；所有差异逐条定性，未定性差异为 0 |
| 裁定完备 | 所有实质异文有裁定记录与证据；未裁定的 `unresolved` 为 0，或全部经用户逐条批准留档 |
| en 纯洁 | `en/` 仅含原文转写与规定标记；无中文、无译注、无 OCR 噪声；markdownlint 只读通过；`thorndike check repo` 通过 |
| 禁译守住 | `git diff -- zh/` 为空（除用户批准外） |
| Lean | `specs/001-critical-en-base-text/bin/lean/Thorndike001.lean` 在钉定版本 Lean 4 上编译通过且无 `sorry`；记录在 `results/lean-check.txt` |
| 证据链 | 阶段产物、计数、哈希、命令与会话批次可复核；独立复算一致 |

## 1 版本集合与权威基准

### 1.1 有效扫描本清单（基准钉）

有效副本共 43 个：`baseline/sources.json` 登记的 8 个底本，加上 `_sources/alt/manifest.json`（同目录 `manifest.csv` 为导出版）的 35 个副本；入库事实源为 `baseline/alt-sources.json`（由 `manifest.json` 机械转装，`check sources` 机检）。副本清单与 SHA-256 以该登记为准，本规格不复制全部哈希；执行前以 `git rev-parse HEAD` 与相关清单哈希钉定基线。

**基准钉（2026-12-18 核对时刻）**：`HEAD`＝`7d9f52b91b2a1278e31e02c370dec00f345dfba4`；`baseline/sources.json` SHA-256＝`41ab08a82fec10f3b958c1b5ab8f1b211068ab6b56c6b4be900b7c185c23efbd`；`baseline/alt-sources.json` SHA-256＝`ee672b91d9723a3349d24d761d0b1fc559f0a7a689dc2bfb008d9a1f56a88259`；`_sources/alt/manifest.json` SHA-256＝`63ace34de87d9d31ddc3869f907564ce0a12f7ec471e5150fd46bd833aeb7795`；`_sources/alt/manifest.csv` SHA-256＝`8716b5f13e16b04261d7736f8affb4a78e8e2b737991df745d9936496d1dee30`。由于工作树含未提交的规则与文档改动，且 `baseline/alt-sources.json` 可能有并发编辑，**开工前必须重新钉定** HEAD 与上述清单哈希，并以重新钉定值为准；本钉只证明 2026-12-18 文档核对时的对应关系。

| 卷 | 底本 | `alt/` 副本数 | 有效合计 | 文字基准（D-03） |
| -- | ---- | ------------: | -------: | ---------------- |
| I | `_sources/vol1_1929_dli.pdf` | 6 | 7 | 1929 Macmillan 订正第二印 |
| II | `_sources/vol2_1929_arlima.pdf` | 7 | 8 | 1929 Macmillan 订正第二印 |
| III | `_sources/vol3_ignca_38120.pdf` | 3 | 4 | 1934 初版初印（底本扫描为 1960 第三印；须以初印读法为准） |
| IV | `_sources/vol4_dli.pdf` | 3 | 4 | 1934 初版初印（底本扫描为 1960 第三印） |
| V | `_sources/vol5_dli.pdf` | 3 | 4 | 1941 初版初印（底本扫描为 1959 第三印） |
| VI | `_sources/vol6_arlima.pdf` | 5 | 6 | 1941 初版初印 |
| VII | `_sources/vol7_ignca_38124.pdf` | 5 | 6 | 1958 初版初印 |
| VIII | `_sources/vol8_ignca_38125.pdf` | 3 | 4 | 1958 初版初印 |
| 合计 | 8 | 35 | **43** | — |

排除项：`_sources/reference/abbyy/` 5 个 PDF（仅参考，不转写、不参与异文裁定）；`_sources/witnesses/` 的 PG 文本、IA `_djvu.txt`、calibre 电子书（第二见证本，不作底稿；仅在正本完成后可作事后抽核线索）。

### 1.2 权威序与读法

1. **文字裁定权威**：卷 I–II 为 1929 订正第二印；卷 III–VIII 为初版初印。后印次的更动只有在具备明确证据（版权页/勘误页声明、明显更正误植且上下文可证）时才被采为裁定读法；否则一律以基准版读法入 `en/`，后印异说登记为被拒异文。
2. **清晰度不改变权威**：当某卷初印扫描清晰度低而后印扫描较清时，可用较清副本辅助**辨字**，但文字须回溯初印见证确认；初印与辅助本冲突而无法判定时，记 `unresolved` 并提交用户逐条裁定。不得以“清晰”替换权威。
3. **扫描伪影不是文字异文**：污损、透印、裁切、扫描扭曲、斑点、章印遮挡等只登记为扫描状况；不得据此改字。
4. **不作多数票**：任何裁定不得以“超过半数副本作某读法”为理由；仅依版本权威与证据。

## 2 转写规则（会话模型直读）

### 2.1 铁律（详见任务书 §1）

* **R-01**：一切辨读、转写、对照、裁定由当前会话模型（多模态直读页图）完成。禁止任何本地 LLM/离线模型/模型权重下载；禁止在本机运行 OCR 或调用既有 OCR 结果（含 PDF 文本层）作底稿、提示或裁定依据。
* **R-02**：本机仅可做非 OCR 的机械操作：哈希、页数读取、PDF 页渲染为图像、字节/行级 diff 统计、清单生成；不得让本机算法对文字作识别或补全。
* **R-03**：`zh/` 冻结；除用户明确批准，禁止任何翻译行为。
* **R-04**：所有副本一律转写，不得先筛“最清晰的一本”再跳过其他 42 本；不得以已有部分转写（卷 I 已有 11 页试点）替代全量。
* **R-05**：逐条裁定；原读法与裁定依据必须留痕；不得静默改字或机械批量替换。

### 2.2 副本标识与中间产物布局

* 副本标识 `copy_id`＝PDF 文件名去扩展名（如 `vol1_1929_dli`、`vol2_1923_princeton`），在 43 本内应唯一。
* 逐副本中间产物（**不入 Git**）：`_sources/critical/ocr/<copy_id>/pages.md`（或页级 JSONL）与 `pages.jsonl`、`align.json`、批次日志。文件格式须使每页可定位到扫描页序、印刷页标签（或 `scan.N`）与原文文本。
* 逐副本转写以页为单位；页级记录字段沿用 `baseline/README.md` 的 `pages.jsonl` 约定，增加 `copy_id`。扫描页序从 1 起；印刷页标签按原书实际标签（阿拉伯数字、罗马数字；无标签页用 `scan.N`）。
* 页图由 PDF 按原生分辨率渲染后直接交会话模型读取；**不得**开启或读取 PDF 文本层来辅助辨识。渲染参数（DPI/矩阵）与来源页索引记入批次日志。

### 2.3 逐页转写内容范围

1. **全部书页**：从扫描第 1 页到末页逐页处理，包括前置页、章首、正文、脚注、边注、图表、图版说明、附录、书目、索引与排印空白页。空白页记 `status: blank` 或 `missing`（按实际区分），不得跳过不计。
2. **原文存真**：保留原书拼写、大小写、标点（含弯引号、长 s、合字展开与否的原始字形判定）、连字符、变音符号、希腊文、拉丁文、希伯来文等；原书误植照录并登记，不得静默改正。
3. **页边短注**：按 `rules/00-book-project.md` §2.3 转写为对应段首加粗短句；同时在逐副本页记录保留边注侧别与原折行，供 `layout.jsonl` 使用。
4. **脚注**：保留编号、正文位置与脚注文本；键名沿用 `fn<印刷页>-<序号>`；跨栏/跨页按项目版式台账规则记录。
5. **表格与图版**：表格转写为 Markdown 表（结构保真，不重排语义）；图版按原位置登记占位与图注，裁图另存 `en/assets/<volume>/` 时记录来源页与裁切框。
6. **不可辨处**：记 `[unclear]`（完全不可辨）或 `[?]`（存疑读法），并在页级记录中注明位置与替代候选；不得猜补。这样的标记在最终 `en/` 中应为 0（除非用户批准逐条保留）。
7. **非原书页面元素**：图书馆藏书票、章印、铅笔批注、扫描批次条码等不进入原文正文；只在页级记录 `notes` 中说明其对文字的遮挡。

### 2.4 正本 `en/` 的“纯洁干净”定义

1. 文件只含：英文原文转写（含标题、正文、脚注定义、表格、图注、必要图版链接）、规定标记（`<!-- p.N -->` / `<!-- p.xii -->` / `<!-- scan.N -->`、`[^fn…]` 标记与定义、星号强调/加粗边注），以及经裁定的原文读法。
2. 不含：任何中文、译者注、解释性按语、OCR 输出残片、页码猜测、未登记的 `[unclear]`／`[?]`、HTML 标签（除页锚注释）、隐藏文本、未裁定的异文。
3. 版式与命名遵守 `rules/00-book-project.md` §3：卷文件夹固定英文名；章文件 `NN_English_Title.md`；每文件仅一个 H1；英文 H1 为章题/卷题。
4. 必须通过仓库既有 `.markdownlint-cli2.jsonc` 规则面（只读方式运行，不得对 `en/` 跑 `--fix`，不得为 `en/` 关闭或放宽规则）；同时通过 `thorndike check repo`（含 `pages`／`transcription` 与文档体积门禁）。
5. 原书页界注释按 `rules/00-book-project.md` §2.4 精确放置；页级日志与 `baseline/transcription/<volume>/pages.jsonl`、`layout.jsonl` 对齐。
6. 若某处在全部 43 本中均不可辨，必须先提交用户；获准后才可在正本保留标记并同步登记 `baseline/errata/`。

## 3 版本比较与逐条裁定

### 3.1 对照单元与对齐

* 以“卷＋印刷页标签”为对照单元；每副本建立 `scan_page → printed_page` 对齐表（`align.json`），覆盖全卷；前置页与插页按标签或缺省 `scan.N` 对齐。
* 每页对照前先确认各副本该页存在且未重扫；缺页、重页、错装、倒页登记为版本状态异常，不参与文字多数计算。
* 同一印刷页的 43 本相应页读数构成该页读数集合；副本属于不同印次的版式差异（行长、断字、换页位置、页眉、签名标记）归“版式差异”；字词、标点、数字、名称、注释文字的差异归“文字差异”。

### 3.2 差异分类与裁定记录

每条差异（或每组同源差异）应有且仅有一条裁定记录，字段至少：

| 字段 | 说明 |
| ---- | ---- |
| `variant_id` | `v<卷>-p<印刷页>-<序号>` |
| `volume` / `printed_page` | 卷与印刷页标签 |
| `readings` | 各副本读数及 `copy_id` 列表（相同读数合并并列出全部来源副本） |
| `kind` | `wording`／`punctuation`／`numeral`／`name`／`footnote`／`table`／`typesetting_only`／`scan_artifact` |
| `verdict` | `author_revision`／`printing_correction`／`original_misprint`／`later_misprint`／`scan_artifact`／`unresolved` |
| `authority_basis` | 依据的权威序与证据（页图位置、版权页/勘误页、上下文） |
| `chosen_reading` | 入 `en/` 的读法（`unresolved` 时必须为空并挂起） |
| `status` | `decided`／`escalated`／`withdrawn` |
| `evidence` | 引用页图路径、会话批次号与时间、人工/会话判词摘要 |

* 记录落点：`baseline/witnesses/<volume>/variants.jsonl`（机器可读）与 `baseline/witnesses/<volume>/summary.md`（人读摘要）；原书自身疑点另入 `baseline/errata/`。
* `typesetting_only` 与 `scan_artifact` 必须给出判定规则与计数，不得吞掉未检查的差异；每页的原始差异总数与已分类数应可对账。
* **逐条原则**：不得以“全部采用后印本”或“全部采用底本”的批量口径一次覆盖；每条记录须有独立证据；同一成因可成组登记，但组内逐页列出。
* 若权威本自身有明显排印错误（如字母倒置、缺行），按 `original_misprint` 登记：可采纳有证据的他本更正读法入 `en/`，同时在 `baseline/errata/` 记录原底本读法与更正依据；无充分证据则 `unresolved` 提交用户。

### 3.3 待用户逐条裁定事项

* `unresolved` 条目：由会话按页列出候选读法、各副本证据与建议，逐条提交用户裁定；未裁定前不得写入正本 `en/`。
* 卷 III、VII、VIII 低清扫描（约 100–150 dpi）若造成无法判读，应等待用户通过 IA 借阅/HathiTrust 取得高清页图后补读；不得以低清猜读充数。
* 书末索引、书目是否作为正本 `en/` 的交付章节（逐副本转写与对照仍全量进行）待用户裁定；本任务书先按全页转写与对照设计。

## 4 `en/` 装配与门禁

1. 装配输入仅为已裁定 `decided` 的页读法与结构记录；任何 `unresolved` 页不得进入交付正本。
2. 按 `rules/00-book-project.md` §3 的卷文件夹与章文件切分；每章起始页锚点在该页首行之前，其余页锚点按原文词间断点放置。
3. 脚注定义置于章末（沿用现有 `en/` 体例），脚注键与正文标记一一配对；边注加粗短句与 `layout.jsonl` 一致。
4. 机检门（全部必须绿）：
   * `bunx markdownlint-cli2 --config .markdownlint-cli2.jsonc --no-globs "en/**/*.md"` 只读通过（不得用 `--fix` 改写 `en/`）；
   * `cargo run --locked --release -- check repo`（`summary`／`quotes`／`doc-size`／`junk`／`pages`／`transcription`）；
   * 自定义只读统计：页数守恒、锚点/脚注配对数、未裁定标记数为 0；统计脚本与输出入 `specs/001-critical-en-base-text/results/`（若需工具化，另行立任务，不在本轮写代码）。
5. 本轮不改 `en/`；既有卷 I 试点 11 页与骨架文件在正式批次中按新底本流程重做或核对后替换（须批准）。

## 5 Lean 4 形式化证明（本轮交付）

### 5.1 目的与边界

* 证明对象是**任务书流程的抽象模型**，不是原书文本内容，不是 OCR 准确率，也不是历史学命题；模型无法证明原书史实。
* 模型以 Lean 4 核心库（`Init`）书写，不依赖 Mathlib；工具链钉为 Lean `v4.37.0`；证明不得含 `sorry`／`admit`。
* 源码：`specs/001-critical-en-base-text/bin/lean/Thorndike001.lean`；编译记录：`specs/001-critical-en-base-text/results/lean-check.txt`。

### 5.2 模型与必证定理

模型元素：`Copy`（副本：`cid`、`vol`、`pages`、`isBaseline`）、`Reading`（副本对某页的读数）、`Verdict`（裁定类型）、`Action`（流程动作）、`DistinctTexts`（一页的异文读数集合）。必证定理（名称与 Lean 源码一致）：

| 定理 | 含义（对应任务书规则） |
| ---- | ---------------------- |
| `existsUnique_of_length_one`／`baseline_unique` | 每卷筛出的底本列表恰为 1 项时，存在唯一底本（一卷一底本） |
| `plan_covers` | 比较计划包含副本全集中的每个副本（不得漏本） |
| `allPages_covers` | 全量转写计划覆盖每个副本的每一页（不得漏页） |
| `distinct_len_two` | 若两个副本对同一页的读数不同，则异文表至少列 2 种读法（异文不得被合并抹平） |
| `adjudicateWith_witnessed` | 裁定所采用的读数必来自该页至少一个副本的实际读数（不得臆造文字） |
| `translate_requires_approval` | 未获翻译批准时 `translate` 动作不可放行（中文翻译冻结） |

说明：定理以抽象谓词表达“应然规则”；它们不代替对实际 43 本 PDF 的页级人工核对，也不构成对原书文本的证明。

## 6 假设、依赖与风险

* **假设**：`_sources/` 中 43 个 PDF 与既有清单哈希一致；本次不重复下载。分辨率不足的卷 III/VII/VIII 仍需用户提供高清页图；这是执行风险，不改变本规格的验收标准。
* **依赖**：会话模型的多模态读图能力；Lean 4.37.0 工具链；`markdownlint-cli2` 与 `thorndike` CLI；无本地 OCR/LLM 依赖。
* **风险与缓解**：低清页→用他本辅证/待高清；版本分歧→逐条裁定并升级用户；长任务漂移→页级台账与批次审计；工具或规则冲突→以 `rules/00-book-project.md` 与用户裁定为先。

## 7 作废与重评条件

1. 用户裁定停止全量 43 本对照、或改为仅单本转写时，本规格相应缩范围或废止。
2. 若后续规则（`rules/`）对 `en/` 体例或底本政策作实质修订，本规格应按新裁定改版。
3. Lean 工具链/核心库变更导致证明不再通过时，应重钉版本或在重评前不宣称“已机器验证”。
