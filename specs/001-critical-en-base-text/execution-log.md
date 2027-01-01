# 001 执行记录（`execution-log.md`）

* 规格：`specs/001-critical-en-base-text`；正本：`ren-wu-shu-001.md`
* 记录规则：只追加；每次记录日期、动作、输出、证据与未决项。

## 2026-12-17 01:05 CST（阶段 0：立项包与 Lean 证明）

### 输入与裁定

* 用户指令（2026-12-16）：OCR 所有版本、比较原文，建立纯洁干净且符合学术要求的 `en/` 底本 Markdown；markdownlint 必须通过；中文翻译除非批准一律禁止；不计成本；建立任务书 001 及 specs 四件套并作 Lean 证明，但不执行具体转写任务；禁止本地大模型、禁止本机资源 OCR、只用会话模型直通、禁止下载离线模型。
* 用户逐项答复：D-01 选 **Lean 4 形式化证明**；D-02 选 **全部有效扫描本（8 底本＋35 alt＝43）**；D-03 选 **底本为准、逐条裁定**；D-04 选 **只交立项包＋Lean 证明**。裁定登记见 `spec.md` §0.2。
* 追加线索：用户提示 Lean 已在 SEP-CN 项目有下载。经查，SEP-CN 侧仅有不完整/损坏的试验件（`Temp/lean-trial-065` 的 bin 为空；`C:/迅雷下载/lean-4.36.0-windows.tar.zst.xltd` 的 zstd 流在约 1 MB 处即报损坏），不可用于机器验证；故按 `lean-toolchain` 钉定版本自 GitHub Release 取得官方 `v4.37.0` 工具链，仅解压至 `_sources/toolchains/lean-4.37.0-windows/`（gitignored），未改动 SEP-CN 任何文件。

### 产出文件（新增，均在 `specs/001-critical-en-base-text/`）

| 文件 | 行数 | SHA-256（写入时） |
| ---- | ---: | ----------------- |
| `spec.md` | 199 | `f4fab83125b26fcca223180997f46783d03e987e0a5306c4a2528d68aa8132fc` |
| `ren-wu-shu-001.md` | 170 | `1ab412319143723b30d751604194e5170972c1ae89c6d5fcd423835d3d9ed97e` |
| `plan.md` | 49 | `3f9a1fdcfd135b84169b5ebf4d5348a24a43e1d5f20e09dfebbcd0bfe8161723` |
| `tasks.md` | 63 | `aec2a3f8475bbf8a36deb711b40ba5400caa94cb84d1b942054cb077b1cc106d` |
| `bin/lean/Thorndike001.lean` | — | `8d73cd0af72a6bc593507d7ae057dca777998c237de010b28fc078153abf78d8` |
| `bin/lean/lean-toolchain` | 1 | `32041a819f6cae66777e74d0192fe085aca70cf6933c88130ce8a5a15166341e` |
| `results/lean-check.txt` | — | 编译输出存档 |
| `results/a3-checks.txt` | — | 机检输出存档 |

### 基准钉

* `HEAD`：`ae0eb76f822baf8637e3e1efe6245093d7e542d3`（项目仓库；未提交本轮新增文件）
* `baseline/sources.json` SHA-256：`a64def1b6231b1f80001029c8252fce6ddea9a899611cf6cc8a72537e15002c5`
* `_sources/alt/manifest.csv` SHA-256：`8716b5f13e16b04261d7736f8affb4a78e8e2b737991df745d9936496d1dee30`
* `.markdownlint-cli2.jsonc` SHA-256：`748b1c4f690b9cfca22fa13462a22f1a94bd462133a61fa705715f6a61f55790`

### Lean 4 机器验证

* 工具链：Lean `v4.37.0`（`x86_64-w64-windows-gnu`，commit `8ace68f13a4e75a6379035dc8cb6366221ca8c1d`，Release），路径 `_sources/toolchains/lean-4.37.0-windows/bin/lean.exe`。
* 命令：`lean Thorndike001.lean`（cwd：`specs/001-critical-en-base-text/bin/lean`）。
* 结果：退出码 0，无 error／warning；7 条 `#print axioms` 均不含 `sorryAx`（仅 `propext`、`Classical.choice`、`Quot.sound`）。输出见 `results/lean-check.txt`。
* 依赖：仅核心库 `Init`；无 Mathlib、无 lake 外部依赖、无本地 LLM/OCR。

### 机检（阶段 0 新增文档）

* `thorndike check doc-size`：`ok`，退出码 0。
* markdownlint（只读规则面，新增 `specs/001-critical-en-base-text/*.md`）：0 issue（见 `results/a3-checks.txt`）。
* `thorndike check repo`：仅 1 项 `E_JUNK`——根目录未登记条目 `.workbuddy`（本会话记忆目录）。`rules/layout.json` 已把 `.workbuddy` 登记为 untracked runtime 目录，但 `thorndike-core/src/checks/junk.rs` 的 `ALLOWED_ROOT` 未收录、`.gitignore` 未忽略。该问题属仓库治理/工具不一致，本轮未获权改代码、规则或 `.gitignore`，未处理；与 `specs/001` 新增文件无关，待治理会话修复。

### 未做与未决

* 未执行任何页面的读图转写、未写 `en/`、`zh/`、`baseline/sources.json`、`baseline/transcription/`；未调用本地 OCR 或本地/离线模型；未下载模型权重；未改动 SEP-CN。
* 阶段 1 及以后（A4 副本基线登记、试金石、B–G 组）状态为待用户批准；`tasks.md` 已记。
* 卷 III、VII、VIII 低清页图（约 100–150 dpi）仍需用户提供高清借阅/全览页图后终转写；该事项不阻塞阶段 0。

## 2026-12-17 01:09 CST（阶段 0 补记：状态回填与机检落盘）

* `tasks.md` 回填 A2／A3 完成状态后最终 SHA-256：`fa331b8c601b4dd46993044eeb9638b183f234f6671efd9a8add1220284403a2`（此前表中“写入时”哈希为回填前版本）。
* `results/lean-check.txt` SHA-256：`3650f4496cb0edec6d4b7d88ee418b86206c260c62720b6841dbd24bafa8c1dd`。
* `results/a3-checks.txt` SHA-256：`291729aa937c86b4f4c9970c26a227acab5a3b45b4ada5a1d31d215396b120b8`。
* markdownlint 对 `specs/001-critical-en-base-text/*.md` 共 5 文件复核 0 issue；`check doc-size` ok；`check repo` 仍仅因 `.workbuddy` 的 `E_JUNK` 失败（见上条未决项）。

## 2026-12-18（状态对齐与基准钉更新；不重写旧记录）

* **A3 复绿**：上文 2026-12-17 所记 `.workbuddy` 的 `E_JUNK` 已由 ADR-0127 第 3–4 条修复；2026-12-18 复测 `cargo run --locked --release -- check repo` 输出 `ok`（exit 0）。`results/a3-checks.txt` 保留当时的红记录，不改写。
* **A4 仍未执行**：43 行副本基线登记未获开工批准，`results/copy-registry.json` 尚未生成；本任务书 A 组不因此视为全完成。
* **G1 已执行**：卷 II 版权页注记、卷 III–V 后印次（1960 第三印／1959 第三印）、卷 VI–VIII 初印状态已随 000 全量复核（ADR-0127 第 7 条）写入 `baseline/sources.json`；提交 `7d9f52b` 收纳该批底本元数据与台账改动；`baseline/alt-sources.json` 的 35 本对校本登记在更早的提交 `3ab2689`，并经 ADR-0127 第 7 条确认纳入 43 本口径。G2 部分完成：核验表已接入 `baseline/README.md` 与 000 复核报告，001 最终报告（F5）尚未建立。
* **`7d9f52b` 归属**：该提交同时含本任务书 A1–A3 文件与 000 工程的 `baseline/`、`en/`、`zh/` 改动；后者属 000 的翻译暂停回退、页级／版式台账与底本版次修复，不是本任务书 D-04 的交付。证据：`git show --stat 7d9f52b`、`specs/000-book-project-bootstrap/execution-log.md` §6–§7、`specs/000-book-project-bootstrap/results/2026-12-17-full-review.md` F-09。
* **基准钉（2026-12-18 核对时刻）**：`HEAD`＝`7d9f52b91b2a1278e31e02c370dec00f345dfba4`；`baseline/sources.json` SHA-256＝`41ab08a82fec10f3b958c1b5ab8f1b211068ab6b56c6b4be900b7c185c23efbd`；`baseline/alt-sources.json` SHA-256＝`ee672b91d9723a3349d24d761d0b1fc559f0a7a689dc2bfb008d9a1f56a88259`；`_sources/alt/manifest.json` SHA-256＝`63ace34de87d9d31ddc3869f907564ce0a12f7ec471e5150fd46bd833aeb7795`；`_sources/alt/manifest.csv` SHA-256＝`8716b5f13e16b04261d7736f8affb4a78e8e2b737991df745d9936496d1dee30`。工作树有未提交规则／文档改动且 `baseline/alt-sources.json` 可能有并发编辑，**开工前须重新钉定**并以新值为准。
* **未做**：未执行任何页图转写，未写 `en/`、`zh/`、`baseline/transcription/`；未提交、未推送。

## 2026-12-18（A4 副本基线登记补遗；不改写上文）

* **A4 已执行**：按“复核，补遗”指令生成 `results/copy-registry.json`（43 行），来源为 `baseline/sources.json`（8 底本）＋`baseline/alt-sources.json`（35 对校本）。上文“A4 仍未执行”为补遗前状态，保留为历史。
* **对账结果**：43 行；`copy_id` 唯一 43；`sha256` 唯一 43；分卷 7／8／4／4／4／6／6／4；43 个路径全部存在；`thorndike check sources` 返回 `checked=8`、`verified=8`、`alt_files=35`、`alt_checked=35`、`total=43`；`pdf_pages_verified=false`（`pdf_pages` 字段只作登记，实际页树由 2026-12-16 外部审计另核）。
* **证据**：`results/copy-registry.json` SHA-256＝`aea189ffb657abec0e6a5402a3a990b362b2b2879e1830852f6c1b0a2d2ed6c8`；核验记录 `results/2026-12-18-a4-check.txt`。
* **边界**：本补遗未读页图、未 OCR、未改 `en/`、`zh/`、`baseline/transcription/`；3 页试金石仍待批准，阶段 1 未整段完成。

## 2026-12-18（阶段 1 三页试金石：完成）

* **刷新**：HEAD `3d72e4b2aed2abaa6b1d291441d4da945139074c`；`check repo` 与 `check sources` 均 exit 0（43 本口径）。
* **试金石**：卷 I `vol1_1929_dli` 扫描页 58（印刷页 12；边注两条、双栏脚注 1–6）；卷 III `vol3_ignca_38120` 扫描页 34（印刷页 5；低清、单栏脚注原书编号 7）；卷 VIII `vol8_ignca_38125` 扫描页 16（印刷页 5；低清、双栏脚注原书编号 3–6）。页图由 PyMuPDF 渲染为 PNG（非 OCR），文字由当前会话模型直读转写。
* **产物**：`_sources/critical/ocr/{vol1_1929_dli,vol3_ignca_38120,vol8_ignca_38125}/` 下 `pages.md`、`pages.jsonl`、`layout.jsonl`（不入 Git）；报告 `results/2026-12-18-trial-stones.md`（SHA-256 `4614357c58cf8940b1a1c46b13a4e3209cd7386dc68f8f914484549b1008d359`）。
* **机检**：临时根 `cargo run --locked --release -- --root state/trial-root check transcription` → `ok`；三页预览 markdownlint → 0 issue。
* **发现**：① 卷 III／VIII 页眉为两段式（左题名、右页码），现行 `running_head` 三段 schema 不能表达，暂记 null 并在 notes 写明；建议后续扩展 schema 并补单测（不阻塞）。② 卷 III／VIII 脚注按章连续编号，页 5 原书编号为 7／3–6，项目键采用 `fn5-7`、`fn5-3`…`fn5-6`，保留原编号。③ 三页均存在跨页断句/断词（卷 III 页末 `hu-`），已按原样记录。
* **未做**：未写 `en/`、`zh/`、`baseline/transcription/`；未改动 A4 `copy-registry.json`；未调用本地 OCR/LLM；未改 SEP-CN。
* **下一步**：B 组按 `plan.md` 顺序自卷 VI 起逐本全页转写；低清不可辨页与 `unresolved` 异文停并请示。

## 2026-12-18（B6 首批：卷 VI 底本扫描页 1–12）

* **对象**：`vol6_arlima`（796 PDF 页；SHA-256 `eee87…`）；完成扫描页 1–12 的页图直读、页级台账与版式台账（`_sources/critical/ocr/vol6_arlima/`，不入 Git）。
* **内容**：页 1–6、8 为封面/藏书票/空白叶（`blank`）；页 7 丛书页（i）、页 8 空白（ii）、页 9 书名页（iii）、页 10 版权页（iv）、页 11 CONTENTS（v）、页 12 CONTENTS 续页（vi）。页 7–10 原书未印页号，i–iv 按前置页序列推定；页 11–12 页眉直接可见 v/vi。
* **工程**：`transcription.rs` 扩展支持 `blank` 状态、可选段 `running_head`（两段式页眉）与 `<!-- scan.N -->` 页锚，并修正标记前缀捕获；`cargo test --locked` 103 单元＋6 CLI 集成全过；临时根 `check transcription` exit 0。
* **证据**：`results/2026-12-18-b6-progress.md`；未改 `copy-registry.json`；未写 `en/`、`zh/`、`baseline/transcription/`。
* **下一步**：续读卷 VI 目录页（页 13/vii 起）与缩写页，推进前置页；之后按序处理卷 VI 正文与其余 5 个对校本。

## 2026-12-18（任务书 001 rev 2 重写、ADR-0130 与 PDF 候选清单）

