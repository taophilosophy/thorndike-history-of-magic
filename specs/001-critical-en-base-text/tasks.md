# 001 任务勾选摘要（`tasks.md`，rev 15，含 2027-01-02 执行补遗）

* 正本：`ren-wu-shu-001.md`；验收：`spec.md` §0.5；顺序：`plan.md`；记录：`execution-log.md`
* 状态词见任务书 §0.1。**A1–A6 已完成（A1 随 rev 2／3／5／6／7／8／9 更新；A4 不重做、不覆盖）；A5 三页试金石完成；B0、C0 完成；H1–H6 全部完成（2026-12-22／12-23）；I1 完成、J1–J3 完成（2026-12-22 初成、2026-12-30 改判部分完成、2027-01-01 按 ADR-0170 复绿回填完成）；G1、G3 完成、G2 部分完成；B6 卷 VI 首批 12 页为单轮旧流程，rev 5 合规为零、待重做；B1–B8 转平衡八路 lane（V2.1／V2.2、V1.1／V1.2、V3+4、V5+8、V6、V7）执行；A7、C1–C8、D1–D10、E0／E1–E9、F1–F5 已批准待执行；K1 已完成（2026-12-23）；K2 已完成（2026-12-28）；K3 已完成（2026-12-28）；I2、J4 待执行；L1 由 **D-24 重开**（2026-12-30，D-20 撤销：卷四 p.261 实证整页旋转排表）；L2–L4 恢复随 B／E／F 执行（尚未完成）。** 现行定义共 **72** 节点（原 68＋L1–L4），已完成 **23**（2027-01-01 口径：原 20 项＋J1–J3 三项复绿回填；L1 仍为“重开”未收口，L2–L4 随 B／E／F 执行未完成）；历史 15／17／18／19／20／24 为中间口径，以本条为准。历史 50 节点计数（8/50）见 `results/2026-12-19-progress-and-structure-check.txt`。

## A 组 立项、基准、证明与 PDF 检索

| 任务 | 状态 | 验收要点 | 证据 |
| ---- | ---- | -------- | ---- |
| A1 任务书与四件套 | 完成（rev 1 2026-12-16；**rev 2 2026-12-18**；**rev 3 复核补遗 2026-12-20**；**rev 5 D-14 2026-12-21**；**rev 6 D-15 2026-12-21**；**rev 7 D-16／D-17／D-18 2026-12-22**；**rev 9 D-19 2026-12-23**） | 任务书＋spec/plan/tasks/execution-log 齐备；适配 ADR-0127–0130、逐段比较、TEI P5、标准矩阵、页数注释、PDF 检索；rev 3 同步宪法 v1.1.1／ADR-0134–0136 与 C0／E0（不执行）；rev 5 落实 D-14/B0；rev 6 编入 H 组 H1–H6；rev 7 新增 I／J 组、D-16 默认正确文本原则与 58 本口径；rev 9 新增 R-20–R-26、§1.1 与 `content-forms.md`、L 组 L1–L4 | `specs/001-critical-en-base-text/`、`content-forms.md`、`results/2026-12-20-001-full-review.md`、`results/2026-12-22-errata-i1.md`、`results/2026-12-22-ru-fb2-conversion.md`、`execution-log.md` 2026-12-22／12-23 条 |
| A2 Lean 4 形式化证明 | 完成 | Lean 4.37.0 编译 exit 0、无 `sorryAx`、无 Mathlib | `bin/lean/Thorndike001.lean`、`results/lean-check.txt` |
| A3 立项包机检 | 完成（2026-12-18 复核） | doc-size 通过；新增 md markdownlint 0 error；新增文件不产生 repo 错误 | `results/a3-checks.txt`、rev 2 门禁输出 |
| A4 副本基线登记 | 完成（2026-12-18 补遗；**不得重做或覆盖**） | 43 行无缺无重、哈希对账 0 差 | `results/copy-registry.json`（`aea189ff…`）、`results/2026-12-18-a4-check.txt` |
| A5 三页试金石 | 完成（2026-12-18） | 卷 I p.12、卷 III p.5、卷 VIII p.5 直读转写；台账、版式与 lint 通过 | `results/2026-12-18-trial-stones.md`；`_sources/ocr/<copy_id>/` |
| A6 PDF 候选检索与清单 | 完成（2026-12-18；只查不下载） | 额外候选与高清升级候选清单留档；标明可得性、页数、ppi、印次线索；未下载 | `results/2026-12-18-pdf-candidates.md`；`execution-log.md` |
| A7 候选取用、下载／借阅与登记 | 已批准（待执行；2026-12-20 D-12） | 批准记录；新文件哈希／页数／印次核验；`check sources`／`check all` 通过；A4 不覆盖；各卷初版初印转写本清单明确 | 待执行；依据 `2026-12-18-pdf-candidates.md` |

