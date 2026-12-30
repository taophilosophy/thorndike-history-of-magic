# 001 实施计划与回退（`plan.md`，rev 11）

* 对应规格：`spec.md`；任务正文：`ren-wu-shu-001.md`；勾选摘要：`tasks.md`
* 本文只定义顺序、门与回退；不重复任务正文。**rev 2 日期：2026-12-18**；2026-12-19 文本同步（ADR-0131／0132，不改阶段与门）；**rev 3 全量复核补遗修订：2026-12-20（不执行任务）**；阶段 0–2 按现存状态（阶段 2 进行中，卷 VI 扫描页 1–12 已完成）不变；**2026-12-20 用户全部批准（D-12）**：阶段 1.5 与阶段 3–6（含 A7 候选取用与新增 C0、E0）转“已批准（待执行）”，执行仍按任务书逐项验收；修订仍只改文本、不执行任务。**rev 5（D-14）**：阶段 2／3 落实 B0 工具链与多轮标准；**rev 6（D-15，2026-12-21）**：按用户指示新增阶段 7（H 组 H1–H6，审计整改收尾），本修订只编入任务，不执行新任务。**rev 7（D-16／D-17／D-18，2026-12-22）**：新增阶段 8（I 组全局勘误表与默认正确文本原则）与阶段 9（J 组俄语译本对照 `ru/`）；卷 IV 底本收口 8＋50＝58；H2 完成；本修订不改 A–H 任务定义。**rev 8（2026-12-23）**：新增阶段 1.9（K 组文本层剥离与见证本）与 §9 八路 lane 责任矩阵；节点 65→68；卷 IV 改按印页当量；本修订不改 A–J 任务定义。**rev 9（2026-12-23，D-19）**：阶段 1.9 扩为 K 组＋L1 双门；阶段 2／3／5／6 增内容形态登记、比较、装配与复算；新增 §10 内容形态计划；节点 68→72；本修订不执行任务。**rev 10（2026-12-24，D-20）**：L1 收口（八卷普查六类 `not_applicable`），阶段 1.9 由“K＋L1 双门”改为“K2 单门＋L1 已收口”；L2–L4 无对象保留；不执行新任务。**rev 12（2026-12-30，D-24）**：撤销 D-20（卷四 p.261 实证整页旋转排表），L1 重开、L2–L4 恢复随 B／E／F 执行；阶段 1.9 恢复“K2＋L1”双门口径；不执行新任务。**rev 11（2026-12-26，D-22）**：页边短文字重判为页边段落小标题（side-head）、字段 `margin_notes`→`margin_headings`；不改变阶段与门。
* 变化要点：按 ADR-0130 八卷文字基准统一为初版初印（文字基准部分由 rev 7 的 D-16／ADR-0145 修订为“重印／再版为默认正确文本、初印保留页锚与异文证据、所有差异入全局勘误表”）；C 组改为逐段对齐与 TEI P5 校勘；新增 A6/A7 PDF 候选与登记；`execution-log.md` 只追加。2026-12-19 规则三次再基线不改变本计划阶段；C 组工具仍以 Rust 实现、落 `thorndike-core/`（不改 `sep-core/` 上游副本），六轴工具移植路线（ADR-0132／0134）不影响本任务。2026-12-20 四次再基线（ADR-0134）、术语人名库快照（ADR-0135）与流程规格复刻（ADR-0136）仅同步引用；rev 3 补遗新增 C0（比较工具链）与 E0（000 试点归并）。

## 1 阶段与门

