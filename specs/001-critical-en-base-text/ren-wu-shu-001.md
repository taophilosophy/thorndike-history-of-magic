# 001 任务书：多版本直读转写与 `en/` 学术底本建立

* 出单：2026-12-16（用户指令）；编号：`specs/001-critical-en-base-text`
* **状态**：rev 1 立项；**本轮只交付立项包与 Lean 证明，不执行逐页转写**；任务组 B–G 须经用户批准后按批执行
* 正本关系：本文件是任务正文与操作规则；`spec.md` 管方向、需求与验收定义；`plan.md` 管顺序与回退；`tasks.md` 是任务勾选摘要；`execution-log.md` 记执行证据。冲突时以本文件任务定义与 `rules/00-book-project.md` 为准
* 上位与依据：宪法、`rules/00-book-project.md`、`02`、`04`、`07`、`08`、`09`；`baseline/sources.json`；`_sources/alt/manifest.csv`；`_sources/audit/baseline_verification-2026-12-16.md`；2026-12-16 用户四项裁定（`spec.md` §0.2）
* 承办：主会话（ADR-0034 主代理单干，不派子代理）

## 0 使用规则

### 0.1 状态词

| 词 | 含义 |
| -- | ---- |
| 待执行 | 尚未开工；输入与验收明确 |
| 执行中 | 已开工未达验收，须列已完成量与剩余量 |
| 部分完成 | 有产物但验收未全过；列剩余项 |
| 待裁 | 依赖用户裁定；未裁前只做只读准备 |
| 留项 | 经 ADR/用户批准保留，不计完成；写复评条件 |
| 完成 | 验收全部通过且证据可复核；不以“已运行/已提交”代替 |

### 0.2 证据规则

1. 每个任务完成时在 `specs/001-critical-en-base-text/results/` 留：执行日期、输入哈希、命令或操作说明、输出摘要、文件路径与计数。
2. 计数须给口径与命令：副本数、页数、已转写页数、差异数、裁定数、未裁定数、lint 计数等；不引用旧报告数字。
3. 自报完成须可独立复算（F 组）；主会话以外的独立会话或用户抽核方为独立复算。
4. 不得手改 `baseline/sources.json`、`baseline/transcription/` 已有台账、`en/` 既有文件；涉及这些路径的写入须按批批准并留 diff。
5. 写入 `en/` 只能由已裁定读法装配；不得以“先写后改”的方式把未裁定内容落到正本。

### 0.3 任务组与依赖

| 组 | 名称 | 任务 | 依赖 |
| -- | ---- | ---- | ---- |
| A | 立项、基准与 Lean 证明 | A1–A4 | 无 |
| B | 逐副本全页转写（会话模型直读） | B1–B8 | A 组；B1–B8 可按卷串行/分批 |
| C | 页级对齐与版本比较 | C1–C8 | 对应卷 B 完成 |
| D | 异文逐条裁定 | D1–D10 | 对应卷 C 完成 |
| E | `en/` 正本装配 | E1–E9 | 对应卷 D 完成且 E9 门禁 |
| F | 验收、复算与收口 | F1–F5 | B–E 全部 |
| G | 登记维护与台账同步 | G1–G2 | 与 E 同批或另行批准 |

## 1 铁律（任何组不得违反）