## B 组 逐副本全页转写（进行中）

| 任务 | 状态 | 范围 |
| ---- | ---- | ---- |
| B0 多轮独立直读与多语种结构校验工具链（前置，rev 5） | 完成（2026-12-21 工具链；证据补齐 2026-12-22；试金石 3 页每页 ≥3 个 `ok` 轮次但未达共识，`needs_extra_round`，页面不标 `ok`） | 在 `thorndike-core/` 以 Rust 实现轮次记录校验／比较与 ALTO 4.4 导出（禁 `unsafe`、不新增 Python、不改 `sep-core/`）；≥3 页试金石通过；证据 `thorndike-core/src/rounds.rs`、`results/b0-trial/`、`results/2026-12-21-b0-tool-trial.md` |
| B1–B8 | 进行中（2026-12-18 起；卷 VI 底本扫描页 1–12 已完成，共 12 页：ok=5、blank=7；后续批次已批准（待执行）；L1 按 D-24 重开（D-20 已撤销）；K2 已完成（2026-12-28），卷级放行按 K2 与 L1 门径现行口径执行） | 卷 I–VIII 全部已登记副本（现 58 本；批准新增同步纳入）逐页会话直读转写；**每页先做版式结构分析（`layout.jsonl`）＋内容形态登记（`content_types`／`content_regions`／`content.jsonl`／`characters.jsonl`，`content-forms.md` §1–§7）**；含 `paragraphs.jsonl` 段落切分与脚注键 `fn<印刷页>-<原书序号>`（原书按章连续编号保留原序号）；每卷本数 10/14/5/5/5/7/7/5 |

## C 组 逐段对齐与版本比较（已批准；C0 完成，C1–C8 待执行）

| 任务 | 状态 | 范围 |
| ---- | ---- | ---- |
| C0 比较工具链前置（补遗，2026-12-20） | **完成（2026-12-21）** | 在 `thorndike-core/` 以 Rust 实现 TEI P5→JSONL 解析／投影／XML 与计数校验工具＋`thorndike tei check\|project` 入口（禁 unsafe、不新增 Python、不改 `sep-core/`）；≥3 段试金石通过（含结构差异、跨页段落、多副本同读）；证据：`contracts/tei-jsonl.md`、`results/2026-12-21-c0-tool-trial.md`、`results/c0-trial/`、`thorndike-core/src/tei.rs` |
| C1–C8 | 已批准（待执行；依赖 C0 通过） | 卷 I–VIII 页级对齐＋逐段读数矩阵；表格按单元格、公式按 `printed_form`、符号按码位比较；差异分类含 `table_structure`／`formula`／`symbol`／`glyph`，未分类 0；`variants.tei.xml` 正本与 `variants.jsonl` 投影 |

## D 组 异文逐条裁定（已批准；待执行）