* **用户裁定（2026-12-18）**：D-05 维持会话模型直读铁律（禁止本机 OCR／文本层／本地模型）；D-06 八卷文字基准统一为初版初印（I–II 1923、III–IV 1934、V–VI 1941、VII–VIII 1958），1929 订正二印降为对校本；D-07 逐段比较（保留页级对齐）；D-08 TEI P5 第 13 章正本＋JSONL 投影与国标／国际标准矩阵；D-09 `en/` 页锚以初版初印印刷页为准；D-10 更多 PDF 先出候选清单，下载／借阅逐项批准；批准同步修订规则以消除与 `rules/00-book-project.md` §1.2 的冲突。
* **规则同步**：新建 `rules/adr/0130-文字基准统一为初版初印.md`（SHA-256 `841f782e…`）并登记 `rules/adr/README.md`；更新 `rules/00-book-project.md` §1.2、`baseline/README.md`、`baseline/sources.json` 注记、`specs/000-book-project-bootstrap/spec.md` 历史注记。A4 `results/copy-registry.json` 未改动（仍为 `aea189ff…`）。
* **001 rev 2 文档**：重写 `spec.md`、`ren-wu-shu-001.md`、`plan.md`、`tasks.md`（换用初版初印权威、逐段比较、TEI P5／JSONL、标准矩阵、页锚与 A6／A7 任务），本日志只追加。关键哈希（写入时）：`spec.md` `74053966…`、`ren-wu-shu-001.md` `8ac04f49…`、`plan.md` `c2a19a20…`、`tasks.md` `b056ff77…`、`baseline/sources.json` `9feb7d84…`、`rules/00-book-project.md` `3adfd736…`。
* **PDF 候选清单**：生成 `results/2026-12-18-pdf-candidates.md`（SHA-256 `f1614cde…`）：检索 IA 38 条相关记录、HathiTrust 5 条目录记录、BHL 与 Google Books；列出 15 个公开额外候选、16 个受限 360 ppi 升级／新印次候选；**未下载、未借阅、未登记**。A7 待用户逐项批准。
* **机检**：`thorndike check doc-size` → `ok`；`thorndike check repo` → `ok`；`thorndike check sources` → `ok`；rev 2 六个新增／改写文档 markdownlint → 0 issue（`results/2026-12-18-rev2-checks.txt`，SHA-256 `00f5fdd9…`）。既有 `rules/00-book-project.md`、`rules/adr/README.md`、`specs/000-book-project-bootstrap/spec.md` 的 MD060／MD040 历史债务未在本批重构（按 ADR-0128 基线记录）。
* **边界**：未写 `en/`、`zh/`、`baseline/transcription/` 既有台账；未调用本地 OCR／LLM；未改 SEP-CN；未下载任何 PDF。
* **下一步**：等待用户对 A7 候选逐项批准；批准后按 `plan.md` 阶段 1.5 下载／借阅并登记初版初印转写本，再推进阶段 2 的卷 VI 与其余卷。

## 2026-12-18（补记：逐页结构分析硬性化与外部链接）

* 用户指示“必须逐页分析结构”：已在 `spec.md` §2.3 增第 0 条硬性要求、任务书 B 组第 2 步与 `plan.md` 阶段 2 出口门中明确“每页先完成版式结构分析并写入 `layout.jsonl`；结构分析未完成不得标 `ok`，不得以正文转写代替结构核对”。
* 用户询问 IA 与 HathiTrust：已在候选清单补充 IA 条目链接规则（`https://archive.org/details/<identifier>`）与 HathiTrust 五条目录记录链接；解释 IA＝Internet Archive。未新增下载／借阅。
* 机检：更新文档 markdownlint 0 issue；`thorndike check repo` → `ok`。

## 2026-12-19（进度核算与逐页结构分析要求补强）

* **进度核算口径**：汇总 `results/copy-registry.json` 43 本登记副本的 `pdf_pages`，总计 **36,525** PDF 页（卷 I 6,183／II 8,428／III 3,458／IV 3,180／V 2,910／VI 4,758／VII 4,314／VIII 3,294）；B 组 001 正式转写已完成卷 VI 底本 `vol6_arlima` 扫描页 1–12，共 **12 页**（`ok` 5、`blank` 7），占全部副本页数 **0.033%**、该副本 796 页的 **1.51%**；A5 三页试金石另计，既有 000 阶段卷 I 印刷页 1–11 试点另计，均未并入 B 组覆盖率。任务节点口径：A1–A6、G1、G3 完成共 8/50（16%），G2 部分完成，A7 待批准，B 组进行中，C–F 待批准；阶段 0、1 完成，阶段 1.5 待批准，阶段 2 进行中。
* **结构分析要求补强**：在既有 `spec.md` §2.3 第 0 条、任务书 B 组第 2 步与 `plan.md` 阶段 2 出口门基础上，补入任务书铁律 **R-15**、`spec.md` G-01 与整体验收“版本覆盖”条件、`tasks.md` B 组范围，明确每页须先完成版式结构分析并写入 `layout.jsonl`，未完成不得标 `ok`。
* **外部来源口径**：IA＝Internet Archive（互联网档案馆），条目链接 `https://archive.org/details/<identifier>`；候选清单现有 15 个公开与 16 个受限 IA 候选（共 31 个 identifier），HathiTrust 目录链接 5 条（`001984843`、`001984851`、`1984851`、`101735537`、`001984869`）。联网复核确认 `001984843` 为 1923–41 六卷记录（v.1/v.2/v.6 Full view，v.3–v.5 Limited）、`101735537` 有 1941 年版记录；其余三条受 HathiTrust 服务器错误限制待现场复核，其中 `001984851` 与 `1984851` 是否同一记录的前导零变体须核。
* **机检**：`thorndike check doc-size` → `ok`；`thorndike check repo` → `ok`；四个修订文件 markdownlint（只读）→ 0 issue；输出存 `results/2026-12-19-progress-and-structure-check.txt`。

## 2026-12-19（规则三次再基线与 001 文本同步；不执行 001 任务）

* **用户裁定（2026-12-19）**：批准评估报告 R1–R13；六轴工具路线改为移植 SEP-CN Rust 实现；001 四件套“不执行任务，但同步修订 001 文本”。
* **规则同步**：`rules/` 三次再基线至 SEP-CN `46d855e93083781e8c52f83de1255623381377b8`（ADR-0131）；宪法 v1.1.0（TBX 唯一机器源、八卷初版初印文字基准）；`specs/060` 同步上游 T1 修订与六轴移植路线（ADR-0132）；新增 `specs/README.md`、`.specify/templates/` 中文模板、`rules/adr/0131`–`0133`。
* **001 文本同步**：`spec.md` 增 2026-12-19 文本同步注、上位加入 ADR-0131／0132、基准钉明示为 2026-12-18 历史 pin 并引用 `rules/00-book-project.md` §9.4、§7 增第 5 条；`ren-wu-shu-001.md` 更新上位与依据（ADR-0131／0132）；`plan.md`、`tasks.md` 加同步注；本日志只追加。
* **未执行**：未开展 A7、B 组后续、C–F 组任务；未写 `en/`、`zh/`、`baseline/transcription/` 既有台账；未改 `results/copy-registry.json`；未调用本地 OCR／LLM；未改 SEP-CN。

## 2026-12-20（001 全量复核补遗修订；不执行任务）

* **用户指令（2026-12-20）**：“全量复核补遗修订001任务书，但不执行”。按 `rules/08-intent-first.md` §1 记为 D-11（`spec.md` §0.2）；复核对象为 001 五件套与既有证据（只读）。
* **复核基准（2026-12-20）**：本仓 HEAD `f77a9e6795975dc9a6064d3698105c358d7bebd7`（提交 `f77a9e6`）；宪法 v1.1.1（ADR-0135）；规则四次再基线至 SEP-CN `9c61660f9`（ADR-0134）与 ADR-0135／0136、`specs/081`；`baseline/sources.json` `9feb7d84…`、`baseline/alt-sources.json` `ee672b91…`（均与 2026-12-18 同）；`rules/00-book-project.md` `125b2ab7…`；`.markdownlint-cli2.jsonc` `07ce45c2…`；`Cargo.lock` `43ce572d…`；`results/copy-registry.json` `aea189ff…`（未变）。
* **实测状态（只读）**：43 副本（7/8/4/4/4/6/6/4）共 36,525 PDF 页；`_sources/critical/ocr/vol6_arlima/{pages,layout}.jsonl` 各 12 行（扫描页 1–12，ok=5、blank=7）；A5 三页中间产物三目录各 1 行；`baseline/transcription/vol1/{pages,layout}.jsonl` 各 11 行；`en/Volume_I.../01_Introduction.md` 115 行；复核前工作树自 `f77a9e6` 起无改动。
* **复核发现（F-01…F-14）与修订**：详见 `results/2026-12-20-001-full-review.md`。要点：宪法版本 v1.1.0→v1.1.1（`spec.md`／任务书）；补 ADR-0134–0136 与 081 引用；补 2026-12-20 基准钉；修正任务书 B 组 `R-01–R-14`→`R-01–R-15` 并增脚注键第 6 条（A5 发现落文）；`spec.md` §2.1 增编号说明、§2.2 增与 `rules/00` §2.5 台账衔接；新增补遗任务 **C0**（TEI P5／JSONL 工具链与 ≥3 段试金石）与 **E0**（000 阶段卷 I 试点 11 页归并）；补双 crate 边界（新增工具只落 `thorndike-core/`、不改 `sep-core/`、`baseline/termbase/`、`tools/data/`）；更新交付顺序与 B 组现状；`tasks.md` 注明历史 50 节点／现行 52 节点口径；`baseline/README.md` 旧 `thorndike termbase check` 示例改为 `sep termbase` 命令。
* **修订后文档哈希（写入时）**：`spec.md` `ac5cb2fdf99b2876e6540d1aed83f99c627a6c3d125c627332490f8f6634735a`（295 行／39,195 B）；`ren-wu-shu-001.md` `c0437c8d99f42e53fe2296ff7b78d7e6ee85d32010db3303c457075a6f3e3368`（233 行／26,472 B）；`plan.md` `eebd048e5a546b405a9d844d1aa35e7facff86e859cfb0e1bb97fdaef06a5160`（65 行／10,267 B）；`tasks.md` `510f42d319207b4df63e6dbe2ebc6f53fb465b8516c986795572ad2db0d1209f`（70 行／7,236 B）；`execution-log.md` 随本追加更新。
* **机检**：`thorndike check doc-size` → `ok`（282 文件，0 issue）；`thorndike check repo` → `ok`（exit 0）；markdownlint 只读（五件套＋复核记录共 6 文件）0 issue；输出见 `results/2026-12-20-001-review-checks.txt`。
* **未执行**：未读取任何扫描页图、未转写、未写 `en/`、`zh/`、`baseline/transcription/` 与 `_sources/`；未推进任何任务状态；未改 `results/copy-registry.json`、既有 `results/` 历史文件与 `bin/lean`；未调用本地 OCR／LLM；未改 SEP-CN；未修改 `sep-core/`、`baseline/termbase/`、`tools/data/`。
* **未决**：A7 候选取用、B 组后续、C0／C1–C8、D、E0／E1–E9、F 仍待用户批准；本次不改变批准状态。

## 2026-12-20（第二轮复核与补遗；不执行任务）

* **触发**：用户“复核，补遗，推送”。复核起点 `46232dc`（工作树干净、与 `origin/main` 同步）。
* **发现与修订**：**F-15** 标准矩阵中 7 类参照标准（ISO/IEC 10646、Unicode UAX #15、ISO/IEC 14651／UTS #10、MLA Guidelines、CY/T 158-2017、CY/T 124-2015、ISO 639 系列）未入 `rules/standards.json`；原复核记录 R-15 表述“一致”已改正，`spec.md` §3.5 增“登记核对注”（仅参照、不得合规声明；补登记按 `rules/` 修订程序另办）。**F-16** A1（任务书与四件套）状态与任务未记本轮 rev 3 复核补遗；已在 `ren-wu-shu-001.md` A1 与 `tasks.md` A1 行补记并引复核证据。
* **修订后哈希（写入时）**：`spec.md` `1bc04f07a0ae86bd7dfa0455b45617482735ecf4fd6c253218ea74932d576bd7`（297 行／39,739 B）；`ren-wu-shu-001.md` `e74beffc570e6745e627499e4bb03d0fec770add4723b0662abd634c666c45e3`（233 行／26,731 B）；`plan.md` 未改（`eebd048e…`）；`tasks.md` `b71c1222dcab6b990613aca69e59fd87a5cc7d4f3cc589f0d4d565a10a04a3c2`（70 行／7,387 B）。上条 2026-12-20（第一轮）所记哈希为第一轮写入时值，保留不改。
* **机检**：`doc-size` 282 文件 0 issue；`check repo` ok（exit 0）；markdownlint 只读（五件套＋复核记录）0 issue；见 `results/2026-12-20-001-review-checks.txt` 第二轮追加输出。
* **未执行**：未读页图、未转写、未写 `en/`／`zh/`／`baseline/transcription/`／`_sources/`；未改 `copy-registry.json`、`sep-core/`、`baseline/termbase/`、`tools/data/`；未推进任务状态；未调用本地 OCR／LLM；未改 SEP-CN。

## 2026-12-20（第三轮：全部批准记录、标准补登与复核；不执行任务）

* **触发**：用户“全部批准继续，复核，补遗”。
* **D-12 全部批准（仅记状态）**：`spec.md` §0.2 增 D-12；`ren-wu-shu-001.md`、`plan.md`、`tasks.md` 将 A7、B 组其余、C0／C1–C8、D1–D10、E0／E1–E9、F1–F5 由“待批准／待裁”转“已批准（待执行）”；执行状态与节点完成数不变，未执行任何 001 任务。
* **ADR-0137（标准补登与清表）**：`rules/standards.json` `cited` 90→98，新增 C93–C100（新增项除 UAX #15／UTS #10 经 unicode.org 核到 Unicode 18.0.0 外均如实标“待核／未核”）；`rules/README.md` 标准表经 `sep check standards-table --write` 重生成（`matches: true`，98 条）；C54 `std_key` 补 `GB/T 7408-2005` 修 V5 残项；`rules/adr/README.md` 增 0137 行；`spec.md` §3.5 登记核对注更新。
* **复核发现**：F-17（标准表不同步＋V5 残项）已修；F-15 已补登（余项待核）；R-22 记入 `results/2026-12-20-001-full-review.md` §10。
* **修订后文档哈希（写入时）**：`spec.md` `4e709d68…`（298 行／40,674 B）；`ren-wu-shu-001.md` `492a1da9…`（233 行／27,293 B）；`plan.md` `a2f8d7df…`（65 行／10,458 B）；`tasks.md` `248fb118…`（70 行／7,832 B）；`execution-log.md` 随本追加更新。前两轮哈希为各轮写入时值，保留不改。
* **机检**：`thorndike check repo` → `ok`；`sep check standards` → 4/4 通过；`sep check standards-table --check` → `matches: true`（98）；markdownlint 只读 0 issue；输出见 `results/2026-12-20-001-review-checks.txt` 第三轮追加段。
* **仍未执行**：未读页图、未转写、未写 `en/`／`zh/`／`baseline/transcription/`／`_sources/`；未改 `copy-registry.json`、`sep-core/`、`baseline/termbase/`、`tools/data/`；未推进任务状态；未调用本地 OCR／LLM；未改 SEP-CN。A7、B 其余、C0／C1–C8、D、E0／E1–E9、F 已批准但待执行。

## 2026-12-21（C0 执行：TEI P5 校勘工具链与 ≥3 段试金石）