| 阶段 | 内容 | 输入 | 出口门（全绿才进下一阶段） | 状态 |
| ---- | ---- | ---- | -------------------------- | ---- |
| 0 立项 | 任务书＋四件套＋Lean 4 证明（A1–A3） | 用户 2026-12-16 裁定 | 文档齐备；Lean 编译无 `sorry`；新增 Markdown 过 doc-size/lint | **完成（2026-12-16；rev 2 文档 2026-12-18）** |
| 1 基准、试金石与 PDF 检索 | A4 副本登记＋A5 三页试金石＋A6 候选清单 | `_sources/` 43 本 PDF（历史阶段口径；2026-12-21 起 57 本，2026-12-22 起 58 本，见 D-13／ADR-0140／ADR-0144）；联网检索 | 43 本哈希/页数对账 0 差（历史；现 58 本口径）；3 页转写、台账、lint 通过；候选清单留档（未下载） | **完成（A4 2026-12-18；A5 2026-12-18；A6 2026-12-18）** |
| 1.5 候选扩充与高清登记 | A7 候选取用、下载／借阅、登记；按 ADR-0130 确定各卷初版初印转写本 | 用户逐项批准；A6 清单 | 批准记录完整；新文件哈希／页数／印次核验；`check sources`／`check all` 通过；A4 登记未覆盖；初版初印转写本清单明确 | **已批准（待执行）** |
| 1.9 前置工具（rev 8／rev 9／rev 10：K 组＋L1） | K 组 K1–K3（文本层剥离与见证本）；L1 内容形态契约、Schema、Rust 工具与普查（D-20 已于 D-24 撤销，L1 重开） | 58 本扫描；ADR-0150；D-19／D-20 | 每卷页数守恒、页图同哈希、双轨词级覆盖达标定门槛、`witness check` 全绿；L1 由 D-24 重开（D-20 撤销，卷四 p.261 实证整页旋转排表），内容形态门随 L2–L4 与 lane 执行；K2 全绿方放行该卷 lane | **L1 重开（2026-12-30，D-24）；K1 完成（2026-12-23）；K2／K3 完成（2026-12-28）** |
| 2 全量转写 | B1–B8（每卷全部已登记副本逐页直读；逐页结构分析＋内容形态登记＋段落切分） | 阶段 1／1.5／1.9 产物、高清页图（低清卷）、L1 契约与 Schema | 每卷页覆盖 100%；每页有结构分析记录与 `content_types`／`content_regions`；每页状态合法；段落账本可对账；含内容形态页 `content_status=ok`；无本地 OCR/LLM 调用 | **进行中（2026-12-18 起；卷 VI 扫描页 1–12）** |
| 3 逐段对齐与比较 | C0 工具链前置（补遗）＋C1–C8（TEI P5 正本＋JSONL 投影；表格／公式／符号按结构比较） | 阶段 2 全副本转写、段落账本与 `content.jsonl`／`characters.jsonl` | C0 ≥3 段工具试金石通过且工具门禁绿；每页读数矩阵齐；每段／每表／每式／每符号覆盖 100%；未分类差异 0；TEI↔JSONL 守恒 | **进行中（C0 完成 2026-12-21；C1–C8 待执行）** |
| 4 逐条裁定 | D1–D10 | 阶段 3 差异清单（TEI P5）；全局勘误表 | 文字差异裁定覆盖 100%；按 D-16 重印／再版默认正确文本，初印读法留证，手滑直改不出注、实质性差异或残留错误出注；所有差异入 `baseline/errata/errata.jsonl`；`unresolved` 全部升级待裁；TEI／JSONL 同步 | **已批准（待执行）** |
| 5 装配与门禁 | E0 既有试点归并（补遗）＋E1–E9，G1–G3；L3 内容形态装配与资产入库 | 阶段 4 全部 `decided`；`content.jsonl`／`characters.jsonl`／资产候选 | E0 经批准；markdownlint 0 error；`check repo` 相关门禁 0 error；`content check` 0 error；页锚与台账守恒；表格单元格／图版 manifest／符号码位守恒；无未裁字词入正文 | **已批准（待执行）** |
| 6 独立复算与收口 | F1–F5；L4 内容形态复算 | 阶段 5 全部产物 | 复算一致或差异有归因；内容页覆盖率 100%、表格单元格守恒、资产哈希 0 差、未解释符号 0；收口报告入库；标准矩阵与候选记录核验 | **已批准（待执行）** |
| 7 审计整改收尾（补遗，rev 6） | H1–H6（R4 卷 I 溯源核订、R5 卷 VI 台账入库、R9 余项清点、全量门禁复验、文档收口、审计改动集终审提交） | ADR-0141／0142 已完成项、卷 I 1923 底本、卷 VI 首批中间产物 | H1 报告与异文移交 D 组；H2 `check transcription` 通过且 B6 旧流程缺口注明；H3 余项有结论、无空跑绿；H4 全部门禁实测；H5 文档口径一致；H6 diff 归属清晰且按用户指示提交 | **完成（H1–H6 全部完成，2026-12-22／12-23；提交 38d8ec9 已推送）** |
| 8 全局勘误表（rev 7，D-16） | I1 建表、Schema、Rust 工具与原则入册；I2 随 B／C／D 组全量登记 | D-16 用户裁定；卷 IV 已核实 4 条差异 | I1：`thorndike errata check` 0 error、`render --check` 一致、契约与规则同步；I2：D 组闭合时差异登记覆盖率 100%、无未分类、与原则映射一致 | **I1 完成（2026-12-22）；I2 待执行（随 B／C／D）** |
| 9 俄语译本对照（rev 7，D-17） | J1 Rust `thorndike fb2` 工具与契约；J2／J3 两本 FB2 转换 `ru/` 与 1:1 段落清单；J4 翻译阶段英俄对齐账 | `_sources/1.fb2`、`2.fb2`（SHA-256 已登记）；D-17 用户裁定 | J1–J3：`fb2 render --check` 一致、源 `<p>` 与渲染段 1:1 守恒、lint 0 issue、`RIGHTS.md` 与 `layout.json` 同步；J4：对齐账覆盖已译章节 | **J1–J3 完成（2026-12-22）；J4 待执行（随翻译阶段）** |