| 任务 | 状态 | 范围 |
| ---- | ---- | ---- |
| D1–D8 | 已批准（待执行） | 卷 I–VIII 逐条裁定；D-16／ADR-0145 默认正确文本（重印／再版优先；初印留证；手滑直改不出注、实质性差异或残留错误出注；所有差异入 `baseline/errata/errata.jsonl`）；表格按单元格／结构、图版按图注／有无、公式按印本、符号按码位分层；`verdict`／证据入 TEI＋JSONL |
| D9 勘误登记 | 已批准（待执行；全局勘误表建表 I1 已完成 2026-12-22） | 原书疑点与所有差异入 `baseline/errata/errata.jsonl`（`thorndike errata check` 校验、`errata.md` 由工具生成） |
| D10 升级用户裁定 | 已批准（待执行） | `unresolved` 逐条清单交用户 |

## E 组 `en/` 正本装配（已批准；待执行）

| 任务 | 状态 | 范围 |
| ---- | ---- | ---- |
| E0 既有 000 阶段试点页归并（补遗，2026-12-20） | 复核完成（2027-01-02，待批准处置；前置 33 件判红已经 ADR-0192 验收放行） | 对 `en/Volume_I.../01_Introduction.md`（印刷页 1–11 试点）与 `baseline/transcription/vol1/`（各 11 行）按初版初印基准逐页核对；差异与处置（保留／补改／重做／替换）按批准执行；产物 `results/e0-legacy-pilot-review.md`（11 页表、23 项差异断言、建议保留现状）；判红处置见 ADR-0192 与 `results/2027-01-01-approved-rulings-verification.md` §3.2 |
| E1–E8 | 已批准（待执行） | 卷 I–VIII `en/` 正本与台账装配；页锚注释 `<!-- p.N -->`／`p.xii`／`scan.N` 按初版初印印刷页放置（表格内页锚随单元格词界）；Markdown 表、图版 `../assets/<volume>/<file>` 链接与 manifest、公式 `text` 定宽块按 `content-forms.md` §8 装配 |
| E9 门禁 | 已批准（待执行） | markdownlint 只读全绿、`thorndike check repo` 与 `thorndike content check` 相关门禁全绿；页锚、台账、表格单元格、资产 manifest 与符号码位守恒 |

## F 组 验收与独立复算（已批准；待执行）

| 任务 | 状态 | 验收要点 |
| ---- | ---- | -------- |
| F1 覆盖复算 | 已批准（待执行） | 全部已登记副本页覆盖、段落覆盖、内容页覆盖与异常页独立重算一致；A4 未覆盖、A7 登记合法 |
| F2 差异闭合复算 | 已批准（待执行） | 原始差异＝已分类；裁定覆盖 100%；TEI↔JSONL 守恒；未裁定 0 或已批准；初版初印权威执行；表格／图版／公式／符号差异均已分类 |
| F3 门禁复跑 | 已批准（待执行） | markdownlint、`check repo`、`content check`、Lean 重编译、标准矩阵引用核验通过；资产哈希 0 差 |
| F4 边界核验 | 已批准（待执行） | `zh/` 无改动；PDF 未入库；排除项未混入；无本地 OCR／LLM 调用；`en/` 无 PUA／控制字符／禁止 HTML／TeX；**`witness check`（K3 并入）**：`witness check --archive _sources/archive/derived-pdfs.tar --originals _sources/archive/originals.tar baseline/witnesses/textlayer/registry.json` 退出 0、0 error、0 warning（`copies=48`、`archive_verified=48`、`originals_verified=48`） |
| F5 收口报告 | 已批准（待执行） | `results/001-final-report.md` 归档（含表格／图版／公式／符号统计与未解释项） |

## G 组 登记维护（G1 已随 000 复核完成；G2 待 F5；G3 本批完成）

| 任务 | 状态 | 验收要点 | 证据 |
| ---- | ---- | -------- | ---- |
| G1 `sources.json` 元数据校正 | 已执行（2026-12-17，随 000 复核／ADR-0127；提交 `7d9f52b`） | 卷 II 核验状态、卷 III–V 印次注记如实；`check sources` 43 本口径通过（2026-12-22 起为 58 本口径） | `baseline/sources.json`、`baseline/alt-sources.json`、`_sources/audit/baseline_verification-2026-12-16.md` |
| G2 版次证据留档 | 部分完成：`baseline/README.md` 与 000 复核报告已引用；001 最终报告（F5）未建 | 核验／抽校结论接入报告引用 | `_sources/audit/baseline_verification-2026-12-16.md`、`baseline/README.md`、`specs/000-book-project-bootstrap/results/2026-12-17-full-review.md` §3 |
| G3 文字基准与规则同步 | 完成（2026-12-18） | ADR-0130、`rules/00-book-project.md` §1.2、`baseline/README.md`、`baseline/sources.json` 注记、`specs/000` 历史注记同步；A4 保持原貌 | ADR-0130、`rules/adr/README.md`、`execution-log.md` |