* **触发**：用户“全部批准继续，复核，补遗”；C0 已获 2026-12-20 D-12 批准，本轮实际执行 C0（比较工具链前置）。
* **实施**：`thorndike-core/src/tei.rs` 新增（TEI P5 校勘正本校驗、`variants.tei.xml → variants.jsonl` 机械投影、XML 结构／引用／定位／计数守恒校验、XPath 与确定性排序）；`lib.rs`／`cli.rs` 接入 `thorndike tei check <FILE>` 与 `thorndike tei project <FILE> --out <JSONL>`；无新增依赖、无 `unsafe`、无 Python、未改 `sep-core/`。
* **契约与试金石**：`contracts/tei-jsonl.md`（2026-12-21 生效）；`results/c0-trial/variants.tei.xml`（3 见证、4 个 `<app>`、3 个 `para_id`：多副本同读、结构缺段 `gap`、跨页段落 `from="p12" to="p13"`、verdict/status 多态）；`results/c0-trial/variants.jsonl`（4 行、1,662 B、SHA-256 `a3cca32f388b7a107973ef56752159d0f2625ca6bc7e233bb821baa9a7d4ac6c`）；`results/2026-12-21-c0-tool-trial.md`。
* **结果**：`thorndike tei check` → exit 0（witnesses 3、apps 4、paragraphs 3、jsonl_records 4）；`tei project` → exit 0、`written=true`、`bytes=1662`；同一 TEI 连续两次投影 `cmp` 字节一致；`cargo test --locked -p thorndike-core --lib` 121 通过（含 `tei::tests` 16 例）；`cargo test --locked`（提交 599f019 时点）全通过；fmt／clippy／deny／build／doc 通过；行覆盖率 thorndike-core **93.71%**（tei 模块 96.60%）；`thorndike check repo`（599f019 时点）`ok`；doc-size 285 文件 0 issue；markdownlint 0 issue（详见 `results/2026-12-21-c0-checks.txt`）。
* **状态更新**：`spec.md`、`ren-wu-shu-001.md`、`plan.md`、`tasks.md` 记 **C0 完成（2026-12-21）**；`plan.md` 阶段 3 → 进行中（C0 完成；C1–C8 待执行）；`tasks.md` 现行 52 节点已完成 9（原 8＋C0）；`results/2026-12-20-001-full-review.md` 增 §11。
* **修订后哈希（写入时）**：`spec.md` `7ca9ec53…`（299 行／41,175 B）；`ren-wu-shu-001.md` `d910f5d4…`（233 行／27,588 B）；`plan.md` `2df7c35b…`（65 行／10,489 B）；`tasks.md` `be7ce23d…`（70 行／8,191 B）；`contracts/tei-jsonl.md` 与 `c0-trial/variants.jsonl` 以提交版本为准。
* **边界**：未读页图、未转写、未写 `en/`／`zh/`／`baseline/transcription/`／`_sources/`；未改 `copy-registry.json`、`sep-core/`、`baseline/termbase/`、`tools/data/`；未调用本地 OCR／LLM；未改 SEP-CN。工具不承担辨字与裁定。**未执行** C1–C8、D、E0／E1–E9、F、A7、B 其余；这些仍为“已批准（待执行）”。
* **并发备注**：本日并行会话同时推进了 D-13／ADR-0138（底本替换与 60 本口径）；其改动（`baseline/{sources,alt-sources}.json`、`rules/00`、`sources.rs` 等）由该会话提交，不属本 C0 批；C0 检核在提交 599f019 时点完成。

## 2026-12-21（复核补遗：D-13 后 60 本口径同步；不执行任务）

* **触发**：用户“全部批准继续，复核，补遗”。
* **发现**：D-13／ADR-0138 底本替换（43→60 本口径）进行中，多处活跃文档仍留 35 对校本／43 本旧口径。
* **本会话修订**（不触碰并行会话正在编辑的文件）：
  * `rules/05/ci-workflows.md`：`sources` 改 8 底本＋52 对校本＝60；术语门禁表述为 `sep termbase` 六项。
  * `thorndike-core/README.md`：`sources`／`all` 口径改 60 本；开发与门禁命令更新为分 crate 覆盖率（thorndike-core ≥90%／sep-core ≥60%）＋`sep termbase` 六项＋`tei` 命令；覆盖率实测改 93.71%（2026-12-21）；本地 `check all` 改 8 底本＋52 对校本。
  * `specs/001-critical-en-base-text/plan.md`：阶段 1 历史口径注明 43 本（2026-12-21 起 60 本，见 D-13）。
* **留待并行会话**（其正在编辑这些文件，本会话不改以免冲突）：`rules/00-book-project.md` §6.2 旧 35/43 表述、`spec.md` §2.2 `copy_id` 43 本表述、`ren-wu-shu-001.md` A4／A6 历史表述（可加 D-13 注）。
* **机检**：上述修订 3 文件 markdownlint 0 issue；`thorndike check doc-size` 287 文件 0 issue。并行会话 D-13 未提交改动仍在工作树中，未纳入本批。
* **未执行**：未读页图、未转写、未写 `en/`／`zh/`／`baseline/transcription/`／`_sources/`；未改 `copy-registry.json`、`sep-core/`、`baseline/termbase/`、`tools/data/`；未改 SEP-CN。

## 2026-12-21（rev 6：审计整改剩余任务编入 001 任务书；不执行新任务）

* **触发**：用户 2026-12-21 指示“把你的剩余的全部任务编入001任务书”（记为 D-15）。
* **编入范围**：依据 ADR-0141／0142 的全仓安全审计与质量审查，将尚未完成的收尾任务编为 **H 组 H1–H6**：H1 卷 I p.1–11 1923 底本溯源核订（R4）、H2 卷 VI 首批 12 页台账入库与机检（R5）、H3 `sep-core` 假绿与健壮性余项清点（R9 余项）、H4 全量门禁复验与覆盖率实测、H5 文档与治理收口、H6 审计改动集终审／提交／经指示推送。已完成审计项（R1–R3、R6–R8、R10、R11 立项及 R9 首批）不重复列任务。
* **状态口径**：H1 记执行中（读图核订主体已做；正式报告、异文清单与 D 组移交待收尾；未改 `en/`）；H2–H6 待执行。节点数 53→59；已完成仍为 10（原 8＋C0＋B0）。不将 H1 的核订草稿或未入库的卷 VI 中间产物计为完成。
* **同步文件**：`spec.md`（rev 6、D-15、ADR-0141／0142 引用、`sep-core` 例外口径、版本记录）；`ren-wu-shu-001.md`（rev 6、组表 H、H1–H6 详述、交付顺序、版本表、R-14 例外）；`plan.md`（rev 6、阶段 7 与 §7 收口计划）；`tasks.md`（rev 6、B0／H 组表、节点 59＝已完成 10）；本日志只追加。
* **边界**：本次只编入任务，不执行 H1–H6 新任务；本轮编入不新增页图读取、不转写、不改 `en/`、`zh/`、`baseline/transcription/`、`_sources/`、`copy-registry.json`、A4 既成证据；未改 SEP-CN；H 组证据文件待执行时生成。
* **后续**：从 H1／H2／H3 并行起步；H4 全量门禁复验后由 H5 更新文档口径、H6 经用户确认提交范围后终审与提交。

## 2026-12-22（D-16／D-17／D-18 落地：全局勘误表 I1、俄语译本 J1–J3、卷 IV 收口 58、H2 与 B0 证据补齐）

* **用户裁定**：D-16（全局勘误表与“重印／再版为默认正确文本”原则；修订 D-06／ADR-0130 文字基准）、D-17（俄语出版译本 `ru/` 对照转换）、D-18（卷 IV 收口 58、补齐 ADR-0143／B0 证据、H 组并行顺序、收口后小步提交并推送）。
* **I 组（ADR-0145）**：新增 `baseline/errata/{errata.jsonl,errata.schema.json,errata.md,README.md}`；`thorndike-core/src/errata.rs` 实现 `thorndike errata check`／`render [--check]`（`note` 仅 `substantive`／`residual_error`、`direct_correct` 仅 `slip_*`、`record_only` 仅 `typesetting_only`／`other`、`unresolved` 与 `status` 成对）；契约 `contracts/errata-jsonl.md`；首录卷 IV E-0001–E-0004。实测：`errata check` `ok`、`render --check` `ok`、10 项单测通过；`errata.jsonl` 3,445 B SHA-256 `94bbedc7…786bb`，`errata.md` 4,442 B `73abd7a2…5bc3d`（报告 `results/2026-12-22-errata-i1.md`）。
* **J 组（ADR-0146）**：`thorndike-core/src/fb2.rs` 实现 `thorndike fb2 check|render [--check]`；`baseline/ru-sources.json`（两本 FB2 哈希／书目／23 章映射）、`baseline/ru-paragraphs.jsonl`（1,372 条＝正文 1,235／脚注 127／题词 8／诗歌 2；边注 695）、`baseline/ru-en-alignment.schema.json` 与空骨架；`ru/` 27 个 Markdown＋`ru/SUMMARY.md`＋`ru/.gitbook.yaml`＋`RIGHTS.md` 权利说明＋`rules/layout.json`／`rules/01` 条目。实测：两本 `fb2 check` `ok`、`fb2 render --check` `ok`、5 项单测通过、33 文件 lint 0 issue（报告 `results/2026-12-22-ru-fb2-conversion.md`）。
* **卷 IV 收口（ADR-0144）**：底本改 `_sources/vol4_1934_spread.pdf`（393 对开＝786 页图，SHA-256 `3bcf4631…779e3`；版权页无印次行；四条勘误反证），1960 三印移入 `alt/vol4/`；对校本 49→50、总数 8＋50＝**58**；`sources.rs` 常量与测试同步，活跃文档（AGENTS／README／baseline/README／rules/00／rules/05／thorndike-core/README／001 四件套）同步 58；新增 `results/copy-registry-addendum-2026-12-22.json`（A4 原台账未覆盖）与 `_sources/audit/baseline_verification-vol4-2026-12-22.md`（本地审计）。实测 `check sources` `ok`（58）、`check transcription` `ok`、`check repo` `ok`。
* **H2 完成**：`baseline/transcription/vol6/{pages,layout}.jsonl`（各 12 条）与 `en/Volume_VI_The_Sixteenth_Century/00_Front_Matter.md` 入库；en 只读 lint 9 文件 0 issue（报告 `results/2026-12-21-vol6-ledger-migration.md`）。
* **B0 证据补齐**：`results/b0-trial/rounds/`（29 个轮次 JSON）、`rounds-compare.jsonl`（3 行、10,685 B、`fc74b0a8…c297`，两次运行字节一致）、`alto/{p21,p27,p28}_r01.xml`；`rounds check` 29/29 有效（ok 18／unreadable 11）；**三页均 `consensus=false`、`needs_extra_round=true`**，依 R-17 属自动加轮，不标 `ok`；报告 `results/2026-12-21-b0-tool-trial.md`；6 项 rounds 单测通过。
* **任务书 rev 7**：`spec.md`（D-16／D-17／D-18、D-06 修订注、G-09／G-10、§1.2 改写、§3.4 改写、rev 7 行）、`ren-wu-shu-001.md`（rev 7、I／J 两组详述、R-06／R-07／R-08 改写）、`plan.md`（阶段 8／9 与 §8）、`tasks.md`（I／J 表、65 节点／已完成 15、58 本）；四件套 markdownlint 0 issue。
* **ADR**：0143（多轮独立直读与多语种结构存储）、0144（卷 IV 底本升级）、0145（全局勘误表与默认正确文本）、0146（俄语译本对照）；`rules/adr/README.md` 增四行并注 ADR-0130 部分被 0145 修订；`rules/00-book-project.md` §1.2／§1.3／§2.3 同步。
* **边界**：未改 `en/` 正文、`zh/`、`baseline/transcription/` 既有台账内容、A4 `copy-registry.json`、SEP-CN；`_sources/`／`state/` 未入库；无本地 OCR／LLM 调用；无 `unsafe`、无新增 Python。

## 2026-12-23（H1 溯源核订定稿、H3 sep-core 余项修补）

* **H1 定稿**：`results/2026-12-21-vol1-p1-11-1923-provenance-review.md`。页映表 11 页、结构核对（页眉／边注／脚注分栏与跨栏跨页）全部与 `pages.jsonl`／`layout.jsonl` 一致；`en` 11 个页锚、36 个脚注键集合完全匹配、14 条边注一一对应。直读证据：OCR2 完成 p.1–6、p.7–11 与 p.7–11 独立复核，另三轮定点精核（p.4／p.7／p.8、p.9／p.10、p.11／p.2）；OCR1 两次因图像通道 `Access Denied`／`API Limit` 失败并留 `*.BLOCKED.md`，其 `ocr1_p1-6.md` 为明示未转写占位，不计证据。
* **异文候选 9 条（移交 D 组，未改 `en/`）**：C-01 p.4 `umga`→`unga`；C-02 p.7 `Institut`→`institut`；C-05 p.8 `xxiii-xxiv`→`xiii-xiv`；C-08 p.9 `369-70`→`309-70`；C-09 p.10 冒号→分号；C-10 p.10 `1914,`→`1914.`；C-11 p.10 `Löring`→`Lüring`；C-12 p.11 `Kopferecept`→`Kyphirecept`；C-16 p.2 `Hexenprozess`→`Hexenprocess`。另 8 项核对一致、1 项系统性说明（行末断词连字符已正确合并）。
* **H3 实测与修补**（`results/2026-12-23-r9-residual-review.md`）：
  * 发现 5 处假绿／副作用：`math-zh` 显式缺输入与空目录、`pairs` 不存在路径与 `--all` 空扫、`style` 不存在路径、`progress` 缺 `baseline/entries.json` 静默按 0 且写 `zh/PROGRESS.md`。
  * 修补 4 处：`math_zh.rs`／`pairs.rs`／`style.rs` 缺输入与空扫一律 `EXIT_INPUT_MISSING`（`E_INPUT`），`iter_targets` 增 `is_file()`；`progress.rs` `load_baseline` 改 fail-closed（`EXIT_DATA_ERROR`／`E_BASELINE`）。新增 3 组 fail-closed 单测。
  * 测试：`math_zh` 14 通过 1 忽略、`pairs` 39 通过、`style` 25 通过 1 忽略、`progress` 13 通过。
  * 登记不适用：`sep progress`（写 `zh/`，违反 R-05）、`stage`／`journal replay` 诊断器、`stages`／`catalog` 依赖 SEP-CN 语料；`BOOK-ADAPTATION.md` §3 增列，明确不得将 `sep check --all` 当本书门禁。
* **边界**：未改 `en/` 正文（异文只登记待裁）、未改 `zh/`（已删除探针误写出的 `zh/PROGRESS.md`）、未改 SEP-CN、未改 A4 台账；无 `unsafe`、无新增 Python。

## 2026-12-23（历史口径勘误（只追加，不改原条））

* **勘误对象**：本日志 2026-12-21 若干条与 D-13 文本曾记“8 底本＋52 对校本＝60 本”“53 节点／已完成 10”等中间口径。
* **现行口径（2026-12-23）**：有效扫描本 **8 底本＋50 对校本＝58**（2026-12-22 卷 IV 收口，ADR-0144；历史 43／57／60 均为当时口径，保留不改）；001 节点 **65**（原 50＋C0＋E0＋B0＋H1–H6＋I1–I2＋J1–J4），已完成 **18**（原 8＋C0＋B0＋H1＋H2＋H3＋H4＋I1＋J1–J3）。
* **不改写**：上述历史条目按只追加原则保留原文；本条为唯一现行口径声明。`results/2026-12-19-progress-and-structure-check.txt` 的 8/50 亦为历史口径，不改写。

## 2026-12-23（H4／H5 收口与 H6 提交推送）