## 2 执行顺序与并行性

1. 阶段 1.5 优先：按 `results/2026-12-18-pdf-candidates.md`，优先取得卷 III、VII、VIII 的 360 ppi 初版初印高清图像，以及卷 I–II 清晰完整的初版初印优选本；其次补齐其他卷初版初印见证。所有下载／借阅逐项经用户批准。
2. 阶段 2 按卷推进建议顺序：VI（600 dpi 初印）→ I → II → IV → V → III → VII → VIII。卷 I–II 转写以初版初印对校本为文字基准，现行 1929 扫描底本作对校；卷 III、VII、VIII 在获得 ≥300 dpi 初印图像前只做可辨页试读与台账，不得把低清猜读写入正本；可先完成其他卷。
3. 单会话内不得用子代理（ADR-0034）；卷间“并行”仅指不同批次由用户新开独立会话并按 `specs/001` 认领，互斥写 `_sources/ocr/` 的不同子目录；正本 `en/` 写入串行。
4. 阶段 3 的比较与 TEI↔JSONL 投影属机械后处理，可批量跑，但其输入必须是 B 组会话直读文本；脚本不得承担 OCR／辨字；新增工具用 Rust（`thorndike-core/`，禁 `unsafe`，不新增 Python，不改 `sep-core/` 上游副本）。C0 工具链可在 B 组进行期间按批准先行准备（只增 `thorndike-core/` 工具与试金石，不改 `en/`）；E0 试点归并须在 E 组正式装配前获批准。表格、公式、图版与符号的比较须按结构／码位，不以线性化文本代替。
5. 阶段 4 的 `unresolved` 采用“批量送审、逐条裁定”的方式：每批附证据摘要与选项，用户逐条答复后落记录；1929 订正与后印异文不得批量采纳。
6. 阶段 0–6 任一步发现规则／基准变化，先重钉基准、重读 `rules/adr/` 尾部三条，再决定是否继续（ADR-0039 返工防线）。
7. **L 组顺序**（D-24 修订）：L1 已重开（D-20 撤销，卷四 p.261 实证整页旋转排表）；K1 可并行准备；某卷 K2 全绿即开该卷 lane；L2 随 B lane，L3 随 E，L4 随 F 执行（恢复为必需，非“保险”）。L1 未收口前，lane 首遇表格／图版／公式／化学式／符号串／乐谱须按 `content-forms.md` 建台账。