## H 组 2026-12-21 安全审计与质量整改收尾（补遗，rev 6；用户指示并入 001）

| 任务 | 状态 | 范围／验收要点 | 证据 |
| ---- | ---- | -------------- | ---- |
| H1 卷 I p.1–11 1923 底本溯源核订（R4） | **完成（2026-12-23）** | 新底本 `_sources/vol1_1923_umich.pdf` 扫描页 47–57 ↔ 印刷页 1–11；页锚／边注／脚注键／源哈希／layout 核对；异文候选逐条登记交 D 组；产出 `results/2026-12-21-vol1-p1-11-1923-provenance-review.md`；不静默覆盖 1923 读法 | `results/2026-12-21-vol1-p1-11-1923-provenance-review.md`、`state/audit-vol1-1923/`（不入库）、`baseline/transcription/vol1/{pages,layout}.jsonl` |
| H2 卷 VI 首批 12 页台账入库与机检（R5） | **完成（2026-12-22）** | 迁入 `_sources/ocr/vol6_arlima/{pages,layout}.jsonl` → `baseline/transcription/vol6/`（各 12 条）；按 `pages.md` 装配 `en/Volume_VI.../00_Front_Matter.md` 的 `scan.1–6`／`p.i–vi` 页锚；`check transcription`、`check repo`、en lint 通过；注明 B6 旧单轮缺口，不追认为 rev 5 合规 | `results/2026-12-21-vol6-ledger-migration.md`、台账与 en 文件 |
| H3 sep-core 假绿与健壮性余项清点处置（R9 余项） | **完成（2026-12-23）** | 核查 `math_zh`／`style`（pairs）／`terms` 缺输入与旧报告、五轴 gate 旧报告、`progress`／`stage_of`／`replay_state`、`catalog`／`stages` 排序；可修则修并补测，否则登记 `BOOK-ADAPTATION.md` §3／`specs/082`；无空跑绿；不以 `sep check --all` 作本书门禁 | `results/2026-12-23-r9-residual-review.md`、`BOOK-ADAPTATION.md`、`specs/082` |
| H4 全量门禁复验与覆盖率实测 | **完成（2026-12-23）** | 跑齐 fmt／clippy／test／doc／deny／分 crate 覆盖率（thorndike ≥90%、sep ≥60%）／`sep termbase` 六项／`check repo`／`check all`（58）／en 只读 markdownlint 与默认面基线；核对 `zh/` 未改、无 `_sources/`／`state/` 入库、无 unsafe／新增 Python；输出 `results/2026-12-23-audit-gates.txt` | 命令输出、测试与覆盖率数字 |
| H5 文档与治理收口 | **完成（2026-12-23）** | `CHANGELOG.md` 审计条目；ADR-0141 追加验证结果；清理 `60`／`52`／`35`／`43` 活跃漂移（历史注记不改写）；更新 `BOOK-ADAPTATION.md` 测试计数、`thorndike-core/README.md` 覆盖率、`execution-log.md` 历史 60 口径勘误；核对 082／ADR-0142 与各安全文档一致 | 文档 diff、H4 输出、日志追加 |
| H6 审计改动集终审、提交与（经指示的）推送 | **完成（2026-12-23）** | 核对 diff 与未跟踪文件归属，区分 D-13／D-14 并行改动；不纳入 `_sources/`、`state/`、临时物、`zh/`；小步中文提交；用户明确要求时再推送并核对 `origin/main`；记录 commit hash | `git status`／`git log --stat`、提交与推送输出 |