| 编号 | 铁律 |
| ---- | ---- |
| R-01 | **禁止任何本地大模型行为**：不部署、不调用、不下载本地/离线 LLM 或其权重；不把任何本机模型用于 OCR、辨识、补全、翻译或裁定 |
| R-02 | **禁止使用本机资源进行 OCR**：不得运行 Tesseract、PaddleOCR、ABBYY、EasyOCR、Kraken 等 OCR 引擎或脚本；不得读取 PDF 内嵌文本层、IA `_djvu.txt`、Gutenberg、前次 OCR 结果作为底稿、候选或裁定依据 |
| R-03 | **会话模型直通**：所有文字辨读、转写、对照、裁定、译文均须由当前会话模型直接读取扫描页图完成；页图渲染（非 OCR）与哈希、页数、diff 统计属允许的本机机械操作 |
| R-04 | **禁止下载离线模型**：不得为 OCR/语言任务下载任何本地模型权重或运行环境；Lean 证明工具链不属此列（已获用户选择 Lean 4 形式化） |
| R-05 | **中文翻译冻结**：除用户明确批准，禁止一切 `zh/` 翻译、改写、补译；本轮及 B–F 组不得写入 `zh/` |
| R-06 | **43 本全量**：8 底本＋35 `alt` 副本全部转写对照；ABBYY 5 个与 calibre 电子书不纳入；不得先筛后弃 |
| R-07 | **底本为准、逐条裁定**：卷 I–II 以 1929 订正二印、卷 III–VIII 以初版初印为文字基准；每处差异逐条定性裁定，禁止多数票、抽样代替、批量套改 |
| R-08 | **原样存真、不静默改字**：原书拼写/标点/误植照录并登记；不确定用 `[unclear]`/`[?]` 并挂起，不得猜补 |
| R-09 | **纯洁 `en/`**：正本仅原文与规定标记；无中文、无译注、无 OCR 噪声、无未裁定异文；markdownlint 只读全绿，不得放宽规则或对 `en/` 运行 `--fix` |
| R-10 | **入库边界**：PDF 与逐副本中间产物留 `_sources/`，不入 Git；Git 只收规则内的台账、裁定记录与正本 Markdown |
| R-11 | **可追溯**：每条裁定与每次批次记录来源副本、扫描页、印刷页、页图位置、会话批次与时间；不得无证据断言 |

## 2 五要素（ADR-0039 / 治理要求）

| 要素 | 本任务书落地 |
| ---- | ------------ |
| 作废条件 | 用户裁定停止或缩范围；R-01–R-04 任一条被放宽/违反；权威本不可得致无法逐条裁定；规则修订改变 `en/` 体例 |
| 基准钉 | 43 个 PDF 的 SHA-256（`baseline/sources.json`＋`_sources/alt/manifest.csv`）、`rules/` 与 `.markdownlint-cli2.jsonc` 哈希、Lean `v4.37.0`、开工时 `git rev-parse HEAD` |
| 试金石 | B 组开工前选 3 页（卷 I 含脚注/边注页、卷 III 低清页、卷 VIII 低清页）由会话直读转写并对照，验证格式/台账/lint 可行性；试金石不替代全量 |
| 独立复算 | F 组由非本批次执行会话或用户抽核：副本覆盖率、页覆盖率、差异定性闭合率、裁定记录、lint 与 Lean 重编译 |
| 归因登记 | 发现错漏须归因到扫描质量／转写（会话读图）／对齐／比较脚本／裁定／装配／记录环节，记入 `execution-log.md` 或 `results/` |

## 3 任务详述

### A 组：立项、基准与 Lean 证明

#### 001-A1 任务书与四件套（本轮完成）

* **状态**：完成（2026-12-16）。
* **任务**：建立本任务书、`spec.md`、`plan.md`、`tasks.md`、`execution-log.md`；登记用户四项裁定与既有约束。
* **验收**：五件文档齐备；与 `rules/`／SEP-CN 任务书要素（状态词、证据规则、五要素）对齐；本轮不改任何跟踪的既有文件。
* **证据**：`specs/001-critical-en-base-text/` 文件列表与执行记录。

#### 001-A2 Lean 4 形式化证明（本轮完成）

* **状态**：完成（2026-12-16）。
* **任务**：以 Lean 4（核心库 `Init`，无 Mathlib）建模副本、读数、裁定、动作与异文表；证明 `spec.md` §5.2 的定理；工具链钉 `v4.37.0`；源码入 `bin/lean/Thorndike001.lean`，编译输出入 `results/lean-check.txt`。
* **验收**：`lean` 编译成功、退出码 0、无 `sorry`/`admit`；`#print axioms` 不含 `sorryAx`；无 Mathlib/lake 依赖；证明仅覆盖流程规则，不宣称原书内容正确。
* **证据**：源码哈希、`lean --version` 输出、编译日志、公理检查输出。

#### 001-A3 立项包机检（本轮完成）

