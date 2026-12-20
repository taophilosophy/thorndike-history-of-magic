# 001 任务勾选摘要（`tasks.md`，rev 3）

* 正本：`ren-wu-shu-001.md`；验收：`spec.md` §0.5；顺序：`plan.md`；记录：`execution-log.md`
* 状态词见任务书 §0.1。**A1–A6 已完成（A1 rev 2 于 2026-12-18 更新、rev 3 于 2026-12-20 更新；A4 不重做、不覆盖）；A5 三页试金石已完成；B 组进行中（卷 VI 首批 12 页已完成，B 其余批次已批准（待执行））；**C0 已完成（2026-12-21）**；C–F 及 A7 于 2026-12-20 经用户全部批准（D-12），转“已批准（待执行）”；G1 已随 000 复核完成，G2 部分完成、G3 完成。** 2026-12-19 文本同步（ADR-0131／0132）、**2026-12-20 rev 3 全量复核补遗修订（宪法 v1.1.1／ADR-0134–0136 同步、新增 C0／E0 补遗任务、不执行任务、不推进状态、不改节点执行计数）** 与 **2026-12-20 用户 D-12 全部批准（状态转“已批准（待执行）”，仍不执行）** 均仅改文本；C0 于 2026-12-21 实际执行并完成；历史 50 节点计数（8/50 完成）见 `results/2026-12-19-progress-and-structure-check.txt`，现行定义共 52 节点（新增 C0、E0），已完成 9（原 8＋C0）。

## A 组 立项、基准、证明与 PDF 检索

| 任务 | 状态 | 验收要点 | 证据 |
| ---- | ---- | -------- | ---- |
| A1 任务书与四件套 | 完成（rev 1 2026-12-16；**rev 2 2026-12-18**；**rev 3 复核补遗 2026-12-20**） | 任务书＋spec/plan/tasks/execution-log 齐备；适配 ADR-0127–0130、逐段比较、TEI P5、标准矩阵、页数注释、PDF 检索；rev 3 同步宪法 v1.1.1／ADR-0134–0136 与 C0／E0（不执行） | `specs/001-critical-en-base-text/`、`results/2026-12-20-001-full-review.md` |
| A2 Lean 4 形式化证明 | 完成 | Lean 4.37.0 编译 exit 0、无 `sorryAx`、无 Mathlib | `bin/lean/Thorndike001.lean`、`results/lean-check.txt` |
| A3 立项包机检 | 完成（2026-12-18 复核） | doc-size 通过；新增 md markdownlint 0 error；新增文件不产生 repo 错误 | `results/a3-checks.txt`、rev 2 门禁输出 |
| A4 副本基线登记 | 完成（2026-12-18 补遗；**不得重做或覆盖**） | 43 行无缺无重、哈希对账 0 差 | `results/copy-registry.json`（`aea189ff…`）、`results/2026-12-18-a4-check.txt` |
| A5 三页试金石 | 完成（2026-12-18） | 卷 I p.12、卷 III p.5、卷 VIII p.5 直读转写；台账、版式与 lint 通过 | `results/2026-12-18-trial-stones.md`；`_sources/critical/ocr/<copy_id>/` |
| A6 PDF 候选检索与清单 | 完成（2026-12-18；只查不下载） | 额外候选与高清升级候选清单留档；标明可得性、页数、ppi、印次线索；未下载 | `results/2026-12-18-pdf-candidates.md`；`execution-log.md` |
| A7 候选取用、下载／借阅与登记 | 已批准（待执行；2026-12-20 D-12） | 批准记录；新文件哈希／页数／印次核验；`check sources`／`check all` 通过；A4 不覆盖；各卷初版初印转写本清单明确 | 待执行；依据 `2026-12-18-pdf-candidates.md` |

## B 组 逐副本全页转写（进行中）

| 任务 | 状态 | 范围 |
| ---- | ---- | ---- |
| B1–B8 | 进行中（2026-12-18 起；卷 VI 底本扫描页 1–12 完成，共 12 页：ok=5、blank=7；后续批次已批准（待执行）） | 卷 I–VIII 全部已登记副本（现 43 本；批准新增同步纳入）逐页会话直读转写；**每页先做版式结构分析（`layout.jsonl`）**；含 `paragraphs.jsonl` 段落切分与脚注键 `fn<印刷页>-<原书序号>`（原书按章连续编号保留原序号）；每卷本数 7/8/4/4/4/6/6/4 |

## C 组 逐段对齐与版本比较（已批准；C0 完成，C1–C8 待执行）