## I 组 全局勘误表（rev 7，D-16／ADR-0145）

| 任务 | 状态 | 范围／验收要点 | 证据 |
| ---- | ---- | -------------- | ---- |
| I1 全局勘误表规范、Schema、工具与建表 | **完成（2026-12-22）** | `baseline/errata/errata.jsonl`＋JSON Schema 2020-12＋工具生成 `errata.md`；`thorndike errata check`／`render --check`；原则映射机检（手滑直改不出注、实质性差异或残留错误出注、所有差异登记）；先录卷 IV E-0001–E-0004；契约、README、规则与 ADR-0145 同步 | `baseline/errata/`、`thorndike-core/src/errata.rs`、`contracts/errata-jsonl.md`、`results/2026-12-22-errata-i1.md` |
| I2 差异全量登记与维护 | 待执行（随 B／C／D 组） | 随逐段比较登记全部已核实差异；分类／处置／出注字段一致；`unresolved` 与 D10 一致；每批重跑 check 与 render；D 组闭合时覆盖率 100% | `baseline/errata/errata.jsonl`、`errata.md`、`results/` 各批统计 |

## J 组 俄语出版译本对照（rev 7，D-17／ADR-0146）

| 任务 | 状态 | 范围／验收要点 | 证据 |
| ---- | ---- | -------------- | ---- |
| J1 俄语 FB2 契约与 Rust 工具 | **完成（2026-12-22 初成；2026-12-30 改判部分完成；2027-01-01 按 ADR-0170 回填完成）** | `baseline/ru-sources.json`；`thorndike fb2 check`／`render --check`；`baseline/ru-paragraphs.jsonl` 1:1 清单；对齐账 Schema 与空骨架；`ru/README.md`、`.gitbook.yaml`、`RIGHTS.md`、`layout.json`／`rules/01` 同步 | `thorndike-core/src/fb2.rs`、`baseline/ru-sources.json`、`baseline/ru-paragraphs.jsonl`、`contracts/ru-fb2.md`、`results/2026-12-22-ru-fb2-conversion.md` |
| J2 卷 I 第 1–12 章转换与段落守恒（Книга I） | **完成（2026-12-22 初成；2026-12-30 改判部分完成；2027-01-01 按 ADR-0170 回填完成）** | `ru/Volume_I.../` 前言＋第 1–12 章＋前置页；`ru/SUMMARY.md`；865 块（786 正文／6 题词／1 诗歌／72 脚注；边注 431）；源 `<p>` 与渲染段 1:1 守恒；lint 0 issue | `ru/`、`baseline/ru-paragraphs.jsonl`、`results/2026-12-22-ru-fb2-conversion.md` |
| J3 卷 II 第 13–23 章转换与段落守恒（Книга II） | **完成（2026-12-22 初成；2026-12-30 改判部分完成；2027-01-01 按 ADR-0170 回填完成）** | `ru/Volume_I.../` 前言＋第 13–23 章；`ru/SUMMARY.md`；507 块（449 正文／2 题词／1 诗歌／55 脚注；边注 264）；1:1 守恒；lint 0 issue | `ru/`、`baseline/ru-paragraphs.jsonl`、`results/2026-12-22-ru-fb2-conversion.md` |
| J4 翻译阶段交叉比较与英俄对齐账 | 待执行（随翻译阶段） | 按章对照 `ru/`；补录 `baseline/ru-en-alignment.jsonl`；俄译本仅作参考，不作文字基准或异文裁定依据；不得据以静默改写 `en/`；对齐覆盖已译章节 | `baseline/ru-en-alignment.schema.json`、`baseline/ru-en-alignment.jsonl`、翻译批次记录 |

## K 组 PDF 文本层剥离与见证本（rev 8，ADR-0150）

