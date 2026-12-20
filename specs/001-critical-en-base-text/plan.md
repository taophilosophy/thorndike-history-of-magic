# 001 实施计划与回退（`plan.md`，rev 3）

* 对应规格：`spec.md`；任务正文：`ren-wu-shu-001.md`；勾选摘要：`tasks.md`
* 本文只定义顺序、门与回退；不重复任务正文。**rev 2 日期：2026-12-18**；2026-12-19 文本同步（ADR-0131／0132，不改阶段与门）；**rev 3 全量复核补遗修订：2026-12-20（不执行任务）**；阶段 0–2 按现存状态（阶段 2 进行中，卷 VI 扫描页 1–12 已完成）不变；**2026-12-20 用户全部批准（D-12）**：阶段 1.5 与阶段 3–6（含 A7 候选取用与新增 C0、E0）转“已批准（待执行）”，执行仍按任务书逐项验收；修订仍只改文本、不执行任务。
* 变化要点：按 ADR-0130 八卷文字基准统一为初版初印；C 组改为逐段对齐与 TEI P5 校勘；新增 A6/A7 PDF 候选与登记；`execution-log.md` 只追加。2026-12-19 规则三次再基线不改变本计划阶段；C 组工具仍以 Rust 实现、落 `thorndike-core/`（不改 `sep-core/` 上游副本），六轴工具移植路线（ADR-0132／0134）不影响本任务。2026-12-20 四次再基线（ADR-0134）、术语人名库快照（ADR-0135）与流程规格复刻（ADR-0136）仅同步引用；rev 3 补遗新增 C0（比较工具链）与 E0（000 试点归并）。

## 1 阶段与门

| 阶段 | 内容 | 输入 | 出口门（全绿才进下一阶段） | 状态 |
| ---- | ---- | ---- | -------------------------- | ---- |
| 0 立项 | 任务书＋四件套＋Lean 4 证明（A1–A3） | 用户 2026-12-16 裁定 | 文档齐备；Lean 编译无 `sorry`；新增 Markdown 过 doc-size/lint | **完成（2026-12-16；rev 2 文档 2026-12-18）** |
| 1 基准、试金石与 PDF 检索 | A4 副本登记＋A5 三页试金石＋A6 候选清单 | `_sources/` 43 本 PDF（历史阶段口径；2026-12-21 起 60 本，见 D-13）；联网检索 | 43 本哈希/页数对账 0 差（历史；现 60 本口径）；3 页转写、台账、lint 通过；候选清单留档（未下载） | **完成（A4 2026-12-18；A5 2026-12-18；A6 2026-12-18）** |
| 1.5 候选扩充与高清登记 | A7 候选取用、下载／借阅、登记；按 ADR-0130 确定各卷初版初印转写本 | 用户逐项批准；A6 清单 | 批准记录完整；新文件哈希／页数／印次核验；`check sources`／`check all` 通过；A4 登记未覆盖；初版初印转写本清单明确 | **已批准（待执行）** |
| 2 全量转写 | B1–B8（每卷全部已登记副本逐页直读；逐页结构分析＋段落切分） | 阶段 1／1.5 产物、高清页图（低清卷） | 每卷页覆盖 100%；每页有结构分析记录；每页状态合法；段落账本可对账；无本地 OCR/LLM 调用 | **进行中（2026-12-18 起；卷 VI 扫描页 1–12）** |
| 3 逐段对齐与比较 | C0 工具链前置（补遗）＋C1–C8（TEI P5 正本＋JSONL 投影） | 阶段 2 全副本转写与段落账本 | C0 ≥3 段工具试金石通过且工具门禁绿；每页读数矩阵齐；每段覆盖 100%；未分类差异 0；TEI↔JSONL 守恒 | **进行中（C0 完成 2026-12-21；C1–C8 待执行）** |
| 4 逐条裁定 | D1–D10 | 阶段 3 差异清单（TEI P5） | 文字差异裁定覆盖 100%；初版初印权威执行；`unresolved` 全部升级待裁；TEI／JSONL 同步 | **已批准（待执行）** |
| 5 装配与门禁 | E0 既有试点归并（补遗）＋E1–E9，G1–G3 | 阶段 4 全部 `decided` | E0 经批准；markdownlint 0 error；`check repo` 相关门禁 0 error；页锚与台账守恒；无未裁字词入正文 | **已批准（待执行）** |
| 6 独立复算与收口 | F1–F5 | 阶段 5 全部产物 | 复算一致或差异有归因；收口报告入库；标准矩阵与候选记录核验 | **已批准（待执行）** |