* **H4 全量门禁**：`results/2026-12-23-audit-gates.txt`。fmt／clippy（修前 9 项失败已修）／test（1,366 通过／0 失败／59 忽略）／doc／deny 全绿；thorndike-core 行覆盖 **90.63%**（`--fail-under-lines 90` exit 0）、sep-core **73.54%**（≥60%）；`sep termbase` 六项 ok；`check repo`／`check all`（58 本）ok；en 硬门 9 文件 0 issue；默认面基线 44,068／120（告警级）。
* **H5 文档收口**：`CHANGELOG.md` 增 Added（errata／fb2／rounds／卷 IV）与 Fixed（sep 假绿、`rounds compare` 相对 `--out` 未按 `--root` 解析、clippy 清理）；ADR-0141 追加「验证结果」段（不改历史决策）；`thorndike-core/README.md` 补 `errata`／`fb2`／`rounds` 命令表与覆盖率 90.63%；`sep-core/BOOK-ADAPTATION.md` §2 更新 1,182 通过／48 忽略、§3 增 `progress`／`math-zh`／`style`／`pairs` 不适用与 fail-closed 说明；`rules/00` §6 登记新命令；`rules/05` 与 `specs/082` 基线 44,068／120；`README.md`／`AGENTS.md` 阶段口径（58 本／65 节点／已完成 19）；本日志追加历史口径勘误条（不改原条）。
* **H6 提交与推送**（用户 2026-12-22 D-18 授权“收口后小步提交并推送”）：按主题 7 个中文一行提交——
  `8570200` 安全审计整改与 `sep-core` 本地补丁；`3e5667a` 底本升级与卷 IV 收口 58；`a6df0f2` 全局勘误表与多轮直读工具链；`6dce66d` 俄语译本对照 `ru/`；`20f6ebf` H 组收尾证据（H1–H4）；`94397e8` 路径控制字符校验与标准登记同步；`38d8ec9` 001 rev 7 与治理文档收口。推送 `origin/main`：`18c155d..38d8ec9`，`HEAD` 与 `origin/main` 同为 `38d8ec9`，工作树干净。
* **边界**：未提交 `_sources/`／`state/`／构建产物；`zh/` 未改（探针误写的 `zh/PROGRESS.md` 已删）；未改 SEP-CN。

## 2026-12-23（001 rev 8：八路并行、K 组前置与节点口径统一）

* **用户裁定**（2026-12-23，逐题问答共 22 项）：八路并行固定为**一卷一路** `001-V1…V8`、不切段；首波五路同开改按八路现状；旧 23 页按 rev 5 重做；D 组异文全交 AI 终裁（一读、二读不同子代理盲读，第三读主代理 100%）；OCR 配对续期扩额、不设上限；`errata` 按卷分片与号段；不做工作区隔离（单树，三条最低约束）；A7 不挡 III／VII／VIII；全窗口冻结规则面与登记面；F1 由独立会话＋双子代理；提交按卷域分批；工具链仅主会话可改；卷 IV 按印页当量计价。
* **四件套 rev 8**：`spec.md`（状态行、§1.1 表卷 IV 行与合计 57→58、新增 §1.4 lane 表与写域、§6 废止“低清初印 III／VII／VIII”并增三条并发／见证风险、§8 增 rev 8 行）；`ren-wu-shu-001.md`（头部、状态“节点 68／已完成 20”、组表增 K 行、新增 K 组 K1–K3 详述、交付顺序增第 10 条、版本表增 rev 8）；`plan.md`（头部、阶段表增 1.9、新增 §9 八路并行编排）；`tasks.md`（状态行统一计数、新增 K 组表、计数口径 65→68 与 B 组 lane 说明）。
* **口径统一**：节点 **68**（原 65＋K1–K3）、已完成 **20**；页当量 **50,252**、页读 **150,756**；历史 15／17／18／19 为中间口径，不改写历史记录。
* **并行结论**：八路一卷一路，V2（卷 II）占 29.4% 为唯一关键路径，B 段加速上限 **3.41×**；失衡以子代理配额补偿，不增 lane。
* **写入边界**：本批只改四件套与本日志，不改 `en/`、`zh/`、`baseline/transcription/`、两份登记与 `rules/`；ADR-0147～0150 仍为草案阶段（先出草案再批）。
* **门禁**：`errata check` ok、`errata render --check` ok、`check doc-size` ok、`check junk` ok；四件套 markdownlint 以配置口径复核。

## 2026-12-23（001 rev 9：内容形态适配——表格、图像与媒体、公式与化学式、特殊字符、其他特别内容）

* **用户裁定 D-19**：用户 2026-12-23 指示“修订001任务书，专门适配书中可能存在的 1、表格，图片或其他媒体内容。2、数学公式，化学式。3、特殊字符。4、其他需要特别注意的内容”。本批按“印本保真、只裁原图、不重绘、不现代化、不近形替换、不以‘排不出来’删改”落地；只改规则与任务，不执行任务。
* **新增规则**：`spec.md` 增 D-19、G-11、验收 6 行、§1.4 放行门加 L1、§2.2 内容／字符／资产台账、§2.3 第 8–14 条、§2.4 纯洁定义、§3.1 `kind`、§3.2 差异类、§3.3 TEI 章 15、§3.4 内容形态裁定、§3.5 标准矩阵 6 行与未登记标准注、§4 装配、§5 证明边界、§6 风险、§7 重评、§8 rev 9；`ren-wu-shu-001.md` 增 R-20–R-26、§1.1 总则、L 组 L1–L4、B／C／D／E／F 内容形态步骤与验收、§4 第 11 条、§5 rev 9；`plan.md` 阶段 1.9 双门、阶段 2／3／5／6 门、§2 第 7 条、§3 回退、§4 约束、§10 内容形态计划；`tasks.md` 节点 72、L 组表与 B／C／D／E／F 行。
* **新增细则**：`specs/001-critical-en-base-text/content-forms.md`（rev 9，D-19），9 节：通则与台账、表格、图像与媒体、数学公式、化学式与炼金符号、特殊字符、其他特别内容、装配与门检、试金石与升级；作为任务书 §1.1 的展开，L1 据此建契约／Schema／工具。
* **关键口径**：表格一律 Markdown 表（无表头用空表头、跨行跨列扁平化并留台账、跨页单表且页锚内联单元格、不重复表头／不拆表／不造“续表”）；图版只从页图原像素裁切、PNG 无损、`en/assets/<volume>/manifest.json` 记哈希与裁切框、空 alt、不重绘／上采样／去网；公式与化学式按 `printed_form` 与 `figure_positions`，TeX 只入台账、不入 `en/`，不演算／配平／IUPAC 规范化；特殊字符逐码位入 `characters.jsonl`，禁近形替换、静默展开、NFKC、PUA／控制字符；折页、占星盘、幻方、符印、地图、谱系、平行栏、行间注、乐谱、书影、索引、勘误插页等按 `content-forms.md` §7 分类，不能保真即挂起。
* **L 组**：L1 契约／Schema／`content check`／≥4 页试金石（覆盖 T1／T3 表、图版／折页、公式／化学式、符号密集页；每页 ≥3 轮）为 lane 前置；L2 随 B、L3 随 E、L4 随 F；节点 68→72，已完成仍 20。L1 未过，含内容形态的 lane 不得开工。
* **标准筛查**：CY/T 170-2019（C34）／CY/T 171-2019（C35）仅作中文出版物体例参照；TEI P5 §15.1／§15.2／§15.4–15.6 与章 5 为学术事实标准；ISO 80000-2／-9 与 IUPAC 建议未登记于 `rules/standards.json`，本任务不作规范性引用，待升格另立 ADR 补登；图像裁切无直接适用 ISO/GB，不宣称合规。
* **并发与边界**：工作树中 rev 8 平衡八路未提交改动（`spec.md` §1.4、`plan.md` §9 等）保持原样，本批在其上追加，不回退；未改 `en/`、`zh/`、`rules/`、`baseline/transcription/`、`baseline/termbase/`、`sep-core/`、`tools/data/`、A4 台账；`_sources/`／`state/` 未入库；无本地 OCR／LLM 调用、无 `unsafe`、无新增 Python。
* **门禁**：`check doc-size` 对 `spec.md`／`ren-wu-shu-001.md`／`content-forms.md`／`plan.md`／`tasks.md` 复核；markdownlint 只读复核；本批不执行 L1–L4，不生成 `results/l1-trial/`。

## 2026-12-24（L1 契约、Schema 与 `content check` 工具；真实页试金石待）

* **用户授权**：用户 2026-12-23 “继续”，承接上一轮“下一步执行 L1”的提议；本批执行 L1 的契约／Schema／工具／夹具部分，真实页试金石未完成，L1 保持进行中。
* **契约与 Schema**：新增 `specs/001-critical-en-base-text/contracts/content-forms.md`（字段字典、枚举、`render_mode`、跨字段规则、命令与错误码）与 `content.schema.json`、`characters.schema.json`、`assets-manifest.schema.json`（JSON Schema 2020-12，三份均通过 JSON 语法校验）。
* **Rust 工具**：`thorndike-core/src/content.rs` 实现 `thorndike content check [--volume <1-8>]`（禁 `unsafe`、无新依赖、只读）：校验 `layout.content_types`／`content_regions`、`content.jsonl` 类型模型、表格与 Markdown 数据行／列／非空单元格守恒、`characters.jsonl` 码位合法性（禁代理／非字符／私用区／控制／U+FFFD）、`symbol_run` 码位登记、资产 manifest 路径／哈希／裁切框／像素尺寸、`en/` 禁止 HTML 标签／TeX 命令／PUA／控制字符；`cli.rs` 增 `content` 子命令，`lib.rs` 导出模块。
* **夹具与测试**：`results/l1-trial/fixture-root/`（2 页、4 区域：表格、图版、公式、符号串；1 个 1×1 PNG 资产与 manifest；明确为**合成夹具**，非原书页转写）；`content check` 输出 `ok:true`、`pages=2/regions=4/content_records=4/characters=1/assets=1/tables=1`；`content::tests` 20 项通过；clippy `-D warnings -D unsafe_code` 通过；证据 `results/2026-12-24-l1-tooling.txt`、`results/2026-12-24-l1-tooling.md`。
* **真实页勘察**：卷 I 扫描页 1–40／140–159、卷 II 1–40／790–809；所见为目录、缩写表、书目、正文与化学／魔法实验章文字，**未发现**表格、图版、公式、化学式或符号串；卷 I p9–15 `CONTENTS` 属 `toc`，不得强作表。报告 `results/2026-12-24-l1-page-survey.md`。真实页 ≥4 页试金石暂不能凑齐，待 B lane 首遇内容形态页或扩大取样后补做；当前不宣布 `not_applicable`。
* **状态**：L1 **进行中**（工具与夹具完成，真实页试金石待）；L1 未完成，lane 仍不得开工；节点仍 72、已完成仍 20。`content check` 未并入 `check repo`／CI；`baseline/README.md` 字段同步待 L2。
* **边界**：未写 `en/`、`zh/`、`baseline/transcription/`；未改 `rules/`、`sep-core/`、A4；`_sources/`／`state/` 未入库；无本地 OCR／LLM 调用、无 `unsafe`、无新增 Python；夹具生成脚本在 `state/`（不入库）。
* **补记（覆盖率）**：单测扩展至 **20 项**（新增版式／页表、记录引用、公式／化学式、符号串、图版、表格模型、表格 Markdown 守恒、字符码位、manifest 全分支、`en/` 读取失败）；`cargo llvm-cov --locked --workspace --exclude sep-core --fail-under-lines 90` 实测 thorndike-core 线覆盖 **90.13%**（`content.rs` **97.61%**），**CI ≥90% 门槛通过**；余债仍在既有 `witness`／`fb2`／`rounds`（81.95%／84.95%／86.60%）。

## 2026-12-24（L1 内容形态全量普查：八卷未发现六类，拟 `not_applicable`）

* **范围**：八卷扫描页合计 **6,271**（文本层页 3,684、无文本层页 2,539）；只做定位与结构统计，不转写。
* **方法三路**：① 文本层关键词检索（`TABLE`／`TABULA`／`PLATE`／`FIGURE`／`FIGURA`／`CHART`／`MAP`／`DIAGRAM`）命中 554 页，逐条上下文均指向叙事或书目提及；② 词级坐标版式扫描（列间空隙 ≥18 pt、数字密集行）产出各卷 57–60 个候选，全部为卷首目录、书末索引／书目或脚注编号行；③ 全量墨量扫描（72 dpi 灰度、步长 8），`ink>0.3` 仅 13 页，均为封面／封底／装帧页。
* **定向目视**：封面与藏书票（卷 I／II／III／V／VII／VIII p.1–2）；卷 II p.9–15 与卷 VI p.13–16 卷首目录；卷 II 炼金术诸章 p.162／174／228／232／267／279／291／481；卷 I p.71–72 无文本层正文、p.164 希腊文 OCR 乱码；索引候选卷 I p.853／877–880、卷 III p.838、卷 IV p.370、卷 V p.435、卷 VIII p.692；卷 V p.722 附录书目。
* **结果**：`table`／`figure`／`formula`／`chemical`／`symbol_run`／`music` 六类**均无实例**；非文字内容仅为 `non_original`／`decoration`（封面、藏书票、馆藏章、扫描水印），契约规定不入 `content_types`。卷 I／III／V／VII／VIII 的高“符号”计数系希腊／希伯来文被 OCR 误映射，属 R-18 文字问题。
* **限制**：卷 II／VI 无文本层（1,850 页），另有 689 页文本层缺失；线描型插图若墨量与正文相当可能漏检。报告据此只称“未发现”，不作“绝对不存在”断言；`not_applicable` 属治理判断。
* **状态**：L1 **仍进行中**；拟将六类逐卷记 `not_applicable`、以“工具＋合成夹具＋全量普查”收口，**待用户确认**；确认前 lane 仍不得开工。节点仍 72、已完成仍 20。
* **边界**：未写 `en/`／`zh/`／`baseline/transcription/`；未改 `rules/`、`sep-core/`、A4；普查脚本与中间数据在 `state/`（不入库）；文本层仅作检索线索，未作转写依据。
* **证据**：`results/2026-12-24-l1-content-census.md`、`results/2026-12-24-l1-tooling.md`、`state/l1-survey.json`、`state/l1-table-candidates.json`、`state/l1-ink.json`（后三者不入库）。

## 2026-12-24（D-20：L1 收口，六类内容形态逐卷 `not_applicable`）

* **用户授权**：用户 2026-12-24 “继续”，承接上一轮“拟记 `not_applicable` 待确认”的建议；记 D-20。
* **裁定内容**：八卷六类内容形态（`table`／`figure`／`formula`／`chemical`／`symbol_run`／`music`）逐卷记 `not_applicable`；L1 以“契约＋Schema＋工具＋合成夹具＋八卷 6,271 页普查”收口；L1 lane 前置门解除，K2 门独立生效；L2–L4 无对象，保留为保险。
* **依据**：`results/2026-12-24-l1-content-census.md`（三路全量扫描与定向目视）与 `results/2026-12-24-l1-not-applicable.json`（机读逐卷记录）。限制照录：卷 II／VI 无文本层、另有 689 页缺文本层、线描图可能漏检；结论为“未发现”，非“绝对不存在”。
* **同步**：`spec.md` 增 rev 10／D-20／放行门与 rev 表；`plan.md` 阶段 1.9 改“K2 单门＋L1 已收口”、§2／§3／§9／§10 同步；`tasks.md` L1 完成、L2–L4 不适用、节点 72／已完成 21；`ren-wu-shu-001.md` rev 10、L 组表与 L1 状态；`AGENTS.md`、`specs/README.md`、`CHANGELOG.md`、`results/2026-12-24-l1-tooling.md` 同步。
* **状态**：L1 **完成**；节点仍 **72**、已完成 **21**；K1–K3、I2、J4 待执行；K2 门独立，未绿的卷仍不得开 lane。
* **边界**：未写 `en/`／`zh/`／`baseline/transcription/`；未改 `rules/`、`sep-core/`、A4；不改写历史日志条目；合成夹具不冒充真实页试金石。
* **证据**：`results/2026-12-24-l1-not-applicable.json`、`spec.md` §0.2 D-20、上述同步文件。