| 任务 | 状态 | 范围／验收要点 | 证据 |
| ---- | ---- | -------------- | ---- |
| K1 工具、契约与探测 | **完成（2026-12-23）**：58 本探测表（`yes` 46／`no` 12／`garbage` 0）＋工具试金石＋B 轨对拍账出齐；契约 `contracts/textlayer-witness.md` 与 `thorndike witness extract｜strip｜project｜check` 就位 | `witness extract｜strip｜project｜check`；契约 `contracts/textlayer-witness.md`；双轨（纯 Rust 与 poppler）实现；探测 58 本文字层与 producer | `results/001-k1/2026-12-23-textlayer-probe.md`、`results/001-k1-tool/2026-12-23-k1-tool-trial.md`、`results/001-k1-btrack/2026-12-23-btrack.md` |
| K2 全量剥离、抽取、对拍、清洗、归一化 | **完成（2026-12-28）**：两波 58 本（45 本剥离／13 本 no-op），四项审计与页框 0 差异；ADR-0152 §3.4 附表 13 行标定（卷 IV 底本 `not_used`，词界缺陷已修、L6 0.2163→0.969 仍低于门槛）；259 页 `disputed` 回页图 0 例 `missing_line`，分类回写 122 `disputed_reviewed_no_missing`／71 `layout_complex_index`／64 `not_applicable`／2 `layout_special`；4 处 `unclear`／另案销案；45 本 1,152 页渲染哈希 `unexpected=0`；活动渲染正本已由 084-W／ADR-0158 统一 `_sources/clean/` | textfree 副本作唯一渲染源（现 `_sources/clean/`）；`pages.jsonl` 明文入库；页数守恒与页图同哈希；**双轨词级 token 覆盖达该卷标定门槛（ADR-0150 条 4.5／附表）**；`disputed` 由主会话回判 | `results/001-k2/2026-12-24-k2-vi-i-ii.md`、`results/001-k2-wave2/2026-12-24-k2-iii-iv-v-vii-viii.md`、`results/001-k2/2026-12-25-disputed-visual-review.md`、`results/001-k2/2026-12-28-disputed-disposition.jsonl`、`results/001-k2/2026-12-28-disputed-disposition.md`、`results/001-k2/2026-12-25-render-hash-audit.md`、ADR-0152 附表 |
| K3 登记与门禁 | **完成（2026-12-28）**：45 本入册 39,444 页＋`baseline/sources.json` `text_layer` 补登 8 条（2026-12-24）；`witness registry` 48 条重塑与 `witness check` 跑绿（086，2026-12-27）；`witness check --archive` 48/48 归档校验（2026-12-28）；`witness check` 并入 F4 边界核验（F4 定义增列命令与判据，实测退出 0、0 error／0 warning；F4 整体执行随 F 组） | 补登两份 sources 的 `text_layer`；`witness check` 并入 F4 边界核验 | `results/001-k3/2026-12-24-witness-registry.md`、`results/2026-12-28-k3-f4-witness-gate.md`、`specs/086-witness-registry-align/execution-log.md`、`specs/084-watermark-clean/execution-log.md` |

## L 组 内容形态适配（rev 9，D-19）

| 任务 | 状态 | 范围／验收要点 | 证据 |
| ---- | ---- | -------------- | ---- |
| L1 契约、Schema、工具与试金石 | **重开（2026-12-30，D-24）**：契约／Schema／工具／夹具已就位（24 项单测）；D-20 的 `not_applicable` 被卷四 p.261 证伪，真实页试金石随 lane 首遇内容形态页补做；卷四 p.261 表台账已建（`baseline/transcription/vol4/`） | `contracts/content-forms.md`＋三份 JSON Schema 2020-12＋Rust `content check`；≥4 页试金石覆盖实际存在的类别（表格／图像／公式／特殊字符；每页 ≥3 轮；不存在类别记 `not_applicable`）；**L1 契约／Schema／工具为 lane 前置（已就位）；真实页试金石随 lane 首遇内容形态页补做，补做前内容形态页 `content_status` 不得标 `ok`、不得入 E（ADR-0187）** | 契约、Schema、`results/l1-trial/`、`results/2026-12-24-l1-tooling.md`、`results/2026-12-24-l1-page-survey.md` |
| L2 随 B lane 登记与转写 | 待执行（D-24 恢复，随 B lane） | 每页 `content_types`／`content_regions`／`content_status` 与 `content.jsonl`／`characters.jsonl`；未解释符号 0；C 前完成 | `baseline/transcription/<vol>/{content,characters}.jsonl`、`results/l2-vol<N>.json` |
| L3 随 E 装配与资产入库 | 待执行（D-24 恢复，随 E） | Markdown 表、只裁原图、`en/assets/<volume>/manifest.json`、公式定宽块；资产哈希 0 差；表格单元格守恒；E9 前完成 | `en/assets/<volume>/manifest.json`、`results/e*-content.txt` |
| L4 随 F 独立复算 | 待执行（D-24 恢复，随 F） | 内容页覆盖率 100%、表格单元格守恒、未解释符号 0、资产哈希 0 差；F5 前完成 | `results/l4-content-recount.json`、F 报告 |