## 3 各阶段的回退

| 阶段 | 失败／返工触发 | 回退动作 | 数据影响 |
| ---- | -------------- | -------- | -------- |
| 1 | 哈希或页数对账不符 | 停批，核 PDF 来源与清单；不得开工 B | 只读，无写 |
| 1.5 | 未批准下载／借阅、哈希不符、登记错误 | 撤销该批登记，删除 `_sources/` 内未登记文件；A4 登记不动；记归因 | 仅新增记录撤销 |
| 1.9 | K2 未过 | 停开 lane；修 K 组后重跑 | 只删该批剥离产物，不动台账 |
| 2 | 发现漏页／错本／使用 OCR；内容形态被静默带过 | 该卷该本作废重做；批次日志记归因；必要时回退到阶段 1／1.5 基准；补登记内容形态后重转 | `_sources/ocr/` 内删除该副本产物 |
| 3 | 对齐错位、段落切分错、归一化吞差异、TEI↔JSONL 不守恒；表格／公式／符号只比线性文本 | 回退该卷 C 任务，修正规则／工具后重跑；试金石不过停批 | 重生成 `_sources/variants/` 与 TEI／JSONL |
| 4 | 裁定证据不足、用户驳回、违反初版初印权威 | 该条改 `escalated`／`unresolved`；已写入 `en/` 的该页按记录回退重装配；不抹除历史 | `baseline/witnesses` 追加更正记录 |
| 5 | lint／结构门禁失败；`content check` 失败 | 回退该卷 E 任务，按 `rules` 与 `content-forms.md` 修正装配；不得改 `.markdownlint-cli2.jsonc` 放水，不得删表／删图／删公式过门禁 | 重写受影响 `en/` 文件与资产 manifest |
| 6 | 复算不一致 | 挂起收口，按差异归因回退相关阶段 | 收口报告标“未通过” |

## 4 资源与工具约束

* **会话模型直读**：B／C／D 的文字判断均由会话模型看图完成；限制本机资源只用于渲染页图、哈希、统计、diff、XML/JSON 校验。
* **禁止项**：本地 LLM、离线模型下载、Tesseract/PaddleOCR/ABBYY 等 OCR；PDF 文本层与既有 OCR 文本只可作正本完成后的事后第二见证参考，不得进入转写或裁定流程。
* **内容形态约束**：图像只裁原图，禁重绘／生成式补绘／去网／上采样／静默调色；公式与化学式按印本，禁现代化、换算、演算、配平与 IUPAC 规范化；特殊字符按码位，禁近形替换、静默展开、NFKC、PUA／控制字符；复杂表不得删列、删行、造表头或以图代转；无法保真者挂起请示（`content-forms.md` §2–§7）。
* **Rust 工具链**：新增 TEI 解析／投影／校验器与统计工具在 `thorndike-core/` 实现，禁止 `unsafe`，不新增 Python，不改 `sep-core/` 上游副本（ADR-0134；ADR-0141 批准的 `sep-core/` 本地安全补丁及 H3 余项除外；如拟复用 `sep-core` 检查器须另立任务并遵 `rules/08` §10 试金石）；依赖入 `DEPENDENCIES.md`／`deny.toml`；机检输出与命令入 `results/`。
* **Lean 工具链**：`v4.37.0`；源码 `bin/lean/Thorndike001.lean`；验证命令与输出入 `results/lean-check.txt`。若后续升级 Lean，须重跑并更新 `spec.md` §5。
* **markdownlint**：只读运行，不对 `en/` 运行 `--fix`；配置以根 `.markdownlint-cli2.jsonc` 为准。
* **标准基线**：TEI P5 v4.12.0、Unicode UAX #15、ISO 8601-1:2019、ISO 690:2021／GB/T 7714-2025、GB/T 15834／15835、CY/T 266／158／124（参照）；引用带版本与条款号，不虚假宣称合规。
* **入库边界**：`_sources/` 不入 Git；每次仅提交本任务批准范围内的跟踪文件，并核对 HEAD 与并发会话改动；A4 登记不覆盖。
* **不动范围（rev 3 补；rev 6 注）**：不改 `zh/`、`baseline/termbase/`（SEP-CN 快照，ADR-0135）、`tools/data/`、`sep-core/`（ADR-0134；ADR-0141 批准的本地安全补丁及 H3 余项除外）与 `specs/081-sep-cn-full-reuse-and-flow-rehearsal/`。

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