## 2 执行顺序与并行性

1. 阶段 1.5 优先：按 `results/2026-12-18-pdf-candidates.md`，优先取得卷 III、VII、VIII 的 360 ppi 初版初印高清图像，以及卷 I–II 清晰完整的初版初印优选本；其次补齐其他卷初版初印见证。所有下载／借阅逐项经用户批准。
2. 阶段 2 按卷推进建议顺序：VI（600 dpi 初印）→ I → II → IV → V → III → VII → VIII。卷 I–II 转写以初版初印对校本为文字基准，现行 1929 扫描底本作对校；卷 III、VII、VIII 在获得 ≥300 dpi 初印图像前只做可辨页试读与台账，不得把低清猜读写入正本；可先完成其他卷。
3. 单会话内不得用子代理（ADR-0034）；卷间“并行”仅指不同批次由用户新开独立会话并按 `specs/001` 认领，互斥写 `_sources/critical/` 的不同子目录；正本 `en/` 写入串行。
4. 阶段 3 的比较与 TEI↔JSONL 投影属机械后处理，可批量跑，但其输入必须是 B 组会话直读文本；脚本不得承担 OCR／辨字；新增工具用 Rust（`thorndike-core/`，禁 `unsafe`，不新增 Python，不改 `sep-core/` 上游副本）。C0 工具链可在 B 组进行期间按批准先行准备（只增 `thorndike-core/` 工具与试金石，不改 `en/`）；E0 试点归并须在 E 组正式装配前获批准。
5. 阶段 4 的 `unresolved` 采用“批量送审、逐条裁定”的方式：每批附证据摘要与选项，用户逐条答复后落记录；1929 订正与后印异文不得批量采纳。
6. 阶段 0–6 任一步发现规则／基准变化，先重钉基准、重读 `rules/adr/` 尾部三条，再决定是否继续（ADR-0039 返工防线）。

## 3 各阶段的回退

| 阶段 | 失败／返工触发 | 回退动作 | 数据影响 |
| ---- | -------------- | -------- | -------- |
| 1 | 哈希或页数对账不符 | 停批，核 PDF 来源与清单；不得开工 B | 只读，无写 |
| 1.5 | 未批准下载／借阅、哈希不符、登记错误 | 撤销该批登记，删除 `_sources/` 内未登记文件；A4 登记不动；记归因 | 仅新增记录撤销 |
| 2 | 发现漏页／错本／使用 OCR | 该卷该本作废重做；批次日志记归因；必要时回退到阶段 1／1.5 基准 | `_sources/critical/` 内删除该副本产物 |
| 3 | 对齐错位、段落切分错、归一化吞差异、TEI↔JSONL 不守恒 | 回退该卷 C 任务，修正规则／工具后重跑；试金石不过停批 | 重生成 `_sources/critical/variants/` 与 TEI／JSONL |
| 4 | 裁定证据不足、用户驳回、违反初版初印权威 | 该条改 `escalated`／`unresolved`；已写入 `en/` 的该页按记录回退重装配；不抹除历史 | `baseline/witnesses` 追加更正记录 |
| 5 | lint／结构门禁失败 | 回退该卷 E 任务，按 `rules` 修正装配；不得改 `.markdownlint-cli2.jsonc` 放水 | 重写受影响 `en/` 文件 |
| 6 | 复算不一致 | 挂起收口，按差异归因回退相关阶段 | 收口报告标“未通过” |

## 4 资源与工具约束