## 2026-12-26（页边段落小标题身份纠正与 layout.jsonl 字段迁移）

* **用户授权**：2026-12-25／26 批准所有建议：页边短文字不是注释（书内注释全部在页底、通常双栏），改称“页边段落小标题（side-head）”；`layout.jsonl` 字段由 `margin_notes` 迁移为 `margin_headings`。
* **核对**：`vol1_1923_umich` 扫描页 47／54 原图：页底脚注区（页 54 双栏 7 条）与页边与段首齐平的小标题分属两类；扫描页 47 首段 `Aim of this book.` 位于右外缘。
* **实现**：`thorndike-core/src/checks/transcription.rs` 改 `MarginHeading`、解析与输出 `margin_headings`、错误提示改“页边段落小标题”；`rounds.rs` 测试样本同步；`baseline/transcription/vol1|vol6/layout.jsonl` 字段迁移；`rules/00-book-project.md`、`spec.md`、`content-forms.md`、`ren-wu-shu-001.md`、`baseline/README.md`、`thorndike-core/README.md` 同步。
* **实测**：`cargo fmt --all -- --check`、`cargo clippy -p thorndike-core --all-targets --locked -- -D warnings -D unsafe_code`、`cargo test -p thorndike-core --locked` 通过；`thorndike --json check transcription` exit 0（`margin_headings=14`、`ledger_entries=23`、`layout_entries=23`、`ebook_files` 等）；`thorndike --json check repo` exit 0。
* **边界**：未改 `en/` 正文、脚注编号与栏流；历史 `results/b0-trial` 轮次样本保留原貌。证据 `results/2026-12-26-margin-headings-reclassification.md`。

## 2026-12-28（补遗：登记与状态对齐，含 2026-12-27／28 汇总）

* **用户授权**：2026-12-28 “批准补遗全部”，对应 2026-12-28 待办清单（发现与建议）第 1–4 条；第 5 条 TOC 5 项裁定不在本批，仍待用户逐条裁定。
* **085 状态口径**：`specs/README.md` 的 085 行由“执行中”改为“已完成（2026-12-27）”（main 推送 `1bb4ace`、CI 四工作流全绿；仅余两项需管理员权限的残余卸载），与 `specs/085-toolchain-ironlaw/spec.md` 一致。
* **087 任务表**：`tasks.md` 中 T-4 标 done（2026-12-28，提交 `0bf23bb`）、T-5 标 done（2026-12-28，`results/2026-12-28-ledger-preflight.md`）、T-6 改记“未收口”（文本已推送 `111f92a`；远端 CI 红在 thorndike-core 覆盖率门禁，待修复后复跑并补本地全量门禁证据）；`spec.md` 状态行同步。
* **K 组实况刷新**：K1 完成（2026-12-23：58 本探测 `yes` 46／`no` 12／`garbage` 0，`results/001-k1/2026-12-23-textlayer-probe.md`；工具试金石 `results/001-k1-tool/2026-12-23-k1-tool-trial.md`；B 轨对拍 `results/001-k1-btrack/2026-12-23-btrack.md`）；K2 部分完成（2026-12-24／25 全量证据齐：两波 58 本、四项审计与页框 0 差异、ADR-0152 §3.4 附表 13 行标定、259 页 `disputed` 回页图 0 例 `missing_line`、45 本 1,152 页渲染哈希 `unexpected=0`；余 `disputed` 账无正文页／索引页分类回写、`unclear` 页复核、2 处另案；活动渲染正本已由 084-W／ADR-0158 统一 `_sources/clean/`）；K3 部分完成（45 本入册 39,444 页＋`baseline/sources.json` `text_layer` 补登 8 条，`results/001-k3/2026-12-24-witness-registry.md`；086 重塑 48 条并 `witness check` 跑绿 2026-12-27；`witness check --archive` 48/48 2026-12-28；余 `witness check` 并入 F4 边界核验）。节点 **72**、已完成 **22**（K1 计入）；同步 `tasks.md`、`ren-wu-shu-001.md`、`spec.md`、`plan.md`、`specs/README.md`、`AGENTS.md`。
* **12-27／28 汇总（指向各规格证据）**：085 工具链铁律完成（2026-12-27，ADR-0156，main `1bb4ace`）；086 witness 登记册对齐收口（2026-12-27 `witness check` 0 error／22 `W_WIT_ARCHIVED` 告警；2026-12-28 续 `--archive` 48/48、0 error／0 warning）；084-W 终验收口（2026-12-28，`specs/084-watermark-clean/results/2026-12-28-overlap-fix-acceptance.md`）；源件单层化（2026-12-28，ADR-0158：`_sources/clean/` 58 本；`originals.tar`／`derived-pdfs.tar` 归档；`check sources` 58/58、`witness check --archive --originals` 0 error／0 warning）；目录结构重排阶段一（2026-12-28，`baseline/toc.json` 草案与 `results/2026-12-28-toc-ocr/report.md`，46 页／227 章／114 提要，待用户审定 5 项，工作树未提交）；087 账本移植与只读预演（2026-12-28，`0bf23bb`／`111f92a`，T-1–T-5 done、T-6 待 CI）。
* **发现**：自 `0bf23bb` 起远端 CI 质量作业在 `Coverage thorndike-core (lines >= 90%)` 步骤失败（格式、clippy、构建、测试、doc、deny 等前序步骤均通过），`111f92a`／`ca699e5`／`d7dac2b` 同；待修复后复跑。
* **边界**：只改登记与文档；未改 `en/`、`zh/`、`ru/`、`rules/`、Rust 工具与 `baseline/toc.json`；未提交。

## 2026-12-28（K3 收口：`witness check` 并入 F4 边界核验）

* **用户授权**：2026-12-28 在待裁四问中选“只做 K3 余项”。
* **并入**：F4 定义增列 `witness check` 命令与判据（`ren-wu-shu-001.md` F4 条、`tasks.md` F4 行）；契约 `contracts/textlayer-witness.md` §10 与变更记录同步。
* **实测**：`./target/release/thorndike.exe --json witness check baseline/witnesses/textlayer/registry.json --archive _sources/archive/derived-pdfs.tar --originals _sources/archive/originals.tar` 退出 0、0 error、0 warning（`copies=48`、`archive_verified=48`、`originals_verified=48`、`pages_files=45`、`pages=39444`）；`git ls-files '_sources/**'` 0 行；`thorndike --json check repo` 退出 0。证据 `results/2026-12-28-k3-f4-witness-gate.md`。
* **状态**：K3 完成；节点 72、已完成 **23**（K1、K3 计入）；同步 `tasks.md`、`ren-wu-shu-001.md`、`spec.md`、`plan.md`、`specs/README.md`、`AGENTS.md`。
* **边界**：未改 `en/`、`zh/`、`ru/`、`rules/`、`baseline/toc.json`；F4 整体执行随 F 组。

## 2026-12-28（复核补遗：CI 回绿、084／086 状态对齐、001 版本标签与 087 T-6 收口）

* **用户授权**：2026-12-28 “批准”，对应 2026-12-28 复核清单第 1–3 条（084／086 状态补遗、087 T-6 收口、001 rev 标签统一）。
* **CI 回绿**：推送 `81c7d71` 后 CI run 52288164015 全绿——`Rust quality, tests & coverage` 全部步骤通过（含 `Coverage thorndike-core (lines >= 90%)`）与 `Windows gnullvm` 作业通过；覆盖率修复提交 `3e613ad`（补 `witness` 单测 3 项，thorndike-core 行覆盖 88.86%→90.48%，DA 行口径 91.12%）。
* **084／086 状态对齐**：`specs/084-watermark-clean/spec.md` 状态行改“已完成（2026-12-28 复验收口）”；`specs/086-witness-registry-align/spec.md` 改“已完成（2026-12-27；2026-12-28 续 `--archive` 收口）”；086 `tasks.md` T-23 与 `plan.md` 阶段 3／4／5 改 done 并补证据指针。
* **087 T-6 收口**：`087 tasks.md` T-6 改 done；`087 spec.md` 与 `specs/README.md` 087 行去掉“CI 红”表述并记 CI 52288164015 全绿。
* **001 rev 标签统一**：`tasks.md` 标题改 rev 11；`specs/README.md` 001 行改 rev 11；`ren-wu-shu-001.md` 头部与版本表补 rev 11（D-22 页边段落小标题重分类与 `margin_headings`，2026-12-26，不执行新任务）。
* **边界**：未改 `en/`、`zh/`、`ru/`、`rules/`、Rust 工具与 `baseline/toc.json`（TOC 五项按用户裁定全部暂缓）。

## 2026-12-28（K2 收口：disputed 页分类回写、unclear 复核与 2 处另案销案）

* **用户授权**：2026-12-28 “批准”（复核清单第 4 条：下批开工 K2 收口余项）。
* **产出**：`results/001-k2/2026-12-28-disputed-disposition.jsonl`（259 行；字段 `copy_id`／`scan_page`／`score`／`parity_chars`／`tags`／`page_status`／`page_chars`／`disposition`／`kind`／`note`）与 `2026-12-28-disputed-disposition.md`；`2026-12-25-disputed-visual-review.md` 追加补记。
* **分类**：`disputed_reviewed_no_missing` 122、`layout_complex_index` 71、`not_applicable` 64（`blank_leaf` 8、`blank_leaf_gray` 1、`blank_leaf_showthrough` 1、`cover_plate` 11、`back_cover` 3、`blank_or_noise` 19、`library_card_pocket` 6、`library_catalog_card` 5、`library_plate` 2、`library_mark_or_plate` 8）、`layout_special` 2；无 `missing_line` 核定例。
* **4 处 unclear／另案**：`vol3_1934_zl-5c157f2b` p0802 页图倾斜透印、对校本 `vol3_1934_osu` 同页 `APPENDICES` 2039 字 → 附录结构单列（`layout_special`）；`vol4_1934_zl-6770f786` p0283 为 90° 旋转拉丁表 `TABULA DE PROPORTIONE ORDINIS UNIVERSORUM`（对校本同）→ 表结构单列（`layout_special`）；`vol4_1934_zl-6770f786` p0006 镜像透印无正文（他本 empty）→ `blank_leaf_showthrough`；`vol8_1958_zl-611995c7` p0006 灰底无正文（他本 empty）→ `blank_leaf_gray`。
* **状态**：K2 完成；节点 72、已完成 **24**（K1、K2、K3 计入）；同步 `tasks.md`、`ren-wu-shu-001.md`、`spec.md`、`plan.md`、`specs/README.md`、`AGENTS.md`。
* **边界**：未改 `pages.jsonl`、`registry.json`、`en/`、`zh/`、`ru/`、`rules/`、Rust 工具；未改 `baseline/toc.json`（TOC 五项仍暂缓）。

## 2026-12-29（001 进度复核与口径补遗，不执行任务）

* **用户授权**：用户 2026-12-29 “复核后全部批准”，对应 2026-12-29 001 进度复核的 7 条建议。
* **复核结论**：节点 **72**、已完成 **24**（33.3%；剔除 L2–L4 不适用 3 项后 24／69＝34.8%）；进行中／部分完成 9（B1–B8、G2）；已批准待执行 34；待执行 2（I2、J4）；不适用 3（L2–L4）。B 组页覆盖 12／50,252＝0.0239%（页图 12／49,859＝0.0241%；rev 5 合规 0 页）；卷 VI 底本 12／796＝1.51%；24 个完成节点关键证据文件均存在，`thorndike check repo` 退出 0。
* **口径修正**：① `ren-wu-shu-001.md` 标题 rev 9→rev 11；② 同文件 L2–L4 状态改为“不适用（无对象；保留）”，与 `tasks.md` 对齐；③ `tasks.md` H1 证据“报告（待生成）”改列既有报告路径，H3 与 H4 证据路径 2026-12-21→2026-12-23；④ `AGENTS.md` 与 `README.md` 的 B 组覆盖率改现行 58 本口径（12／50,252＝0.0239%；旧 36,525 注为历史口径）；⑤ `spec.md` 与 `specs/README.md` 已完成枚举计入 L1，并注明 B6 首批旧单轮不计节点完成（A5 试金石计入 A5）；⑥ `results/001-lane-INDEX.md` 加注 2026-12-24 快照已过时，现状以 spec／plan／tasks 为准；⑦ `plan.md` 标题与头部补 rev 11 注（不改变阶段与门）。
* **边界**：不改写历史记录；未改 `en/`、`zh/`、`ru/`、`rules/`、Rust 工具与 `baseline/toc.json`；未执行任何 001 任务。

## 2026-12-29（目录结构定稿落地：ADR-0159／0160、toc.json、en／zh 结构迁移）

* **用户授权**：2026-12-29 逐条问答批准：OCR 子代理口径立新 ADR；TOC 310 结构＋轮次分层草稿；卷一 vii–viii 另抽独立合刊目录件；卷末未列索引本批不补另立任务；68 附录逐条独立；卷八索引置卷根；卷一第 11 章依既有 OCR 目录复核（原印照录、章号 11）；arlima 简目叶记为印次形态；卷六后印索引记候选另批；B 组八 lane 全开。
* **规则**：新增 `rules/adr/0159-OCR子代理口径与配额统一.md`（OCR1–OCR10、默认各 2 并发共 20、可滚动、配额不限、按周记台账；取代 D-14／ADR-0143 成对条款与 ADR-0147 条 5.3 引条）、`rules/adr/0160-目录结构定稿与多卷归属.md`（`baseline/toc.json` 为唯一目录结构事实源；310 结构 `.md`／语言＋11 目录＝321 路径）；`rules/adr/README.md` 索引、ADR-0143／0147 修订注、`rules/00-book-project.md` §3.1–3.4、`rules/01-repository-structure.md` 注、`baseline/README.md`、`specs/001-critical-en-base-text/spec.md` D-14 状态注同步。
* **`baseline/toc.json`**：`status=approved`；`structure.status=approved-pending-implementation`；`open_questions` 转为 `resolved_questions`（7 项）；新增 `structural_findings`（6 项，含卷三／四／六未列索引、arlima 简目叶、卷六后印索引候选、卷一 ch11 目录误印）；`structure.rules` 更新并增前置件规则；`front_matter_files` 9（8×`00_Front_Matter.md`＋卷一对 `Contents_Volume_II.md`）。
* **结构迁移（en／zh）**：按 `paths.tsv` 310 结构路径补全 en／zh（各新建 309、既有 1）；zh／en 相对路径逐字镜像；`zh/SUMMARY.md` 227 个章目链接文字加英文题（`第N章 中文题 English Title`）并同步既有 `zh/Volume_I.../01_Introduction.md` H1；新建 `en`／`zh` `Volume_I.../Contents_Volume_II.md` 卷首前置骨架（卷一 vii–viii 合刊目录，属卷二）。`en/`、`zh/` 各 319 个结构＋前置件（另 SUMMARY）。
* **门禁**：`thorndike check summary` 311／311 ok；`check repo` ok（含 quotes 320 文件 0 issue、doc-size 0 issue）；`check pages` ok；`check transcription` ok；zh／en 分语言 markdownlint 各 319 文件 0 issue。
* **未完成（待下一批）**：`ru/` 迁移与 `thorndike fb2` 渲染器适配（`ru/SUMMARY.md` 的 TOC 重排与现有扁平 `ru-sources.json`／`fb2.rs` 不匹配，`fb2 render --check` 暂红）；B 组八 lane 卡与开工；errata 的 ch11 目录误印条目（I2 统一补录）。