## 7 rev 6 审计整改 H 组收口计划（2026-12-21，不执行新任务）

1. **编入范围**：用户 2026-12-21 指示“把你的剩余的全部任务编入001任务书”；将 ADR-0141／0142 审计整改尚未完成的收尾列入 H1–H6；已完成审计项（R1–R3、R6–R8、R10、R11 立项、R9 首批）不重复列任务。
2. **顺序**：H1（卷 I p.1–11 1923 底本溯源核订报告与异文清单交 D 组）与 H2（卷 VI 首批 12 页台账入库与 `check transcription`）可并行；H3（sep-core 余项清点）独立推进；H4 全量门禁须待 H1–H3 与文档改动落定；H5 文档收口依 H4 实测；H6 终审／提交／推送最后执行，提交或推送范围须用户明确确认。
3. **门禁**：H4 按 `ren-wu-shu-001.md` H4 与 `rules/05/ci-workflows.md` 全量复跑；任何失败须归因修复或如实登记，不得降低门禁。H5 文档数字必须与 H4 输出一致；历史 60／52／35／43 口径只追加勘误，不改写历史记录。
4. **边界**：H1 不修改 `en/` 异文（交 D 组）；H2 不改写 B6 旧单轮文本、不追认为 rev 5 合规；H3 不改 `C:\Users\ykla\Documents\SEP-CN`，只在本仓 `sep-core/` 按 ADR-0141 记录补丁；H6 不把 `_sources/`、`state/`、临时裁片、构建物、`zh/` 或并行会话无关改动带入提交。
5. **本修订不执行**：本次仅写任务书、规格、计划、任务摘要与本日志；不执行 H1–H6 新任务，本轮编入不新增页图读取、不转写、不改 `en/`／`zh/`／`baseline/transcription/`。

## 8 rev 7 全局勘误表与俄语译本对照计划（2026-12-22，D-16／D-17／D-18）

1. **I 组（D-16／ADR-0145）**：建立单一机器事实源 `baseline/errata/errata.jsonl`＋JSON Schema 2020-12；以 Rust `thorndike errata check|render [--check]` 校验并生成人读 `errata.md`；默认正确文本取重印／再版读法，初印读法留证；手滑类直接改正不出注、仅实质性差异或残留错误出注；所有差异均登记。I1 先录入卷 IV 已核实 4 条（E-0001–E-0004），其余随 B／C／D 组补全（I2）。
2. **J 组（D-17／ADR-0146）**：`baseline/ru-sources.json` 登记两本 FB2；`thorndike fb2 check|render [--check]` 确定性转换至 `ru/`（镜像卷结构、独立 `ru/SUMMARY.md`、`ru/.gitbook.yaml`）；`baseline/ru-paragraphs.jsonl` 记录逐段 1:1 清单；`baseline/ru-en-alignment.schema.json` 与空骨架供翻译阶段补录。俄译本仅作翻译参考，不作文字基准。
3. **卷 IV 收口（D-18／ADR-0144）**：底本为 1934 初印对开扫描 `vol4_1934_spread.pdf`，1960 三印降为对校；对校本 49→50，有效扫描本 8＋50＝58；`thorndike-core` 常量与文档同步；A4 原台账不覆盖，新增 `results/copy-registry-addendum-2026-12-22.json`。
4. **回退**：I 组可整批撤销 `baseline/errata/`、`errata.rs`、契约与规则改动；J 组可删除 `ru/`、`baseline/ru-sources.json`、`baseline/ru-paragraphs.jsonl`、对齐账骨架与 `fb2.rs` 整体回退；卷 IV 收口可按 ADR-0144 回退底本登记。
5. **边界**：不改 `zh/`、`sep-core/` 上游副本、`C:\Users\ykla\Documents\SEP-CN`；俄译本受版权保护，保留 `RIGHTS.md` 说明；`_sources/` 不入 Git；工具禁 `unsafe`、不新增 Python。