* **会话模型直读**：B／C／D 的文字判断均由会话模型看图完成；限制本机资源只用于渲染页图、哈希、统计、diff、XML/JSON 校验。
* **禁止项**：本地 LLM、离线模型下载、Tesseract/PaddleOCR/ABBYY 等 OCR；PDF 文本层与既有 OCR 文本只可作正本完成后的事后第二见证参考，不得进入转写或裁定流程。
* **Rust 工具链**：新增 TEI 解析／投影／校验器与统计工具在 `thorndike-core/` 实现，禁止 `unsafe`，不新增 Python，不改 `sep-core/` 上游副本（ADR-0134；如拟复用 `sep-core` 检查器须另立任务并遵 `rules/08` §10 试金石）；依赖入 `DEPENDENCIES.md`／`deny.toml`；机检输出与命令入 `results/`。
* **Lean 工具链**：`v4.37.0`；源码 `bin/lean/Thorndike001.lean`；验证命令与输出入 `results/lean-check.txt`。若后续升级 Lean，须重跑并更新 `spec.md` §5。
* **markdownlint**：只读运行，不对 `en/` 运行 `--fix`；配置以根 `.markdownlint-cli2.jsonc` 为准。
* **标准基线**：TEI P5 v4.12.0、Unicode UAX #15、ISO 8601-1:2019、ISO 690:2021／GB/T 7714-2025、GB/T 15834／15835、CY/T 266／158／124（参照）；引用带版本与条款号，不虚假宣称合规。
* **入库边界**：`_sources/` 不入 Git；每次仅提交本任务批准范围内的跟踪文件，并核对 HEAD 与并发会话改动；A4 登记不覆盖。
* **不动范围（rev 3 补）**：不改 `zh/`、`baseline/termbase/`（SEP-CN 快照，ADR-0135）、`tools/data/`、`sep-core/`（ADR-0134）与 `specs/081-sep-cn-full-reuse-and-flow-rehearsal/`。

## 5 本批（rev 2）执行清单

1. 写 `rules/adr/0130-文字基准统一为初版初印.md`，更新 `rules/adr/README.md`、`rules/00-book-project.md` §1.2、`baseline/README.md`、`baseline/sources.json` 注记、`specs/000-book-project-bootstrap/spec.md` 历史注记。
2. 重写 `spec.md`、`ren-wu-shu-001.md`、`plan.md`、`tasks.md`；`execution-log.md` 追加记录不改写历史。
3. 生成 `results/2026-12-18-pdf-candidates.md`（只查不下载）。
4. 跑 `doc-size`、markdownlint（只读）、`thorndike check repo`、`thorndike check sources`；核对 `copy-registry.json` 未变、`zh/` 未改；记录输出。

## 6 rev 3 复核补遗清单（2026-12-20，不执行任务）

1. 复核：全量核对 001 五件套对现行宪法 v1.1.1、四次再基线（ADR-0134–0136）、双 crate 工具链与实测台账；结果 `results/2026-12-20-001-full-review.md`。
2. 修订：`spec.md`（头部、§0.1–0.2 D-11、非目标边界、§1.1 复核基准钉、§2.1 编号注、§2.2 台账口径衔接、§2.3 脚注键、§3.3 工具落点、§4.5、§6、§7.5、§8 版本记录）；`ren-wu-shu-001.md`（rev 3、上位、§0.3、R-14、B 组 R-01–R-15 与脚注键、C0、E0、§4–§5）；`plan.md`（头部、阶段 3／5、§2、§4、§6）；`tasks.md`（rev 3、C0／E0、计数口径）；`execution-log.md` 追加；`baseline/README.md` 的旧 `thorndike termbase check` 示例同步为 `sep termbase` 命令（全仓一致性小修）。
3. 复核基准钉（2026-12-20）：`HEAD` f77a9e6；`baseline/sources.json` 9feb7d84…；`baseline/alt-sources.json` ee672b91…；`rules/00-book-project.md` 125b2ab7…；`.markdownlint-cli2.jsonc` 07ce45c2…；`Cargo.lock` 43ce572d…；`results/copy-registry.json` aea189ff…（未变）。
4. 机检：`thorndike check doc-size`、`thorndike check repo`、markdownlint 只读；输出 `results/2026-12-20-001-review-checks.txt`。
5. 不执行：不读页图、不转写、不写 `en/`、`zh/`、`baseline/transcription/` 与 `_sources/`、不推进任何任务状态、不改 A4 与其他既成证据。