## 2026-12-29（续：TOC 后续、SUMMARY 1:1、V1.1 B0 获批与 lane 收口）

* **目录／SUMMARY／ru**：并行提交 `764fd02`（目录术语裁定落库：占星义“合相”分行、历法改革“历法”分行、波爱修斯主形并键、natural history 统一自然史；terms 10,032／persons 4,934）、`1a4ba11`（ADR-0161：三语 SUMMARY 1:1 复刻原书目录，行形态三分链接／分组／注记行，含节 17＋提要 114＋页码 327，卷首页入目录；`toc.json` 增 `zh_title`／`zh_synopsis`；zh H1 去英文题；`ru/` 迁移至 Book_I／Book_II 子目录，fb2 支持章子目录且不再生成 SUMMARY）、`d32a7eb`（zh 全部章页 H1 去英文；`check summary` 放宽页码尾缀并补单测；fb2 子目录；`rules/00` §3.6／§3.7 改写）、`3ffbb96`（ADR 索引 0161）。
* **收口 `d7a4381`**（2026-12-29，已推送）：fb2 清理 summary 残留字段与单测同步；`V1.2/kickoff.md` 改“已开（2026-12-29）”；V1.1 B0 证据、V1.2 `transcription-plan.md`（Q1–Q8 已批）、`baseline/transcription/vol1/md-draft` 轮次草稿 33 件入库；`rules/01` SUMMARY 规则节补 ADR-0161 覆盖注；`toc.json` `structure.status=implemented-2026-12-29`；`V1.1` B0 第三读裁定获用户全部批准（`approved-user-ratification`）。机检：`cargo test -p thorndike-core --locked` 通过、`fmt --check`、`clippy` 通过；`fb2 render --check` ok（26 文件／1,372 段）、`check repo` ok、`check summary` 319／319。
* **lane 现状**：V1.1 B0 正式 r04–r06 33 件、共识 1／11（scan 50）、10 页第三读已获批；V1.2 已开、待 6 任务链路试金石；其余 6 lane 已批按关键路径逐路开（V2 先）。B 组有 OCR 记录页 23／50,252＝0.0458%；rev 5 合规页待 B0 台账落地为 11／50,252＝0.0219%。
* **补遗**：V1.1 `kickoff.md` 状态改“已开（2026-12-29）”并追记两门已过；`001-lane-INDEX.md` 加 2026-12-29 追记；本日志追加本条。
* **下一步**：B0 台账闭合（11 页标 `ok`、`baseline/transcription/vol1/` 落台账、ALTO／轮次草稿 lint）；V1.1 B1（底本扫描页 58–72）＋V1.2 试金石并行；V2.1／V2.2 等 6 lane 立计划逐路开；184 条术语候选查证分批送审；ch11 目录误印 errata。

## 2026-12-29（章下细粒度标题独立文件与章目录：ADR-0163）

* **用户裁定**：`zh`、`en`、`ru` 的 `.md` 规则——SUMMARY 章下有更细粒度标题时设独立 `.md`，上级为以章为名的目录（章目录内 `00_章题.md`）；节文件名＝SUMMARY 标题去页码转 slug；存在不同细粒度时以最细粒度为**准**（嵌套镜像层级）；规则＋立即迁移。
* **落地（提交 `528b84b`，已推送）**：新增 `rules/adr/0163-章下细粒度标题独立文件与章目录.md`；`rules/adr/README.md` 补 0162／0163 行；`rules/00-book-project.md` §3.1／3.3／3.6 更新（327 结构 `.md`、15 目录、342 路径）。4 章 17 节（I 2／4、II 59／61）改为章目录＋`00_<English_Title>.md`，节文件 42（en 17／zh 17／ru 8）；三语 SUMMARY 节标题注记行改链接行（en／zh 各 336 链接、ru 35）；`baseline/toc.json` 更新章／节 `path`、`chapter_dir`、`paths_count=342`、`section_files_count=17`；`baseline/ru-sources.json` 第 2／4 章 `dir`／`file` 更新，`fb2 render` 重渲 26 文件／1,372 段。
* **门禁**：`check summary` 336／336 ok；`check repo` ok；`check pages`／`check transcription` ok；`fb2 render --check` ok（matches）；en／zh／ru markdownlint 0 issues；三语 SUMMARY 链接 miss 0。
* **复核补遗**（本次）：`toc.json` `sample_paths` 旧 `02_Plinys_Natural_History.md` 改新路径并增节例；`rules/00` §3.1 树例与 §3.7 节标题行更新；`baseline/README.md` `toc.json` 计数改 327／15／342 并注 ADR-0163；ADR-0160／0161 加修订注；ADR-0163 与 evidence report 的节文件合计数 51→42 勘误；README 补 0162／0163 行；本日志补记。
* **证据**：`specs/001-critical-en-base-text/results/2026-12-29-section-split/report.md`。

## 2026-12-29（卷末索引实测、未列索引建文件、勘误登记与 SUMMARY 生成器：ADR-0164～0167）

* **用户裁定（逐条）**：ADR-0164「先核查物理书目录再讨论 2」；ADR-0165「建文件并入目录」；ADR-0166 出版方自印勘误页按 `printed_erratum` 登记；ADR-0167 SUMMARY 生成器 Rust 化进工具链、`en` 对齐文件 H1、`zh` 保持现状、H1 比对忽略大小写。
* **ADR-0164（`7597513`，已推送）**：以页图逐页实测收口 `unlisted_indices`，`status` 由 `physical_present_verified_partial` 改 `physical_present_verified`，登记十项索引的标题页与起止页锚（印刷页＋PDF 页，对开扫描按 L／R 半页计）；撤销卷三误挂的 BIBLIOGRAPHICAL INDEX；解释卷六 4 本后印本目录末多出的三条索引为后印形态。
* **ADR-0165（`8f9ccdf`，已推送）**：卷三／四／六九本未列索引建 `Indices/` 子目录文件、卷四 `ERRATA AND ADDENDA` 建 `Errata_and_Addenda.md`，并入三语 SUMMARY；`incipit` 中文定名“开篇辞”（候选，`7c637d9` 另提交待术语员登记）；`en/` 正文 `.md` 336 → 346。
* **ADR-0166（`57985ea`，已推送）**：卷四 22 条出版方自印勘误入 `baseline/errata/errata.jsonl` 的 `errata-vol04`，新增 `comparison_type=printed_erratum` 与 `errata_page` 字段及 Schema 校验。
* **ADR-0167（`77144a0`，已推送）**：新增 `thorndike summary build`（`--check` 只读比对、`--lang` 限单语、幂等原子写）；`en` 题去原书编号前缀以对齐文件 H1、`ru` 取文件 H1、`zh` 不变；`check summary` 由 `zh` 扩至三语（727 链接）；H1 比对忽略大小写；`summary-build` 并入 `check all`／`repo`。
* **文档同步（`fbef1ff`／`06b5825`，已推送）**：`AGENTS.md` 硬约束表与工程门禁补 `summary build --check` 及“三语 SUMMARY 禁手改”；`README.md` 由“七项只读判据”改“九项判据”；`check summary` 帮助文字改三语表述。
* **门禁**：`check all` 9 项 ok；`cargo test --locked` 全绿；`clippy -D warnings -D unsafe_code`、`fmt --check`、`cargo deny check`、`cargo doc -D warnings` 全过；本批文档 markdownlint 0 issue。

## 2026-12-29（全量复核补遗：ADR-0168，宪法 v1.3.0 与结构计数复算）

* **用户指令**：「先全量复核补遗」；复核出 7 条问题后用户回复「复核后全部批准」（Q1–Q7）。
* **复核范围与结论**：门禁九项全绿（`sources` 8/8、`summary` 727 链接三语、`quotes` 347 文件 0 issue、`summary-build` matched=3、`toolchain` 0 违例、`junk` 0 unknown、`transcription` 23 台账、`pages` 0 译文标记）；ADR 文件与索引一一对应无悬空；`en`／`zh`／`ru` 三语 SUMMARY 链接与文件逐字 1:1（346／346／35，`Contents_Volume_II.md` 按 §3.1 不入 SUMMARY 系既定口径）。
* **Q1 删除 `ru` 孤儿文件**：`ru/…/02_Plinys_Natural_History/00_Foreword.md` 与 `Book_I/00_Foreword.md` 逐字相同（MD5 均 `b722b012cba97ee9718dcc9f5f4aef84`），系 ADR-0163（`528b84b`）复制而非移动的残留，且不在 `ru/SUMMARY.md` 中；`git rm` 删除。
* **Q2 宪法升 v1.3.0**：第 III 条首句改为「目录结构以 `baseline/toc.json` 为唯一结构事实源，三语 SUMMARY 为 `thorndike summary build` 装配产物、禁手改；`.gitbook.yaml` 的 `summary` 仅表 GitBook 展示入口，不构成第二事实源」；`Version` 1.2.0 → 1.3.0、`Last Amended` 2026-12-29、修订记录增 v1.3.0 条；`rules/00` §3.4 同措辞。
* **Q3／Q5 文档口径**：`specs/001/spec.md` 上位行宪法版本 v1.1.1 → v1.3.0，并把 ADR-0159～0168 补入上位 ADR 清单；`rules/00` §3.7 首条“由脚本自 `toc.json` 生成”改“由 `thorndike summary build` 自 `baseline/toc.json` 确定性生成，禁手改（ADR-0167）”。
* **Q6 结构计数复算门禁**：`thorndike-core/src/summary.rs` 新增 `collect_paths`／`check_structure_counts`／`count_section_files`，`summary build --check` 时复算 `toc.json` 自报的 `paths_count`／`section_files_count`，违规码 `E_TOC_STRUCTURE_MISSING`／`E_TOC_PATHS_COUNT`／`E_TOC_SECTION_FILES`，并入既有 `summary-build` 门禁（不新增 `check` 子命令，项数仍 9）。首次运行即抓到真实漂移：`paths_count` 记 352、实测 351，已改为 351；`section_files_count` 17 复算正确。单测还暴露并修正初稿 `count_section_files` 的重复计数缺陷（同时下钻 `sections` 与遍历全部字段）。新增 6 单测，`summary` 模块 25 → 31。
* **Q4／Q7 记录补登**：`CHANGELOG.md` `[Unreleased] / Added` 补一条 2026-12-29 全批条目（ADR-0159～0168、`summary build`、727 链接、卷四 22 条勘误、宪法 v1.3.0、计数复算）；新建 `rules/adr/0168-宪法单一事实源修订与toc计数复算门禁.md` 并补 `rules/adr/README.md` 索引行；本日志即本条。
* **门禁实测**：`cargo test --locked` **1193 passed／0 failed／48 ignored**；`summary build --check` 三语 matched=3 且 `structure_counts.paths_count` 记／实测均 351、`section_files_count` 均 17；`check all` 9 项 0 error 0 warning；fmt／clippy／deny／doc 全过。
* **证据**：本日志；ADR-0168；`baseline/toc.json`（`paths_count=351`）。

## 2026-12-29（V1.2 批A 三轮直读、第三读裁定与 rounds 判据改造：ADR-0169）

* **用户裁定**：rounds 共识口径采「方案 A 分层共识」；并批准多个子代理用于 OCR 与第三读裁定。
* **批 A 范围**：`vol1_1929_dli` scan 60–66（7 页）× 3 轮＋试金石 scan 60 第 4 轮＝22 份记录；`rounds check` 22/22 全绿 `ok`、0 error。
* **派发纪律与自身纠错**：首轮派发提示误按 `{order,type,text}` 写 blocks（契约为 `{order,kind,lang,lines,text}`），受派子代理照此产出 12 份不合契约记录，被 `rounds check` 正确拦下（`E_ROUNDS_KIND`／`E_ROUNDS_HEAD`）；已写确定性归一脚本 `state/001-lane-V1.2/normalize_rounds.py`（字段映射、页眉页码槽位、页级语言标注、脚注块归属校验），全部记录归一后转绿。
* **判据改造（ADR-0169，`b8f3179`／`e4f0703`／`247d6d0`／`7c906c2`）**：`normalize_compare` 归并跨行断词；`text_diff` 由行下标配对改**词级 LCS**；`bucket_text` 按块类别分桶（正文按序、页边与脚注按集合）；`layout_signature` 精简为页眉三槽／栏数／脚注栏数／页码；`whitespace` 只计数不阻断共识。`rounds` 单测 11 → 14。实测 `wording` 由 48／68／96 降到 3–16。
* **第三读裁定（7 页全数，双路：主会话目视＋子代理像素实测）**：裁定记录 `state/001-lane-V1.2/ruling-pages/ruling_scan00{60..66}.json`。**双路 3 次结论冲突，全部回高倍裁切判定且全部为子代理正确、主会话目视错**：scan 63 页边两句（实为页边提要，非正文句）、scan 63 `55,`（实为逗号非句点）、scan 65 `kamkal`（实为 `kankal`，第三字母单拱 n）。教训写入 ADR-0169：裁定必须窄裁切高倍率，整页目视不可作最终依据。
* **显式清单写回（14 处）**：`apply_explicit_fixes.py` 只做人工确认的精确串替换（词边界、幂等、先备份）。写回项：`Daresy→Daressy`、`déans→décans`、`79-90.→79-90`、`·Sethos→Sethos`（scan 60）；`Tî'i→Ti'i`、`marsuti`／`marsūti`→`marsûti`、`surnably→sumably`（scan 64）；`kamkal→kankal`、`biru→binu`（scan 65）；`Kenntniss→Kenntnis`、`Assyr-Babyl→Assyr.-Babyl`（scan 66）。写回后逐项核对「错误串已消失、正确串齐备、无误伤」（总体积差 18 字节＝14 处长度净变化）。
* **事故（已修复并留痕）**：曾实现「从裁定文本自动抽取变体→正确读法」的全文替换，在 scan 63 把裁定里的对照项 `king.²`／`practiced.³`／`rite.⁴` 误当候选变体、替换为 `element.”¹`（同块 4 处重复）；`rounds check` 不报错（替换后仍合法），是人工核对差异未按预期下降时才发现。已用 `fix_scan63_corruption.py` 按原印词序精确回改，三轮恢复四串各一次；并**停用自动抽取**，改为显式清单。
* **未决项（需用户裁定）**：合并行断词。各轮对行结构无共识（scan 63 `lines` r01=4 vs r03=41；scan 65 24 vs 40；scan 66 3 vs 36），合并行轮次把原书折行压成一行、断词写作 `intro-duced`，保留行轮次写作 `intro-\ndued`。后者违反 §3.2-3「lines 逐条对应原书印刷行」但没有比较器能安全归并（与真复合词 `Tigris-Euphrates` 无法从字符串区分）。实测 40 对断词词对（`extract_hyphen_pairs.py` 已提取）。三种处置（A 重做行结构／B 借词对清单归并／C 接受为永久待决）待裁。
* **门禁实测**：`check all` 9 项 0 error 0 warning；`cargo test --locked` 1193＋322＋9 等全过 0 失败；`rounds check` 22/22；fmt／clippy（`-D warnings -D unsafe_code`）通过；本批 ADR 与记录 markdownlint 0 issue。
* **证据**：`results/001-lane-V1.2/2026-12-29-batch-a-third-read.md`、`state/001-lane-V1.2/ruling-pages/ruling_scan00{60..66}.json`、`baseline/transcription/vol1/md-draft/en/_rounds/vol1_1929_dli/rounds-compare.jsonl`、ADR-0169。