## 计数口径

* 有效扫描本：8（底本）＋50（`alt`）＝**58**（2026-12-22 卷 IV 收口，ADR-0144；A4 原台账 43 本保持原貌，变更见 `results/copy-registry-addendum-2026-12-21.json` 与 `results/copy-registry-addendum-2026-12-22.json`）；批准新增后以新登记为准；任务书与 `spec.md` 同口径。
* 排除：ABBYY 5 个、calibre 电子书、`witnesses/` 文本与 OCR。
* 轮次：A1–A6 已完成（A4 为 2026-12-18 补遗，不覆盖）；A5/B0 试金石已完成；B 组进行中；A7、C、D、E 各卷各批；F／G 收口批；H1（2026-12-23）、H2（2026-12-22）、H3（2026-12-23）、H4–H6（2026-12-23）完成；I1 完成（2026-12-22）、J1–J3 完成（2027-01-01 回填），I2、J4 待执行；K1 完成（2026-12-23），K2／K3 完成（2026-12-28）。
* 节点计数：原 50 节点（A1–A7、B1–B8、C1–C8、D1–D10、E1–E9、F1–F5、G1–G3）；rev 3 补遗新增 **C0、E0**；rev 5 新增 **B0**；rev 6 新增 **H1–H6**；rev 7 新增 **I1–I2、J1–J4**；rev 8 新增 **K1–K3**；rev 9 新增 **L1–L4**；现行 **72** 节点；已完成 **23**（原 8 项＋C0＋B0＋H1–H6＋I1＋K1＋K2＋K3＋J1–J3＝23；L1 于 2026-12-30 因 D-24 撤销 D-20 由“完成”退回“重开”，仍待真实页试金石收口；J1–J3 曾于 2026-12-30 因 `fb2 render --check` 红门由“完成”改判“部分完成”，其后由 ADR-0170 修正前言路径并入 `check all`／`repo`（2026-12-31 ADR-0173 补齐缺源跳过），2027-01-01 按 ADR-0170 回填报批条件复绿并随本批提交回填“完成”）；I2、J4 待执行；L1 重开、L2–L4 待执行（随 B／E／F）；历史进度 `results/2026-12-19-progress-and-structure-check.txt` 的 8/50 为历史口径，不改写。
* B 组执行主体：rev 8 起改由平衡八路 lane（`V2.1`／`V2.2`、`V1.1`／`V1.2`、`V3+4`、`V5+8`、`V6`、`V7`）承接；lane 不改节点定义，卷内 C／D／E 责任唯一落该 lane；**放行门（D-25／ADR-0187，2027-01-02 裁定 A）**：该卷 **K2 全绿**（ADR-0150）方可开该卷 lane；L1 契约／Schema／工具为 lane 前置（已就位），L1 真实页试金石随 lane 首遇内容形态页补做，补做前内容形态页 `content_status` 不得标 `ok`、不得入 E（原 2027-01-01 注所记“K2＋L1 双门”冲突已由 ADR-0187 统一，不再作为第二道卷级门）。