* **状态**：完成（2026-12-16）。
* **任务**：对新增 Markdown 跑仓库 `doc-size` 与 markdownlint（如环境可用）；确认新增文件不触发 `check repo` 新错误；记录输出。
* **验收**：新增文档无体积超限；markdownlint 对新增 `specs/` 文件 0 error；`thorndike check repo` 中与本次新增相关的检查无新增 error（既有他人会话改动若存在另记基线，不混为本任务问题）。
* **证据**：`results/a3-checks.txt`。

#### 001-A4 副本基线登记（已完成，2026-12-18 补遗）

* **状态**：已完成（只读清点，不 OCR、不改 `en/`）。产物 `results/copy-registry.json`（43 行）与 `results/2026-12-18-a4-check.txt`；页树机器复核仍未实现，见收口报告 §3。
* **任务**：生成 `results/copy-registry.json`：43 行的 `volume`、`copy_id`、相对路径、SHA-256、PDF 页数、图像宽度、版次/印次注记、角色（底本/对校本）；与 `baseline/sources.json`、`_sources/alt/manifest.csv` 对账。
* **验收**：43 行无缺无重；哈希重算一致；排除项（5 ABBYY、ebook、witnesses）单独列出不计入 43；对账差异为 0。
* **证据**：`results/copy-registry.json`、对账脚本输出。

### B 组：逐副本全页转写（待批准；本轮不执行）

各卷任务 `B1`–`B8` 分别对应卷 I–VIII；每卷 4–8 个副本（合计 43 本）全部逐页处理。

* **输入**：该卷有效副本 PDF（底本＋alt）；`rules/00-book-project.md` §2；本任务书 R-01–R-11。
* **任务**：
  1. 为每个副本建立 `copy_id` 与逐页页表：扫描页序、印刷页标签（无则 `scan.N`）、状态（`ok`/`unclear`/`missing`/`blank`）、页图来源参数。
  2. 由会话模型直接读取每页扫描图逐页转写，输出到 `_sources/critical/ocr/<copy_id>/`；每页记录与文本可定位；逐页包含脚注、边注、表格、图注与前置页。
  3. 每完成一本即做页数对账（已转写页数＝PDF 页数；异常页逐条说明）。
* **验收**：该卷所有副本页覆盖率 100%；每页状态合法、无跳页；`[unclear]`/`[?]` 均挂记录；中间产物不入 Git。
* **证据**：`_sources/critical/ocr/<copy_id>/pages.jsonl`、`pages.md`、批次日志；`results/b*-coverage.json`。

### C 组：页级对齐与版本比较（待批准；本轮不执行）

各卷任务 `C1`–`C8` 对应卷 I–VIII。

* **输入**：对应卷 B 组全副本转写产物。
* **任务**：
  1. 建立每副本 `scan_page → printed_page` 对齐表并核验覆盖；登记缺页、重页、错装、倒页。
  2. 按“卷＋印刷页”汇总 43 本读数（同一副本读数按页定位），生成逐页差异清单。
  3. 区分 `wording`/`punctuation`/`numeral`/`name`/`footnote`/`table`/`typesetting_only`/`scan_artifact`；版式层差异单列计数，文字层差异逐条进入裁定。
  4. 不得以归一化抹除潜在异文；任何归一化规则须列明并保留原始串供核对。
* **验收**：每卷每页均有读数矩阵（缺页有状态说明）；每页原始差异数＝各类已分类数之和，未分类为 0；生成 `results/c*-diff-summary.json`。
* **证据**：`_sources/critical/align/<copy_id>.json`、`_sources/critical/variants/volN.raw.jsonl`、差异汇总与命令输出。

### D 组：异文逐条裁定（待批准；本轮不执行）

各卷任务 `D1`–`D8` 对应卷 I–VIII；`D9` 勘误登记；`D10` 升级用户裁定。

* **输入**：对应卷 C 组差异清单；权威序（`spec.md` §1.2）。
* **任务**：
  1. 对每条文字差异（或同源成组差异，组内逐页列出）建立裁定记录：`variant_id`、各副本读数、`kind`、`verdict`、`authority_basis`、`chosen_reading`、`status`、`evidence`。
  2. 卷 I–II 以 1929 订正二印、卷 III–VIII 以初版初印为准；后印更正仅在证据充分时采纳；无法判定记 `unresolved` 并挂起。
  3. 原书误植入 `baseline/errata/` 记录；采纳他本更正须写清底本原读法与更正依据。
  4. `unresolved` 逐条整理为待裁清单交用户；未裁定前不得写正本。