## 2026-12-30（V1.2 批A 方案 A 执行与共识首次达成：ADR-0169 续）

* **用户裁定**：合并行断词处置采**方案 A**（重做行结构）。
* **第一步 重做四轮**（scan 61／63／65／66，派发提示强制「`lines` 每元素＝原书一行印刷文字」）：四页 body 行数 23／13／22／17，行结构合规，`rounds check` 4/4 绿。重做轮落 `state/001-lane-V1.2/redo-v2/vol1_1929_dli/`。
* **第二步 按既有裁定校正重做轮**（`fix_redo_v2.py`，显式清单＋fail-closed）：两条期望命中未达被正确拦下（实际文本为不带前缀的 `cribed`／`stances`，断词跨行所致），未作猜测。
* **第三步 并入比较后发现差异反增**（scan 61 `punctuation` 3→6、`wording` 0→7）。**根因查明**：不是 r05 文字错，而是**块归属与块切分在前三轮未同步**——前三轮把页边提要混在 `body`、脚注切分粒度不同。此结论已记入 ADR-0169：凡重做一轮并入比较，须先统一全部轮次的块归属与切分口径。
* **第四步 按该教训统一全部轮次**（只做形态归一或按裁定校正，不改字词）：①页边提要按清单归位（61 各 2 块、63／64／65／66 各 1）并统一为逐印刷行；②`lead- ing` → `lead-ing` 等断词形态统一；③按裁定校正 scan 61 `,Semitic` 与 4 处误加前导句点、scan 60 补 `F.`、scan 63 `pre-cribed`→`pre-scribed`、scan 65 按 800 dpi 裁定定 ² `Zimmern, Beiträge`／³ `Ibid., p. 161.`（r01 正确）、scan 66 `Rossey`→`Fossey`（900 dpi 确认）；④比较器 `bucket_text` 对页边／脚注增 `collapse_ws`（折叠块内折行，与断词归并同类）。
* **成果**：`rounds compare` 的 `consensus_pages` 由 **0 → 2**（scan 60、61 达成共识，`status=consensus`）；其余 5 页剩余差异由 48／68／96 级降至 **1–3 处**，且均为可逐条裁定的真实项（非形态噪声）。`rounds` 单测 14 → 15（新增 `collapse_ws_folds_inner_whitespace`）。
* **关键裁定（本轮新增，均有高倍裁切依据）**：scan 65 脚注序为 ¹ Jastrow／² Zimmern, Beiträge, p. 173／³ Ibid., p. 161／⁴ Fossey, p. 399（800 dpi 左栏＋右栏双裁切确认，r01 正确）；scan 66 脚注 1 为 `Fossey, p. 83.`（900 dpi 确认 F 非 R）。
* **门禁实测**：`check repo` 0 error；`rounds check` 26/26 全绿；`rounds` 单测 15 项；fmt／clippy（`-D warnings -D unsafe_code`）通过。
* **残留**：scan 62／63／64／65／66 各 1–3 处差异待逐条裁定或补轮。
* **证据**：`baseline/transcription/vol1/md-draft/en/_rounds/vol1_1929_dli/rounds-compare.jsonl`（`consensus_pages=2`）、`state/001-lane-V1.2/redo-v2/assessment.json`、`state/001-lane-V1.2/crops/s65_fn_left_800.png`／`s65_footnotes_800.png`／`s66_fn1_900.png`、ADR-0169。

## 2026-12-30（Q1–Q6 全批执行：比较器／ALTO／fb2／errata／D-24／V1.2 重做）

* **用户授权**：用户 2026-12-30 "全部批准，今天全修"（Q1 A／Q2 A／Q3 B 轻量版／Q4 A／Q5 A／Q6 A；另批"比较器立即修"）。
* **比较器假共识修复**（ADR-0169 追加）：`compare_page` 由单向差集 `other.difference(&base)`＋`BTreeSet` 改**多重集双向对称差**（`Buckets` 改 `BTreeMap<String,usize>`、新增 `multiset_sym_diff`）；`differences` 增 `margin`／`footnote` 分项，`diff_counts` 保留原始层计数。三最小夹具由 `consensus:true` 转正确报错，阴性对照仍共识；`rounds` 单测 14→26。
* **判据层形态归一**（同批）：新增 `fold_space_before_superscript`（印本自身上标空白不一致：p.14 `magic.¹` vs p.15 `zation ¹`）与 `fold_apostrophes`（直／弯撇，仅两侧皆字母的 U+2019）；各配单测，原始记录不改。
* **ALTO 配置档**：补 `Page@WIDTH/HEIGHT`（4.4 XSD 为 optional、NDNP v1.20 必填；取严，缺则 `W_ROUNDS_PAGE_SIZE`）与 `HPOS/VPOS/WIDTH/HEIGHT`（`bbox`／`line_bbox` 合法才输出，非法整段省略）；导出件用官方 `alto-4-4.xsd` 真实校验 **VALID**；4 新单测。
* **fb2 复绿**（ADR-0170）：`foreword_path()` 由章子目录改落**编目录**；重渲 `ru/` 与 `ru-paragraphs.jsonl`（4 行断链修）；新增 `CheckWhat::Fb2` 并入 `check all`／`repo`（CI 经 `check repo` 覆盖），未显式 `--registry` 且登记缺失时跳过；3 单测＋阴性对照能拦 `E_FB2_DRIFT`；J1–J3 改判“部分完成”。
* **勘误契约同源**（ADR-0171）：`errata.schema.json` 为单一事实源，`errata.rs` 七项同源核对（`E_ERRATA_SCHEMA_DRIFT`／`E_ERRATA_SCHEMA_MISSING`）；修 schema `record_only` 枚举（依契约 §2 第 23 行增 `slip_typo`），E-1001 转合规（36/36）；ADR-0149 三字段 `adjudicator`／`second_read`／`escalation` 全链落地（schema 5 条件分支／契约／spec §3.4／任务书／工具校验／人读表“裁定主体”列）；5 新单测。
* **D-24 撤销 D-20**：卷四 1934 初印对开扫描页 139 右半（印刷 p.261）实证整页 90° 旋转排表 `TABULA DE PROPORTIONE ORDINIS UNIVERSORUM`（四行八栏拉丁层级矩阵），同页脚注 32 印 `For the chart see opposite page`；L1 重开、L2–L4 恢复随 B／E／F；表结构草案存 `results/2026-12-30-vol4-p261-table/content-draft.jsonl`（**不入 `baseline/transcription/`**，因卷四 lane 未开工、无 `en/` 页锚，置入受校验目录会触发 `E_LAYOUT_NO_PAGE`／`E_TR_LEDGER_MARKER`）；`content check` 增 `pending` 表格免 `render_locator`。
* **V1.2 批 A 作废重做**（`spec.md` §7-4）：旧 staging 30 份零 R-17 元数据、p.16→p.17 跨页续注（`as-`＋`cribed`）被拆为 `footnote`／`body`；重做 7 页×3 轮＝21 份，`_sources/ocr/vol1_1929_dli/rounds/`，`rounds check` **21/21 ok**，`rounds compare` **7/7 全页共识、`diff_counts` 全空**。七项高倍裁定（`Mitteil.`／**`Ilehn`**／`p. 296`／`Ibid,`／`Assyr.-Babyl.`／**`kamkal`**／`Semitic.`），其中**三处推翻既有裁定**：`kamkal`（旧裁 `kankal`）、`Semitic.`（旧裁 `,Semitic`）、`Ilehn`（两读按常识改 `Hehn` 属违照录）。证据 `results/2026-12-30-v12-batch-a-void-and-redo.md`。
* **建“已批裁定勘误清单”**（`results/2026-12-30-approved-rulings-errata-list.md`）：7 条待核准（`fn7-2` 伪脚注、`Budge pp. xi`、`Chaldæan`／`Aegypter`、`Havell`／`Jevons` 等），E0 前逐条回页图核准。
* **新规格**：`specs/088-rounds-write-and-ledger-rustify/`（轮次写入与台账修复 Rust 化：lane-scope／元数据／ALTO XSD 三门＋跨页续注与脚注切分两谓词）。
* **门禁**：`check all` **十项全绿**（新增 `fb2`）；`check repo` 绿；`cargo test --locked` 全绿（thorndike-core 347＋集成 15）；`clippy -D warnings -D unsafe_code` 绿；`fmt --check` 绿；`cargo deny check` 四类 ok；`summary build --check` 三语匹配＋`paths_count 351`／`section_files_count 17` 一致；`errata check --shards` 36 条／`schema_checks 7` 绿；`check toolchain` 绿。
* **边界**：未改 `en/`／`zh/`／`ru/` 正文；`_sources/`／`state/` 不入库；卷四表台账草案移出受校验目录。

## 2026-12-31（子代理规则去上限化与 ADR-0176 落地：R1–R14）

* **用户裁定**：2026-12-31 逐条批准 R1–R14；四问口径＝仅取消数字上限（保留 ADR-0034 默认禁止与期间性授权框架）、保留独立性下限、期限保留 2027-03-31 复评、`batch-log.jsonl` 为准＋`batch-log.md` 由 `thorndike lane log render` 生成；提交方式分步提交并推送。
* **规则**：新立 `rules/adr/0176-子代理授权总则与去上限化.md`；ADR-0143／0147／0149／0159 加修订注（旧数字上限与“配额”措辞改读，原文保留）；`rules/06-governance.md` §子代理禁用增“现行期间性授权”表；`rules/README.md` 快速判例与标准表（cited 104）；`AGENTS.md` 硬约束速览增“子代理”行。
* **状态源**：`specs/001-critical-en-base-text/results/lane-phase.json`（schema `thorndike-lane-phase/v1`，`phase=active`，`expires_at=2027-03-31T23:59:59+08:00`，history 自 2026-12-23 起；`sep check layout` 要求规格根不得放 JSON，故落 `results/`）。
* **工具**：`thorndike-core/src/lane.rs` 增 `lane log event`（`subagent`／`violation` 结构化事件，必填字段校验）与 `lane log render [--check]`（确定性生成 `batch-log.md`，append/event 自动重渲染）；新增 `thorndike-core/src/checks/subagent_policy.rs` 与 `CheckWhat::SubagentPolicy`（`check subagent-policy` 并入 `check repo`／`check all`；错误码 `E_SUBAGENT_PHASE`／`APPROVAL`／`VIOLATION`／`RENDER`，告警 `W_SUBAGENT_PHASE_EXPIRED`）；新增 9 项测试（8 单测＋lane event/render 往返）及 CLI 夹具更新。
* **台账回填**：V1.1 旧手写 `batch-log.md` 移存 `batch-B0-detail.md`，回填 3 条 `subagent` 事件（r01–r03 33／r04 11／r05–r06 22，共 66 次，`reconstructed=true`）；V1.2 回填 2 条（旧批 30 份 staging 作废＋2026-12-30 重做 21 次调用，`reconstructed=true`）；两 lane `batch-log.md` 由工具生成（链尾：V1.1 `2085af9d…`、V1.2 `c71458e8…`）。
* **规格同步**：`spec.md` 与 `ren-wu-shu-001.md` 升 rev 14；清理旧“成对调用 OCR1／OCR2（至多 10 对）”表述为现行口径；承办行、§2.3 0a、R-17、B 组第 4 条同步。
* **标准**：`rules/standards.json` 增 `cited` C106（OWASP AISVS 1.01）与 `deviations` V07（不设子代理个数上限的显式偏离，补偿控制见 ADR-0176）；`sep check standards` 4/4、`standards-table` ok、`layout` ok。
* **门禁实测**：`cargo test --locked -p thorndike-core` 通过（lib 373 passed／1 ignored＋集成 15 passed）；`cargo fmt --all -- --check` 通过；`clippy --all-targets --locked -- -D warnings -D unsafe_code` 通过；`cargo deny check` 四类 ok；`cargo llvm-cov -p thorndike-core --fail-under-lines 90` 通过；`thorndike check repo` ok（0 error，1 既有 warning `W_TR_LEDGER_PRE_EN`）；`thorndike check all` ok（11 项含 `subagent-policy`，58 本底本／对校全验）；`json_validity` 通过。
* **证据**：`results/2026-12-31-subagent-policy-adr-0176.md`、`results/lane-phase.json`、`results/001-lane-V1.1/{batch-log.jsonl,batch-log.md,batch-B0-detail.md}`、`results/001-lane-V1.2/{batch-log.jsonl,batch-log.md}`、ADR-0176。

## 2027-01-01（已批裁定勘误清单 7 条核准落地：R-01～R-07）