## 9 八路并行编排（rev 8，2026-12-23）

1. **lane 定义**：平衡八路——`V2.1`／`V2.2` 切卷 II、`V1.1`／`V1.2` 切卷 I、`V3+4`＝卷 III→IV、`V5+8`＝卷 V→VIII、`V6`、`V7`；并路 lane 卷内按序、卷间不混写；不改任务节点定义（节点仍为 B1–B8／C1–C8／D1–D8／E1–E8）。
2. **负载与关键路径**：页当量 50,252、页读 150,756；最长段 16.5%（V3+4），B 段加速上限 **6.1×**；按卷整包八路仅 3.41×。
3. **放行门**：该卷 K2 全绿（页数守恒、页图同哈希、双轨词级 token 覆盖达该卷标定门槛）方可开该卷 lane；渲染源只许 `_sources/clean/`；卷 II／VI 底本无文本层，见证本取对校多本交叉；L1 由 **D-24**（2026-12-30）重开（D-20 撤销），内容形态门随 L2–L4 执行，不再整体豁免。
4. **责任与汇合**：C／D／E 的卷级责任唯一落在该卷 lane；E 组维持单写者与卷内流水，不并行写 `en/`。
5. **写域**：见 `spec.md` §1.4；`en/`、`thorndike-core/`、`errata.jsonl`、两份登记与四件套由主会话单点。
6. **提交与并发**：按卷域分批提交，信息含卷／组／页区间；单树并行下同一时刻只允许一个会话跑 `git add／commit`，门禁只跑本卷域。
7. **冻结**：`rules/`、两份 sources 登记与 lint 配置全窗口冻结；变更须 ADR 并广播全部 lane。
8. **回退**：撤本节与八张 lane 卡，即回落 rev 7 串行顺序；不影响已入台账。

## 10 内容形态适配计划（rev 9，2026-12-23，D-19）

1. **规则正本**：`content-forms.md` §1–§9 与任务书 R-20–R-26；`spec.md` §2.3 第 8–14 条为验收口径。L1 只把它落成契约、Schema 与工具，不再另拟规则。
2. **L1（已重开，D-24）**：`contracts/content-forms.md`＋三份 JSON Schema 2020-12＋Rust `content check` 已就位；D-20 的“八卷普查未发现六类”已被卷四 p.261 证伪（`results/2026-12-30-d20-supersede-l1-reopen.md`），故 L1 重开：合成夹具留作工具回归，真实页试金石随 lane 首遇内容形态页补做。
3. **L2（随 B）**：每卷逐页登记 `content_types`／`content_regions`／`content_status`；生成 `content.jsonl`／`characters.jsonl` 与图版候选；表格 `table_model`、图版 `figure_model`、公式 `printed_form`、符号码位；C 前完成。
4. **L3（随 E）**：Markdown 表、`en/assets/<volume>/manifest.json` 与图版链接、公式定宽块；`content check` 与 markdownlint 同批；E9 前完成。
5. **L4（随 F）**：内容页覆盖率、单元格守恒、资产哈希、未解释符号、`other`／未编码项复算；F5 前完成并并入收口报告。
6. **门与回退**：某卷 K2 全绿即开 lane；L1 已按 D-24 重开、L2–L4 恢复执行。回退 L 组即撤 L1–L4 产物与 `content` 子命令，001 回落 rev 8；既有台账不动。
7. **边界**：不改 `zh/`、`rules/`、`baseline/transcription/` 既成台账、`sep-core/` 上游副本；`_sources/` 与中间候选不入 Git；资产只收裁切图与 manifest。