* **验收**：所有文字差异 record 覆盖率 100%；`decided` 条有 `chosen_reading` 与证据；`unresolved` 条全部处于 `escalated`；无静默改字（每条入正本的字词差异可回溯到 record）。
* **证据**：`baseline/witnesses/<volume>/variants.jsonl` 与 `summary.md`；`baseline/errata/`；`results/d*-adjudication-summary.json`；待裁清单。

### E 组：`en/` 正本装配与门禁（待批准；本轮不执行）

各卷任务 `E1`–`E8` 对应卷 I–VIII；`E9` 全书门禁。

* **输入**：D 组 `decided` 裁定、页级台账、项目 `rules/00-book-project.md` §3 体例。
* **任务**：
  1. 按卷/章装配 `en/<Volume_Folder>/<NN>_<English_Title>.md`；仅使用已裁定读法；写页锚注释、脚注标记与定义、边注加粗短句、表格与图注。
  2. 同步/补齐 `baseline/transcription/<volume>/pages.jsonl` 与 `layout.jsonl`（字段按 `baseline/README.md`）。
  3. 对装配结果运行 markdownlint（只读、`--no-globs "en/**/*.md"`）与 `thorndike check repo`；如有错，回退到装配规则或按 `rules` 处置，不得为过门禁改规则。
* **验收**：对应卷 `en/` 文件齐全、H1 与命名合体例；markdownlint 0 error；`check repo` 相关检查 0 error；无中文、无未登记 `[unclear]`/`[?]`、无未裁定读法。
* **证据**：`en/` 文件、台账、机检输出入 `results/e*-lint.txt`、diff 统计。

### F 组：验收、独立复算与收口（待批准；本轮不执行）

* **F1 覆盖复算**：独立重算 43 本×页数、B 组覆盖率和缺/重页。
* **F2 差异闭合复算**：核对 C 组原始差异数与 D 组裁定记录数守恒；未裁定为 0 或全部经用户批准。
* **F3 门禁复跑**：markdownlint、`thorndike check repo`、Lean 重编译（`Thorndike001.lean` 不变性核验）。
* **F4 禁译与边界核验**：`git diff` 证明 `zh/` 未改；`_sources` 未入库；排除项未被迁入对照。
* **F5 收口报告**：`results/001-final-report.md`：各卷页数、差异统计、裁定统计、未决清单、复算差异、遗留项与交给下一阶段（翻译仅在用户批准时启动）的输入。
* **验收**：F1–F4 复算与主记录一致（差异须归因）；F5 报告可供用户逐项复核；所有任务状态与 `tasks.md` 一致。

### G 组：登记维护与台账同步（另行批准）

* **G1 `baseline/sources.json` 元数据校正**：卷 II `edition_verified` 补登（核验表已核对 1929 版权页）；卷 III–V `edition` 如实注明实际印次（1960 第三印/1959 第三印）；卷 VI–VIII 初印状态记录。须单独批准，保留 diff 与重新 `check sources` 结果。
* **G2 版权/版次证据留档**：把既有 `_sources/audit/baseline_verification-2026-12-16.md` 与替换/抽校结论接入最终报告引用；不重复抄录哈希。

## 4 交付顺序与批准点

1. **本轮（已完成）**：A1–A3 文档与 Lean 证明；不执行 B–G，不改 `en/`、`zh/`、`baseline/sources.json`。
2. **待用户批准批次 1**：A4 副本基线登记＋试金石（3 页）；验收通过后进批次 2。
3. **待用户批准批次 2**：B 组按卷推进（建议卷 VI→I→II→IV→V→III→VII→VIII，低清卷待高清页图）；每卷转写完成即报页覆盖。
4. **待用户批准批次 3**：C、D 组按卷比较与逐条裁定；`unresolved` 列表交用户逐条裁定。
5. **待用户批准批次 4**：E、G 组装配正本与登记维护，F 组独立复算与收口；翻译阶段须另获批准才可启动。