* **用户授权**：2026-12-30 Q3“B 的轻量版”既有授权＋2027-01-01“复核后执行全部建议”。主会话单干（零子代理），只用 PyMuPDF `get_pixmap` 从 `_sources/clean/`（无文字层活动正本）渲染页图裁片＋最近邻像素放大，由主会话 ViewImage 目视读字，未读文本层、未跑 OCR／本地模型。
* **核准结论与落地**：① R-01：`fn7-2` 系 r05／r06 幻觉拆注误导第三读的共同误读（印本仅 `¹` 一条、第二段无序号），删 `_sources/ocr/vol1_1923_umich/layout.jsonl` 的 `fn7-2` 并更正第三读 `.md`/`.json`（保留 `original_ruling`），`en/` 与 `baseline/transcription/vol1/` 原本即单 `fn7-1` 不改；② R-02：`² Budge, pp. xi, 170-1.`（短横 `-`）读法成立、原书自带 `¹`–`⁷` 非人为顺延、`en/` 原本不缺注；连带核准 `Holmes`（非 `Holmès`）、`Material,`（非句点）及 `1914.`（1923 句点）vs `1914,`（1929 逗号）真实异文，按 D-16 改 `en/` 为 `1914, 34 pp.`（`E-1008`）；③ R-03：`Chaldean` 成立不改；④ R-04：p.7 `Ægypten`／`Ægypter`、p.10 `Ægypter`（均 `Æ` U+00C6）及连带 p.9 `Altægyptischen`、p.11 `ægypt.`／`Palæopathology`（均 `æ` U+00E6）两印同读，`en/` 精确改 6 词形（`E-1002`–`E-1007`），对照 `formulae` 确为分写 `ae` 不改，原清单“p.71”坐标笔误澄清为 p.7；⑤ R-05：两本 1941 印本均作 `The Aristotelians:`，`en/` 卷六补 `s`（`E-6001`）；⑥ R-06：600 dpi 确认 `E. B. Havell` 与短横 `-`（非 en dash），改本地 `preview_v1.md`／`preview_v8.md` 共 4 处 `–`→`-` 并补记 `2026-12-18-trial-stones.md`；⑦ R-07：两印均 `pp. 29-51.`，原裁定成立，澄清唯一位置为 p.7（scan 53）非 p.10。
* **分片与生成物**：`errata-vol01` +7、`errata-vol06` 首条 +1（36→44），`errata.jsonl`／`errata.md` 由 `thorndike errata render --merge` 装配未手改。
* **不可改写边界**：r04–r06 原始轮次 JSON、`md-draft` 轮次稿、`zh/`、TBX、`copy-registry.json` 均未改。复跑发现 088 T-2 对 V1.1 12-29 旧批 33 件轮次追溯报 `E_ROUNDS_META`（仅含 3/5 R-17 字段）及 r04 `scan_0056` 自带 `E_ROUNDS_FN_SPLIT`（6 块 vs `layout.footnotes` 7 键），属存量历史批次与 T-2 判据衔接问题，已登记于 `results/2027-01-01-approved-rulings-verification.md` §3.2 待后续裁定，未擅自改写原件或放宽判据。
* **门禁**：`check all` exit 0（0 error，预期 `W_TR_LEDGER_PRE_EN` 与上游超前提示 `W_TB_SYNC_UPSTREAM_AHEAD` 两条非阻断告警）；`errata` 四连检全 0；`en` 0.25.0 硬门 lint 346 文件 0 issue；本批 6 份改动文档定点 0.25.0 lint 0 issue；25 件裁片哈希与入库清单 `results/2027-01-01-approved-rulings-crops.json` 100% 一致。
* **并发纪律**：工作期间有并发会话改动 `rules/reference/translation-methodology/**`（含新增未跟踪文件），一律不读改、不暂存、不提交；本批只显式暂存本批文件。证据：`results/2027-01-01-approved-rulings-verification.md`、`results/2027-01-01-approved-rulings-crops.json`、更新后的 `results/2026-12-30-approved-rulings-errata-list.md`。

## 2027-01-01（执行补遗：J1–J3 回填完成、L 组与断词 40 对口径收口；不升 rev 号）

* **J1–J3 回填**：按 ADR-0170 条 4 与 `results/2026-12-30-j1-j3-status-and-fb2-fix.md` 条件（修复提交已入库并推送 `origin/main` 后，在后续提交回填完成）。2027-01-01 实测 `fb2 render --check` exit 0（`matches: true`、`files: 26`、`paragraphs: 1372`、0 error），`fb2` 已在 `check all`／`repo` 门内。故将 J1、J2、J3 三节点由“部分完成”回填“完成”，节点总数 72 不变、已完成 **20 → 23**（原 20＝A1–A6＋G1、G3＋B0＋C0＋H1–H6＋I1＋K1–K3）。同步 `spec.md`／`plan.md`／`tasks.md`／`ren-wu-shu-001.md`／`AGENTS.md`／`specs/README.md`／`CHANGELOG.md`；rev 保持 14，记“2027-01-01 执行补遗”。
* **L1／L2–L4 不伪标完成**：L1 验收缺 ≥4 页真实页 ≥3 轮试金石（现仅合成夹具＋卷四 p.261 单页 `pending` 台账），维持“重开”；L2–L4 按 D-24 恢复随 B／E／F 执行，B／E／F 远未闭合，维持“待执行（随 B／E／F）”。用户提示第 4 条把 ADR-0170 专属于 J1–J3 的“复绿回填”扩及 L2–L4 属口径混淆，已书面说明不执行虚假勾选。清理 `AGENTS.md`、`specs/README.md`、`tasks.md` B1–B8 行中残留 D-20“L1 已收口／L2–L4 无对象”，给两份 12-24 L1 报告加撤销横幅，给两 lane `kickoff.md`／`transcription-plan.md`／`001-lane-INDEX.md` 加 D-24 追记并**废止“正常页预填 `content_status="not_applicable"`”指令**（消除 R-20 静默漏表风险）。顺带核实 `AGENTS.md` 旧“仍后置”列表中的 `--dry-run` 与 `content.rs` 非测试区 unwrap 已在 ADR-0175 落地，一并更正。
* **待用户裁定 1 项（本批不改 R-26）**：L1 lane 放行门在 R-26／`tasks.md`（“K2＋L1 双门／未过 L1 不得开 lane”）与 `plan.md` §1 表 1.9 行／§2.7／§9.3／§10.6 及 `spec.md` §1.4（“K2 全绿即开 lane、L1 随 lane 补做”）之间自相矛盾。已整理 A／B 两方案写入 `results/2027-01-01-backfill-and-hyphen-closure.md` §3 提请用户裁定。
* **断词 40 对销案**：核实 40 对全部来自已按 Q2-A 作废的旧批，用户 12-30 已裁方案 A（重做行结构）并完成重做；现行 21 份重做记录各页三轮 `body` `lines` 行数序列逐一相等，`rounds check --require-r17` exit 0，`compare` 7/7 `consensus` 且 `diff_counts` 全 `{}`。ADR-0169 追加销案补记（`normalize_compare` 不合并无空白连字符的保护逻辑不变），用 `thorndike rounds compare` 确定性重生成 git 跟踪的旧 `md-draft/en/_rounds/vol1_1929_dli/rounds-compare.jsonl`（消除 12-29 旧假差异输出），并给已作废的 `results/001-lane-V1.2/2026-12-29-batch-a-third-read.md` 加作废横幅。逐轮 Markdown 未入 `md-draft` 属 `rounds` 无 Markdown 导出子命令的职能缺口，如实列入 088 T-4 台账，不混称完成。
* **门禁**：`check all` 完整复跑 exit 0（0 error）；`check repo`／`check doc-size`／`sep check layout` 均 exit 0；新建收口报告定点 0.25.0 markdownlint 0 issue；`zh/` diff 为空。证据：`results/2027-01-01-backfill-and-hyphen-closure.md`、ADR-0169 销案补记。

## 2027-01-01（088 T-4 尾项可逆隔离、T-1 写一次保护与 V1.2 重做批原始性核查更正：ADR-0186）

* **起因**：承接用户“复核后执行全部建议”第 1 项（T-4 尾项 16 个 `state/` lane 本地 Python 脚本）。主会话先只读审读全部 16 脚本源码，再执行处置。
* **两颗地雷脚本查明**：`apply_explicit_fixes.py` 硬编码 `(65, "kamkal", "kankal")`（与 1600 dpi 证实的 `kamkal` 相反，误跑会改坏正确文本）；`build_ledger.py` 第 44 行硬编码伪脚注 `fn7-2`（误跑会复活 R-01 刚删掉的伪脚注）。另有 `normalize_sup.py`／`normalize_body_sup.py` 代码直接覆写 `_sources/ocr/.../rounds/*.json` 并用 Python 重算 `output_sha256`。
* **未直接硬删的理由与可逆隔离**：ADR-0173 决策 6 规定 `state/` 30 天保留期内文件不动（16 件均为 12-29／30 生成，仅 2–3 天），`lane-phase.json` 仍 `phase=active`（V1.1／V1.2 未归档），且 `md_rounds.py`（逐轮 Markdown 投影）等职能未 Rust 化。故用同卷 `os.rename` 将 16 件原子移入 `state/_quarantine/088-t4-2027-01-01/<原相对路径>.py.quarantined`，16/16 移动前后 SHA-256 完全相同、字节数与 mtime 保留；两 lane 目录 `.py` 由 16 → **0**，两 lane `results/` 目录 `python|.py` 检索均为 **0**。`sep clean --check --strict` 前后均 exit 0。T-4 验收谓词由字面全 `state/` 收敛到两个目标 lane 目录（根 `state/` 29 个非 088 早期 `.py` 未触碰）。物理删除四前置与恢复 PowerShell 命令入 `specs/088-rounds-write-and-ledger-rustify/results/2027-01-01-t4-quarantine-manifest.json`。
* **V1.2 重做批原始性核查（只读，未改轮次）**：对 `raw/`（21 份子代理盲读原始输出）与现行 `rounds/`（21 份）逐行比对：① `raw/` 21/21 全缺 R-17 五字段，现行 `rounds/` 的 `session_id`（全批 1 个值）、`model`（1 个）、`created_at`（全为常量 `2026-12-30T02:14:14Z`）均由 `apply_v12_rulings.py` 硬编码统一盖写，三轮独立会话在元数据上不可区分；② 共 **158 行**文字差异（结构／行数未变）：裁定 7 行＋裁定加空格 1 行＋上标空格直接写盘 146 行＋清单外补改 4 行（`79-90.`、`kamkal`、`Assyr.-`、`Ibid,`；主会话补做 600 dpi 页图核证 `79-90.` 与 `Assyr.-` 亦合印本，四处方向均对），与重做报告 §4“不改原始记录”矛盾；③ 未改 `raw/` 跑现行 `rounds compare` 得 **0/7 共识（7 页全 `needs_extra_round`）**，改写后 `rounds/` 才 7/7——现行“7/7”属裁定归一后一致，非 R-17 独立盲读原生共识。依既有 R-17（`spec.md` §2.3 0a）与 `2026-12-30-001-full-audit.md` M-6-3，将 V1.2 `vol1_1929_dli` scan 60–66 这 7 页恢复为**“待用户按 R-17 裁定”，不得标 `ok`**（本批同时补正 `AGENTS.md`、ADR-0169 补记、001 补遗报告、12-30 重做报告 §8 更正节中先前未加限定的 7/7 表述；`baseline/transcription/` 正本原未含这 7 页，未被污染）。40 对合并行断词在**行结构层面**确已由方案 A 重做消除（行数未变且三轮一致），断词行结构销案维持。
* **原始证据保全与哈希冻结**：`raw/` 21 份在 `state/` 原处保留不动，另逐字节复制至 `_sources/ocr/vol1_1929_dli/raw-redo-2026-12-30/`（防 `state/` 30 天清理，21/21 哈希一致）；42 份当前 SHA-256 冻结于 `specs/088-rounds-write-and-ledger-rustify/results/2027-01-01-v12-raw-and-rounds-sha256.json`，158 行逐行全表于 `results/2027-01-01-v12-redo-raw-vs-final-diff.json`。
* **工具层硬修（ADR-0186，纯 Rust）**：`thorndike-core/src/rounds.rs` `write_cmd` 增写一次保护——目标已存在且同字节则幂等返回 `written:false, unchanged:true` 不写盘；异字节返回 `ok:false`（exit 1）＋`E_ROUNDS_OVERWRITE`、`written:false`，原字节不动（须递增 `round` 号）。新增单测 `write_gate_refuses_overwrite_and_keeps_idempotent_replay` 与带标签临时根助手；`thorndike-core/README.md` 同步。
* **门禁实测**：`rounds` 模块单测 **29 passed / 0 failed**；`cargo clippy --all-targets --locked -- -D warnings -D unsafe_code` 通过；`cargo fmt --all -- --check` 通过；CI 同款 `cargo llvm-cov --locked --workspace --exclude sep-core --ignore-filename-regex 'sep-core' ... --fail-under-lines 90` **exit 0**（全测试通过，行覆盖 **91.12%**，LF 23,873／LH 21,752，新守卫逻辑行命中 >0）；`sep clean --check --strict` exit 0。`cargo test --locked --workspace` **exit 0**（全工作区 0 failed）；`check all` **exit 0**（0 error；告警仅 `W_TR_LEDGER_PRE_EN` 与 `W_TB_SYNC_UPSTREAM_AHEAD`）；`check repo`／`sep check layout`／`sep clean --check --strict` 均 exit 0；`rounds write` 写一次保护在 `state/cli-e2e-overwrite/` 沙箱以重建 release 二进制三连测通过（首写 `written:true` exit 0；同字节重放 `unchanged:true` exit 0；改 1 字段 `E_ROUNDS_OVERWRITE` exit 1 且文件哈希写前写后同）；本批新增文档定点 0.25.0 markdownlint 0 issue；`zh/` 无改动。
* **待用户裁定**：① V1.2 7 页是否按 R-17 批准归一后工作读数（A 批准并留 `raw/` 见证＋独立裁定清单；B 不批准、按 `rounds write` 新 `round` 号重跑再裁）；② 是否豁免 T-4 纯废止类隔离脚本的 30 天物理删除保留期（默认不豁免），及是否立项 Rust 逐轮 Markdown 导出命令。

## 2027-01-02 用户“批准所有建议”落实（D-25；ADR-0187～0189；rev 15）

* **授权**：用户 2027-01-02“批准所有建议”——采纳 L1 放行门建议 A、V1.2 七页选项 A、T-4 保留期不豁免并立项 `rounds markdown`；登记为 D-25。
* **ADR-0187（L1 放行门口径统一，commit `fb472f2`）**：卷级 lane 唯以 K2 全绿为门；L1 契约／Schema／工具为 lane 前置（已就位）；真实页试金石随 lane 首遇内容形态页补做，补做前内容形态页 `content_status` 不得标 `ok`、不得入 E。同步修订任务书 R-26、§4 第 3 条、B 组依赖行、`tasks.md` L1 行与“双前置门”句、`plan.md` 头部／表 1.9／§2 第 7 条／§9 第 3 条、`spec.md` §1.4 与 D-25，四件套升 rev 15。
* **ADR-0188（V1.2 七页按 R-17 裁定批准，commit `0f04dd4`）**：`vol1_1929_dli` scan 60–66（印刷 p.14–20）归一后工作读数经用户按 R-17 批准为已裁定工作底本；建独立裁定清单 `results/001-lane-V1.2/2027-01-02-batch-a-user-adjudication.{json,md}`（7 项裁定、4 处清单外补改、158 行差异、`raw/` 见证、元数据缺陷留档）；明示非独立盲读三轮天然一致；`rounds/` 与 `raw/` 42 件哈希复核未变，冻结不改。
* **ADR-0189（`rounds markdown`，commit `c2bc9f7`）**：`thorndike rounds markdown`（`--out`／`--batch`／`--check`；落点 `<out>/<copy_id>/r<RR>/<scan:%04d>.md`；同字节幂等、漂移 `E_ROUNDS_MD_DRIFT`；2 项新单测，rounds 单测 29→31）；V1.1 33 份 `--check` 逐字节一致；生成 V1.2 21 份入 `md-draft`；en 剖面 lint 54 文件 0 issue；T-4 保留期不豁免（隔离维持）。
* **门禁真跑**：`fmt --check`、`clippy -D warnings -D unsafe_code` 通过；`cargo test --locked --workspace` 0 failed（2058 passed 汇总）；`cargo llvm-cov ... --fail-under-lines 90` exit 0（行覆盖 **91.13%**，LH 21,986／LF 24,126）；`check all` exit 0（0 error，告警 `W_TR_LEDGER_PRE_EN`／`W_TB_SYNC_UPSTREAM_AHEAD`）；`check repo`／`sep check layout`／`sep clean --check --strict` 均 exit 0；`rounds check` 21/21；新增／改动文档 0.25.0 定点 lint 0 issue（既有存量例外见 088 报告）。
* **证据**：ADR-0187／0188／0189、`results/001-lane-V1.2/2027-01-02-batch-a-user-adjudication.*`、`specs/088/.../results/2027-01-01-t4-tail-and-raw-audit.md` §5。