| 任务 | 状态 | 范围 |
| ---- | ---- | ---- |
| C0 比较工具链前置（补遗，2026-12-20） | **完成（2026-12-21）** | 在 `thorndike-core/` 以 Rust 实现 TEI P5→JSONL 解析／投影／XML 与计数校验工具＋`thorndike tei check\|project` 入口（禁 unsafe、不新增 Python、不改 `sep-core/`）；≥3 段试金石通过（含结构差异、跨页段落、多副本同读）；证据：`contracts/tei-jsonl.md`、`results/2026-12-21-c0-tool-trial.md`、`results/c0-trial/`、`thorndike-core/src/tei.rs` |
| C1–C8 | 已批准（待执行；依赖 C0 通过） | 卷 I–VIII 页级对齐＋逐段读数矩阵；差异分类未分类 0；`variants.tei.xml` 正本与 `variants.jsonl` 投影 |

## D 组 异文逐条裁定（已批准；待执行）

| 任务 | 状态 | 范围 |
| ---- | ---- | ---- |
| D1–D8 | 已批准（待执行） | 卷 I–VIII 逐条裁定；初版初印权威（ADR-0130）；`verdict`／证据入 TEI＋JSONL |
| D9 勘误登记 | 已批准（待执行） | 原书疑点入 `baseline/errata/` |
| D10 升级用户裁定 | 已批准（待执行） | `unresolved` 逐条清单交用户 |

## E 组 `en/` 正本装配（已批准；待执行）

| 任务 | 状态 | 范围 |
| ---- | ---- | ---- |
| E0 既有 000 阶段试点页归并（补遗，2026-12-20） | 已批准（待执行） | 对 `en/Volume_I.../01_Introduction.md`（印刷页 1–11 试点）与 `baseline/transcription/vol1/`（各 11 行）按初版初印基准逐页核对；差异与处置（保留／补改／重做／替换）按批准执行；产物 `results/e0-legacy-pilot-review.md` |
| E1–E8 | 已批准（待执行） | 卷 I–VIII `en/` 正本与台账装配；页锚注释 `<!-- p.N -->`／`p.xii`／`scan.N` 按初版初印印刷页放置 |
| E9 门禁 | 已批准（待执行） | markdownlint 只读全绿、`thorndike check repo` 相关门禁全绿；页锚与台账守恒 |

## F 组 验收与独立复算（已批准；待执行）

| 任务 | 状态 | 验收要点 |
| ---- | ---- | -------- |
| F1 覆盖复算 | 已批准（待执行） | 全部已登记副本页覆盖、段落覆盖与异常页独立重算一致；A4 未覆盖、A7 登记合法 |
| F2 差异闭合复算 | 已批准（待执行） | 原始差异＝已分类；裁定覆盖 100%；TEI↔JSONL 守恒；未裁定 0 或已批准；初版初印权威执行 |
| F3 门禁复跑 | 已批准（待执行） | markdownlint、`check repo`、Lean 重编译、标准矩阵引用核验通过 |
| F4 边界核验 | 已批准（待执行） | `zh/` 无改动；PDF 未入库；排除项未混入；无本地 OCR／LLM 调用 |
| F5 收口报告 | 已批准（待执行） | `results/001-final-report.md` 归档 |

## G 组 登记维护（G1 已随 000 复核完成；G2 待 F5；G3 本批完成）

| 任务 | 状态 | 验收要点 | 证据 |
| ---- | ---- | -------- | ---- |
| G1 `sources.json` 元数据校正 | 已执行（2026-12-17，随 000 复核／ADR-0127；提交 `7d9f52b`） | 卷 II 核验状态、卷 III–V 印次注记如实；`check sources` 43 本口径通过 | `baseline/sources.json`、`baseline/alt-sources.json`、`_sources/audit/baseline_verification-2026-12-16.md` |
| G2 版次证据留档 | 部分完成：`baseline/README.md` 与 000 复核报告已引用；001 最终报告（F5）未建 | 核验／抽校结论接入报告引用 | `_sources/audit/baseline_verification-2026-12-16.md`、`baseline/README.md`、`specs/000-book-project-bootstrap/results/2026-12-17-full-review.md` §3 |
| G3 文字基准与规则同步 | 完成（2026-12-18） | ADR-0130、`rules/00-book-project.md` §1.2、`baseline/README.md`、`baseline/sources.json` 注记、`specs/000` 历史注记同步；A4 保持原貌 | ADR-0130、`rules/adr/README.md`、`execution-log.md` |

## 计数口径

* 有效扫描本：8（底本）＋35（`alt`）＝**43**；A7 批准新增后以新登记为准；任务书与 `spec.md` 同口径。
* 排除：ABBYY 5 个、calibre 电子书、`witnesses/` 文本与 OCR。
* 轮次：A1–A6 已完成（A4 为 2026-12-18 补遗，不覆盖）；B 组进行中；A7、C、D、E 各卷各批；F／G 收口批。
* 节点计数：原 50 节点（A1–A7、B1–B8、C1–C8、D1–D10、E1–E9、F1–F5、G1–G3）；rev 3 补遗新增 **C0、E0**，现行 52 节点；已完成 9/52（原 8 项＋C0 于 2026-12-21 完成）；历史进度 `results/2026-12-19-progress-and-structure-check.txt` 的 8/50 为历史口径，不改写。
