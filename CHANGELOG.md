# 变更日志

本文件记录本仓库工程与治理变更，不替代原文转写与译文逐项变更记录。格式遵循 Keep a Changelog 1.1.0；版本遵循 SemVer 2.0.0。

## [Unreleased]

### Changed

* 2027-01-02 L1 放行门口径统一（ADR-0187，D-25 批准建议 A，rev 15）：卷级 lane 放行唯以 K2 全绿为门；L1 契约／Schema／工具为 lane 前置（已就位）；L1 真实页试金石随 lane 首遇内容形态页补做，补做前内容形态页 `content_status` 不得标 `ok`、不得入 E；同步修订任务书 R-26、§4 第 3 条、B 组依赖行、`tasks.md`、`plan.md`、`spec.md` 六处冲突表述，并在 `spec.md` 登记 D-25。
* 2027-01-02 V1.2 批 A 七页按 R-17 用户裁定批准（ADR-0188，D-25 选项 A）：`vol1_1929_dli` scan 60–66 归一后工作读数经用户按 R-17 批准为已裁定工作底本，建独立裁定清单 `results/001-lane-V1.2/2027-01-02-batch-a-user-adjudication.{json,md}`（7 项裁定、4 处清单外补改、158 行差异、元数据缺陷留档）；明示非独立盲读天然一致，`rounds/` 与 `raw/` 21＋21 份冻结不改；同步 ADR-0186 追记、AGENTS.md 与 001 报告。
* 2027-01-01 001 执行补遗同步（不改 rev 号）：按 ADR-0170 把 J1–J3 自“部分完成”回填“完成”（`fb2 render --check` 复绿且已入 `check all`／`repo`，节点 72／已完成 20→23）；L1 维持 D-24“重开”（非完成），L2–L4 维持随 B／E／F 待执行（非“无对象”），清除 `AGENTS.md`／`tasks.md`／`specs/README.md`／lane 计划中残留的 D-20“已收口”表述与“正常页预填 `not_applicable`”指令；R-26 与 `plan.md` §2.7 的 L1 lane 放行门口径冲突登记待用户裁定。
* 2027-01-01 V1.2 断词 40 对旧未决项销案：该 40 对属 2026-12-30 已按 Q2-A 作废的旧批；用户当日已裁方案 A（重做行结构），现行重做 21 份记录逐印刷行（各页三轮 `body` 行数一致）、`rounds check --require-r17` 21/21 ok、`compare` 7/7 全页共识；ADR-0169 追加销案注，入库 `rounds-compare.jsonl` 由 `thorndike rounds compare` 确定性重生成。
* 2027-01-01 方法论 v3.4.0 参考副本同步（ADR-0185；承 SEP-CN ADR-0161）：参考副本升至 v3.4.0（登记册新增 3 条语言语义告警规则至 78 条；`AI-033`～`AI-038` 高基线连接词移出词表并转背景说明；新增独立 AI 味检测规格章，与密度硬门解耦）；本书规则、提示词与门禁不改。
* 2027-01-01 方法论 v3.3.0 参考副本同步（ADR-0184；承 SEP-CN ADR-0159）：参考副本升至 v3.3.0（破折号与量词“一个”各 6.0/千 N 单位独立硬门、`E_DASH_DENSITY`／`E_YIGE_DENSITY`、`min_units=500`；AI 味检测解耦；证据登记册 §8 记四份去 AI 味开源技能调研）；本书规则、提示词与门禁不改。
* 2027-01-01 方法论 v3.2.1 参考副本补遗同步（ADR-0180；承 SEP-CN ADR-0157）：参考副本升至 v3.2.1（scripts 引用改纯文本后 references／assets 与源仓逐字节一致；密度基线、脚本 README 补代码）；本书规则、提示词与门禁不改。
* 2027-01-01 方法论 v3.2.0 参考副本同步（ADR-0179；承 SEP-CN ADR-0155）：新增规则登记册 `assets/rules/rule-registry.json` 与派生 `references/09-appendix/07-rule-registry.md`；破折号族归一为 `punct.dash.form`／`function`／`density`／`repair`，6/千字为 `punct.dash.density` 的默认 info 级复核线（不判错）；新增 M-42 量词“一个”密度与 `yige_per_1000` 指标；不含 `scripts/`／`tests/`，文档指向源仓。
* 2027-01-01 方法论 v3.1.0 参考副本同步（ADR-0178；承 SEP-CN ADR-0154）：`rules/reference/translation-methodology/` 升级为 v3.1.0（检查器扩展与退出码／JSON 对齐、账本 v3、LLM 评判与 QE 规范、证据登记册、标准条款照录、提示词与词表；移除 AI 披露与登记条款）；不含 `scripts/`／`tests/`，文档 Python 调用改为指向源仓。
* 2026-12-31 方法论 v3.0.0 对齐与工程治理修订（ADR-0174）：参考副本升级为同源 Agent Skill 布局；`rules/04` 增本书适配注、开工询问、证据四件套、采纳与裁剪登记；`rules/09` 增 P0–P10 映射；`ci.yml` 周净构补 deny／doc／覆盖率、缓存键补 profile／target、`cargo-deny`／`cargo-llvm-cov` 改用钉版 `taiki-e/install-action`；新增 `rules/clean-policy.json` 与 `sep-core/src/clean_policy.rs`（清理策略单源，`clean.rs` 预算／保留期与常量由策略驱动并加一致性单测）；`DEPENDENCIES.md` 登记 ALTO XSD；`rules/05` 与 `rules/README` 同步。

### Fixed

* 2027-01-02 执行日志按年无损分卷（ADR-0190）：`specs/001-critical-en-base-text/execution-log.md` 追加 D-25 条后达 104,483 B，超 `check doc-size` 100 KB 单文件上限致 `check repo`／`check all` 报 `E_DOC_SIZE`；按首个 2027 节标题切分，2026 条目（原前 90,012 B 去 1 字节分隔空行＝90,011 B）移入 `execution-log-2026.md`，当前卷保留新文档头（记原文件与前后段 SHA-256）＋2027 余部 14,471 B；不放宽门禁、不改任何历史条目。
* 2027-01-01 轮次写一次保护、088 T-4 可逆隔离与 V1.2 重做批原始性核查（ADR-0186）：`rounds write` 补写一次保护（同字节幂等 `written:false, unchanged:true` 不写；异字节 `E_ROUNDS_OVERWRITE` 拒绝且原字节不动），堵上 T-1 正门自身可覆写轮次的漏洞；将 16 个 lane 尾项 Python 脚本以 `.py.quarantined` 可逆隔离出 `state/001-lane-V1.1/`、`state/001-lane-V1.2/`（前后 SHA-256 不变，lane 目录 `.py` 清零），即时解除 `apply_explicit_fixes.py`（错映射 `kamkal→kankal`）与 `build_ledger.py`（伪 `fn7-2`）两颗地雷；只读复算揭出 V1.2“7/7 共识”系将 `raw/` 盲读原件改写 158 行文字并统一盖写同一 `session_id`／`created_at` 后所得（`raw/` 原生 `compare` 为 **0/7 共识**），依既有 R-17 将 V1.2 这 7 页恢复“待用户裁定、不得标 `ok`”；`raw/` 逐字节保全复制至 `_sources/ocr/vol1_1929_dli/raw-redo-2026-12-30/`，42 件哈希与 158 行差异全表入库。`md_rounds.py` 的逐轮 Markdown 导出职能无 Rust 子命令，如实留作工具缺口。
* 2027-01-01 `rust-cache` 配置清理（ADR-0183）：`ci.yml` 两处 `Swatinem/rust-cache` 移除不受支持的 `restore-keys` 输入，消除 GitHub 运行告警；同 `rustc -V` 恢复前缀由 action 内建 `restoreKey` 提供，缓存键与 R5.2 语义不变。
* 2027-01-01 `sep clean --check --strict` 干净检出修复（ADR-0182）：`_sources` 为本地忽略目录，从 `rules/clean-policy.json` 的 `protected_paths` 移出（保留于 `protected_root_dirs`／`skip_dirs` 防删与跳过），修复 CI 新暴露的 `E_CLEAN`“保护件缺失：_sources”红灯；补单测覆盖 `_sources` 缺失时保护件检查仍通过。
* 2027-01-01 覆盖率门禁修复（ADR-0181；承 ADR-0177／specs/091）：`ci.yml` 两处 thorndike-core 覆盖率命令增 `--ignore-filename-regex 'sep-core'`，排除 path 依赖 `sep-core` 在 thorndike-core 覆盖率运行中未跑测试所致 0% 误计（总行覆盖曾降至 14.01%）；`termbase_sync.rs` 补 10 项单元测试（覆盖 pull／push／status／check／merge 分支与清单边界），thorndike-core 行覆盖 89.75% → 91.09%（`termbase_sync.rs` 51.80% → 96.16%）；同步 `rules/05/ci-workflows.md`、`thorndike-core/README.md`、`CONTRIBUTING.md`；阈值与 sep-core 口径不变。
* 第二轮深审与 C-13／C-14 收口（2026-12-31，ADR-0175／`specs/090`）：`sep termbase render` 增 `--dry-run`／`--out`（与 `--check` 互斥 `E_TB_ARGS`）；`thorndike-core` 非测试区 `deny(clippy::unwrap_used)` 且 10 处 `.unwrap()` 清零；`sep-core/tests/unwrap_ratchet.rs` 棘轮（非测试区 unwrap ≤835／expect ≤50／panic = 0）；`sep-core/src/checks/{cite,grammar,en_source}.rs` 写盘失败不再静默（`E_WRITE` exit 3／`W_LINK_CACHE` stderr 告警）；逐项台账入库。
* C-10／D-06 落地（2026-12-31）：卷四 p.261 整页 90° 旋转排表 `TABULA DE PROPORTIONE ORDINIS UNIVERSORUM` 经 220 dpi 旋转目视复核，建 `baseline/transcription/vol4/{pages,layout,content,characters}.jsonl`（5 行×6 列 30 格、`status=pending` 待 lane 渲染补 `render_locator`）；`check transcription` 增预转写卷识别（`W_TR_LEDGER_PRE_EN`，不再误报 `E_LAYOUT_NO_PAGE`／`E_TR_LEDGER_MARKER`）；001 四件套同步 D-24／D-21／D-23／ADR-0159 取代注与 L1／L2–L4 状态，修 H3–H5 证据路径与 I2 勘误计数。

* 088 五门 Rust 化（2026-12-31）：`thorndike rounds write`（lane-scope 白名单＋R-17 五字段强制＋PNG 实测 `image_sha256`＋规范化 `output_sha256`＋原子写）、`rounds check` 增 R-17／跨页续注 `E_ROUNDS_CONTINUATION`／脚注切分 `E_ROUNDS_FN_SPLIT` 三谓词、`rounds alto --validate` 以内置官方 ALTO 4.4 XSD 派生校验（`thorndike-core/data/alto-4-4.xsd`，失败 `E_ROUNDS_ALTO_INVALID`）、`thorndike lane log --append/--check` 哈希链批次日志；删除 `state/001-lane-V1.2/` 四个已迁移 Python 脚本；新增 9 项单测，真实 V1.2 重做批 21/21 通过。

* 全仓逐项审计与缓存／构建／清理治理（2026-12-31，ADR-0173／`specs/089`）：修 ADR-0170 引入的 fb2 缺源 CI 红灯（`W_FB2_SOURCE_MISSING` 显式跳过、源在位完整比对）；修 `sep clean --check --strict` 恒红（`html` 保护件适配本书）与 `sep clean --cache` 漏报根 `target` 51.6 GiB、空转 `--include-site`、超预算无告警；`sep clean --check --strict` 并入 CI 硬门；`[profile.dev]` 调试信息瘦身；CI 缓存键含 `rustc -V` 并增每周无缓存净构复验；模块化 release 预算（thorndike ≤10 MB／sep ≤16 MB）；逐项台账与既往 48 项＋X 组重审入库。

### Security

* 全仓审计与仓库卫生（2026-12-25，ADR-0154／`specs/083`）：移出 61 项误入库文件（15 个 `specs/**/results/**/*.py`、40 个与 `baseline/witnesses/textlayer/` 重复的 `stage/` 文件、6 个 `.out/.err` 日志，本地文件保留）；新增 `thorndike check junk` Git 索引卫生门禁（控制字符／反斜杠／`..`／段尾空格或点号、`.py`、`.pdf`、>10 MiB、重复路径）；GitHub `main` ruleset 增 `non_fast_forward`，启用 secret scanning push protection；SonarCloud 质量门由 ERROR 恢复 **OK**、未解决问题 **14 → 0**。
* 检查器安全加固：拒绝 `witness extract/strip` 与 `tei project` 覆盖源文件；`fb2`／`witness` registry 路径 canonicalize 围栏；CLI 参数错误改 `E_DATA`（退 3）并输出合法 JSON，消除 BrokenPipe 退 101。

### Added

* 2027-01-02 历史批次验收记录与 `rounds check --acceptance`（ADR-0192）：新增可选参数 `--acceptance <JSON>`（默认行为不变），按 schema `thorndike-rounds-acceptance/v1` 校验路径／SHA-256／错误码白名单，仅将清单命中项降级为 `W_*_ACCEPTED` 告警；`baseline/transcription/vol1/rounds-acceptance.json` 覆盖 V1.1-B0 33 件（33×`E_ROUNDS_META`＋r04/scan_0056 的 `E_ROUNDS_FN_SPLIT`，附第三读依据），默认仍 34 errors，带清单 0 errors／34 降级；E0 前验收命令落定；rounds 单测 33→34。
* 2027-01-02 `check md-draft` 投影一致性门禁并入 `repo`／`all`（ADR-0191）：新增只读检查 `thorndike check md-draft`，扫描 `_sources/ocr/*/rounds/`，仅对已建 `baseline/transcription/vol<N>/md-draft/en/_rounds/<copy>/` 的副本逐份核对（缺草稿 `E_MD_DRAFT_MISSING`、漂移 `E_MD_DRAFT_DRIFT`）；记录无 `batch` 时取草稿注释标签回填；试验副本与干净克隆（缺 `_sources/`）显式警告跳过；`check repo` 11→12 项、`check all` 12→13 项；rounds 单测 31→33。真实仓库实测 2 副本／54 记录全部匹配、0 缺 0 漂，唯一警告为试验副本 `vol1_1929_zl-a67d0506` 未建投影。
* 2027-01-02 `thorndike rounds markdown` 逐轮 Markdown 导出与 V1.2 草稿落地（ADR-0189，D-25）：新增 `rounds markdown`（`--out` 落点 `<out>/<copy_id>/r<RR>/<scan:%04d>.md`、`--batch` 标签、`--check` 只读比对；同字节幂等不重写、缺失或漂移报 `E_ROUNDS_MD_DRIFT`），替代已隔离的 `md_rounds.py`；V1.1 既有 33 份 `--check` 逐字节一致（33/33），V1.2 重做 21 份生成入 `baseline/transcription/vol1/md-draft/en/_rounds/vol1_1929_dli/`，en 剖面 lint 54 文件 0 issue；新增 2 项单测（rounds 单测 29→31）；T-4 隔离脚本 30 天保留期不豁免。
* 001 全量审计整改（2026-12-30，ADR-0170／0171）：用户裁定 Q1–Q6 全部批准并当日执行。① `rounds compare` **假共识修复**：原 `compare_page` 仅做 `other.difference(&base)` 单向差集且用 `BTreeSet` 当集合，导致「基准轮独有页边提要／独有脚注／重复脚注条数不等」三路径误判 `consensus:true`；改为**多重集双向对称差**（`Buckets` 改 `BTreeMap<String,usize>`、新增 `multiset_sym_diff`），`differences` 增 `margin`／`footnote` 分项，`diff_counts` 保留原始层计数（ADR-0169 补记）；5 项回归单测，三个最小夹具由假共识转为正确报错、阴性对照仍共识。② `rounds alto` 补 `Page@WIDTH/HEIGHT`（ALTO 4.4 XSD 中 optional、NDNP Profile v1.20 要求必填，取严：登记 `layout.page_size` 时输出并报 `W_ROUNDS_PAGE_SIZE`）与 `HPOS/VPOS/WIDTH/HEIGHT`（`bbox`／`line_bbox` 形状合法时输出，非法整段省略不臆造）；导出件用官方 `alto-4-4.xsd` 真实校验 `VALID`；4 项新单测。③ `fb2 render --check` 复绿（ADR-0170）：`foreword_path()` 由章子目录改落**编目录**，重渲 `ru/` 与 `ru-paragraphs.jsonl`（4 行断链），`fb2` 并入 `check all`／`check repo`（CI 经 `check repo` 覆盖），3 单测＋阴性对照；J1–J3 改判“部分完成”。④ 勘误契约同源（ADR-0171）：`errata.schema.json` 为单一事实源，`errata.rs` 七项同源核对（`E_ERRATA_SCHEMA_DRIFT`／`E_ERRATA_SCHEMA_MISSING`）；修 schema `record_only` 枚举（依契约 §2 第 23 行增 `slip_typo`），E-1001 转合规（36/36）；ADR-0149 三字段 `adjudicator`／`second_read`／`escalation` 全链落地（schema 5 条件分支／契约／spec §3.4／任务书／工具校验／人读表“裁定主体”列）；5 单测。⑤ **D-24：撤销 D-20**，L1 重开、L2–L4 恢复随 B／E／F；卷四 p.261 实证整页 90° 旋转排表 `TABULA DE PROPORTIONE ORDINIS UNIVERSORUM`（四行八栏拉丁层级矩阵），建 `baseline/transcription/vol4/` 四台账首例；`content check` 增 `pending` 表格豁免 `render_locator`。⑥ **V1.2 批 A 作废**（`spec.md` §7-4：30/30 记录零 R-17 元数据、p.16→p.17 跨页续注 `as-`＋`cribed` 被拆为 `footnote`／`body`），建作废记录并重做。⑦ 新增 `specs/088-rounds-write-and-ledger-rustify`（轮次写入与台账修复 Rust 化：lane-scope／元数据／ALTO XSD 三门＋跨页续注与脚注切分两谓词）。⑧ 建“已批裁定勘误清单”（7 条待核准，含 `fn7-2` 伪脚注、`Budge pp. xi`、`Chaldæan`／`Aegypter`、`Havell`／`Jevons`）。
* `rounds compare` 判据改造（2026-12-29，ADR-0169）：原 `text_diff` 按**行下标**配对，各轮折行不同即整体错位（实测 scan 64 真实差 2 处却报 `wording=48`）；改为①`normalize_compare` 归并**跨行断词**（连字符＋空白吃掉）、②`text_diff` 改**词级 LCS** 比对（折行位置不参与）、③差异段按字符性质三分类（纯空白／纯标点／其余）、④`bucket_text` 把页面按**块类别分桶**（正文按序、页边与脚注按集合，入桶前过归一）、⑤`layout_signature` 只取必然应有共识的结构量（页眉三槽／栏数／脚注栏数／页码，不再含块 kind 序列）、⑥`whitespace` 只计数不产生 `differences`（不阻断共识）。判据语义不变：`wording`／`punctuation` 仍阻断共识。无新依赖（手写 LCS，禁 `unsafe` 不变）；`rounds` 单测 11 → 14。实测 `wording` 由 48／68／96 降到 3–16，剩余全为真实候选。**事故与处置**：曾实现「从裁定文本自动抽取变体→正确读法」的全文替换，在 scan 63 把对照项 `king.²`／`practiced.³`／`rite.⁴` 误当候选变体、替换成 `element.”¹`（同块 4 处重复），且 `rounds check` 不报错（替换后仍合法）；已回改并**停用自动抽取**，单词级写回改为显式清单＋人工核对。**未决**：合并行断词（`intro-duced` vs 原书 `intro-\nduced`）属转写规范问题，比较器不承担，列为待决项。
* 目录结构、三语 SUMMARY 与单一事实源（2026-12-29，ADR-0159～0168）：`baseline/toc.json` 定为目录结构唯一事实源；三语 `en/SUMMARY.md`、`zh/SUMMARY.md`、`ru/SUMMARY.md` 由 `thorndike summary build` 确定性生成、禁手改，`summary-build` 门禁并入 `check all`／`repo`（ADR-0167）；`check summary` 由 `zh` 扩至三语（727 链接，H1 比对忽略大小写）；目录 1:1 复刻原书 CONTENTS、行形态三分（链接行／分组行／注记行）、章下细粒度标题拆章目录（4 章 17 节，ADR-0161／0163）；卷三／四／六九本未列索引与卷四 `ERRATA AND ADDENDA` 建文件并入目录（ADR-0165）；卷四 22 条出版方自印勘误入 `errata-vol04`，新增 `comparison_type=printed_erratum` 与 `errata_page`（ADR-0166）；`incipit` 中文定名“开篇辞”（候选待术语员登记）。**宪法升 v1.3.0**（ADR-0168）：第 III 条单一事实源由 `zh/SUMMARY.md` 改为 `baseline/toc.json`，`.gitbook.yaml` 仅表 GitBook 展示入口；新增 `check_structure_counts` 在 `summary build --check` 中复算 `paths_count`（352 → 351，实测值）与 `section_files_count`（17，正确），违规码 `E_TOC_STRUCTURE_MISSING`／`E_TOC_PATHS_COUNT`／`E_TOC_SECTION_FILES`；6 单测；删除 `ru/` 孤儿 `02_Plinys_Natural_History/00_Foreword.md`（ADR-0163 复制残留）；`rules/00` §3.4／§3.7 同步。
* 扫描件水印文件层清洗（2026-12-27，ADR-0155／`specs/084-watermark-clean`）：新增 `thorndike wm`（`census`／`extract`／`clean`／`verify`，纯 Rust 禁 `unsafe`，25 单测）。58 本登记扫描件按四类载体分级处置——对象类 2 本／1,910 页（删水印 `Do`＋资源项＋写时复制 `Resources`）；烘焙类 11 本／9,506 页（合成方程 `v=b(1-α)+151α` 逐像素反解＋PNG 预测器自实现，9,461 页清洗、45 页 `non_cleanable`）；MRC 34 本／29,876 页与 DLI／IGNCA／ABBYY 共 45 本零载体登记。**独立复算（PyMuPDF）13/13 全绿**：页数与页框守恒、底带水印归零、底带外逐像素零差异、Xpdf 文本层 13/13 逐字节相同；`check sources` 通过（58 本原件完好）。清洗副本落 `_sources/critical/wmfree/`（2.3 GiB，**不入库、不外发**）。
* 源文件单层化与正本归档（2026-12-28，ADR-0158）：`_sources/clean/` 统一 58 本活动渲染正本（13 本 `wmfree`＋37 本零载体 `textfree` 剥离副本＋8 本无文字层原件副本，均无文字层／无水印；本地清单 `clean/manifest.json`）；58 本原始正本打包 `_sources/archive/originals.tar`（不压缩、成员平铺）并删散落原件、`alt/vol1..8`、`critical/`（`wmfree`／`ocr`／`textlayer_a/b`）、`toolchains/`；派生归档迁至 `_sources/archive/derived-pdfs.tar`；`check sources` 增归档成员校验（`originals_archive` 字段、`archive_verified`、`E_SOURCE_ARCHIVE`）；`witness check` 增 `--originals <tar>`（`originals_verified`）；删 `state/wm-084`、`state/wm-audit-2026-12-26`、`state/archive-2026-12-26` 与空目录；契约条 5／6／7／12／34／36／10、`rules/00` §1.3、ADR-0147／0150／0152／0155、`RIGHTS.md`、`baseline/README.md`、`_sources/README.md` 同步。
* 归档校验与临时件清理（2026-12-28，ADR-0155／`specs/084-watermark-clean`）：`textfree` 余 37 本明文（1.9 GiB）删除，`witness check` 新增 `--archive <tar>`（流式扫描 tar：ustar／GNU 长名／PAX 跳过，仅对明文不在盘上的登记项算 SHA-256；比对 `textfree.sha256`，缺成员报 `E_WIT_FILE`、不符报 `E_WIT_SHA`；`textfree_dir` 可缺省，已归档条目不再告警；data 增 `archive_verified`／`archive`）。契约 条 5／6／7／12／18／34／35／36／10 与变更记录同步，补 `W_WIT_ARCHIVED` 条目；实测真实归档 48 件全绿（0 error／0 warning）。删临时件：`state/wm-084/src-tmp/`（3.9 GiB）、`idem-final/*.pdf`（2.3 GiB）、`idem-*.pdf`、`mdlint.out`、上游 `cargo-target`／`rust-out`。
* witness 登记册契约对齐（2026-12-27，`specs/086-witness-registry-align`）：新增 `thorndike witness registry` 重塑登记册为契约条 12／19／20 schema（48 条，含补登 3 本 `strip=no-op` 副本并取实测 `source`）；**`witness check` 首次跑绿**（0 error、22 `W_WIT_ARCHIVED` 告警）。根因三重：Python 生成器 `001-k3/build_registry.py` 违约、契约条 20 路径与判重规则不兼容逐本子目录布局、registry 漏登 3 本。
* 工具链铁律与升级（2026-12-27，ADR-0156／`specs/085-toolchain-ironlaw`）：全仓 LLVM 原生——Windows 宿主 `x86_64-pc-windows-gnullvm`＋llvm-mingw 驱动（clang／lld／llvm-ar）＋Ninja，Linux 链接驱动 clang（默认 lld），**淘汰 MSVC 通道、禁 GNU 工具**；`.cargo/config.toml` 入库；新增 `thorndike check toolchain`（`checks/toolchain.rs`，19 单测，并入 `check repo`／`all` 共 8 项）；依赖升 fancy-regex 0.22.0、tokio 1.55.0、cc 1.16.0、libc 0.2.192、proc-macro2 1.0.109、rustix 1.1.7；引入 `[profile.release] trim-paths = "object"`、`[workspace.lints.cargo] unused_dependencies = "deny"`、`[build] warnings = "deny"`、`llvm-tools` 组件、`CMAKE_GENERATOR = "Ninja"`；CI 默认 shell 改 `pwsh`（`ci.yml`／`format.yml`／`codeql.yml`）、Bun 1.5.0、markdownlint-cli2 0.25.0、`deny.toml` targets 改 gnullvm、新增 `windows-gnullvm` 作业（windows-latest；llvm-mingw 20261215 双因子校验解包）；宪法 **v1.2.0**（附加约束增工具链铁律条）；`rules/05/rust-engineering.md` §11、`rules/05/ci-workflows.md`、`rules/00-book-project.md` §6、`rules/01-repository-structure.md` 根级表、`rules/layout.json`、`AGENTS.md`、`DEPENDENCIES.md`、`thorndike-core/README.md` 同步。门禁实测（gnullvm 宿主）：库测 268／CLI 集成 9／sep-core 1182 全过；行覆盖 thorndike-core **91.38%**（14,340/15,693）、sep-core **73.52%**（47,736/64,926）。
* 审计与治理落点（2026-12-25）：`specs/083-full-audit-and-remediation/spec.md`、ADR-0154（全仓审计与规范化整改）、`specs/001-critical-en-base-text/contracts/rounds-jsonl.md`（补建悬空契约）；`thorndike-core` 新增 `util::read_text`（NotFound→2、其他→3）、统一 `util::write_atomic`、`same_file` 防覆盖。
* 测试扩充（2026-12-25）：`thorndike-core` 库测试 228 → **249**，CLI 集成 6 → **7**，TEI 集成 2；覆盖新增假绿、退出码、路径围栏、DoS 界限、重复检测与 ALTO 转义分支。实测行覆盖：`thorndike-core` **91.59%**（13,281/14,500，较整改前 90.94% 提升）、`sep-core` **74.22%**（46,167/62,205）。

* 001-L1 内容形态契约与工具（2026-12-24）：`specs/001-critical-en-base-text/contracts/content-forms.md`＋`content.schema.json`／`characters.schema.json`／`assets-manifest.schema.json`；`thorndike content check [--volume <1-8>]`（`content.rs`，禁 `unsafe`），校验内容台账、表格与 Markdown 守恒、码位、资产哈希／裁切框与 `en/` 禁止形态；合成夹具 `results/l1-trial/fixture-root/` 通过（真实页试金石待）。
* 001-L1 收口（2026-12-24，D-20）：八卷 6,271 页三路普查未发现六类内容形态，逐卷记 `not_applicable`；L1 由 lane 前置门转为已收口，K2 门独立；L2–L4 无对象保留；节点 72、已完成 21；证据 `results/2026-12-24-l1-content-census.md`、`results/2026-12-24-l1-not-applicable.json`。
* 001-L1 内容形态全量普查（2026-12-24）：八卷 6,271 页三路扫描（关键词／版式／墨量）与定向目视，未发现 `table`／`figure`／`formula`／`chemical`／`symbol_run`／`music` 实例；六类拟逐卷记 `not_applicable`，L1 以“工具＋夹具＋普查”收口待用户确认。报告 `results/2026-12-24-l1-content-census.md`。
* 001 内容形态适配（D-19；rev 9，不执行）：新增 `specs/001-critical-en-base-text/content-forms.md`（表格／图像与媒体／数学公式／化学式／特殊字符／其他特别内容九节细则）；任务书 R-20–R-26 与 L 组 L1–L4（L1 契约、Schema、`content check` 与 ≥4 页试金石为 lane 前置）；`content.jsonl`／`characters.jsonl`／`en/assets/<volume>/manifest.json` 台账口径；`en/` 表格 Markdown 保真、图版只裁原图、公式按印本、特殊字符逐码位。
* 全局勘误表（D-16／ADR-0145；001-I1）：`baseline/errata/{errata.jsonl,errata.schema.json,errata.md,README.md}`；`thorndike errata check`／`render [--check]`（`errata.rs`）；契约 `specs/001-critical-en-base-text/contracts/errata-jsonl.md`；确立“重印／再版为默认正确文本、手滑直改不出注、仅实质性差异或残留错误出注、所有差异均登记”原则，并修订 D-06／ADR-0130 的文字基准部分与 `rules/00` §1.2／§2.3。
* 俄语出版译本对照（D-17／ADR-0146；001-J1–J3）：`thorndike fb2 check|render [--check]`（`fb2.rs`）；`baseline/ru-sources.json`、`baseline/ru-paragraphs.jsonl`（1,372 段 1:1 清单）、`baseline/ru-en-alignment.schema.json` 与空骨架；`ru/` GitBook 结构（27 Markdown＋独立 `ru/SUMMARY.md`＋`.gitbook.yaml`）；`RIGHTS.md` 权利说明；`rules/layout.json`／`rules/01` 增 `ru` 条目。
* 多轮独立直读工具链（D-14／ADR-0143；001-B0）：`thorndike rounds check|compare|alto`（`rounds.rs`），ALTO XML 4.4 导出与确定性轮次比较；试金石证据 `results/b0-trial/`（29 轮次记录、`rounds-compare.jsonl`）。
* 卷 IV 底本升级（D-18／ADR-0144）：底本改 1934 初版初印对开扫描 `_sources/vol4_1934_spread.pdf`，1960 三印降为对校；有效扫描本 8＋50＝58；`results/copy-registry-addendum-2026-12-22.json`。
* 1219 批次筛查与底本升级（ADR-0138／0140）：卷 I/II/III/V/VII/VIII 底本换为初版初印高清扫描（`vol1_1923_umich.pdf`、`vol2_1923_dli.pdf`、`vol3_1934_osu.pdf`、`vol5_1941_osu.pdf`、`vol7_1958_osu.pdf`、`vol8_1958_osu.pdf`）；原 6 底本降为对校；删除 59 个重复／后印／截断／误命名文件与 2 个缺页底本；新增 `copy-registry-addendum-2026-12-21.json`。
* 历史对校本 41 本逐页图 OCR 核验与印次更正（ADR-0139）：仅删缺陷本 `vol1_1923_duxiu.pdf`，其余 40 本全量保留作比较；有效扫描本 8 底本＋49 对校本＝57。
* `sep-core/`：SEP-CN Rust 内核全量独立副本（161 文件，commit `9c61660f9`；六轴、termbase 引擎与 50+ 检查模块；二 crate 工具链、`Cargo.toml` 依赖并集、`deny.toml`）；59 项依赖 SEP-CN 语料之测试标 `#[ignore]`（`sep-core/BOOK-ADAPTATION.md`，ADR-0134）。
* 术语／人名库与装配产物快照：`baseline/termbase/` 10 件（terms 10,030 条、persons 4,935 条、quotations、schema、tpl、audit、profile）与 `zh/shu-yu-biao.md`、`zh/ren-ming-biao.md`（`sep-cn` 剖面保留；ADR-0135）。
* `tools/data/` 8 件六轴数据表（ADR-0134 补记）。
* 复刻 7 份 SEP-CN 流程规格核心文本（005／030／039／063／069／070／073，适配注，ADR-0136）与 `.specify/skills/` 11 个技能。
* 规格 `specs/081-sep-cn-full-reuse-and-flow-rehearsal/`（迁移总案、计划、任务、执行记录、沙盘结果）。
* ADR-0134（四次再基线与 sep-core 全量独立复用）、ADR-0135（术语人名库快照与 termbase 引擎复刻）、ADR-0136（流程规格复刻与技能迁移及 CI 门禁适配）。
* 规则三次再基线至 SEP-CN `46d855e93`（ADR-0131）：同步 `rules/03`、`05/judgment-rights`、`05/patches`、`05/tools`、`05/rust-engineering` 与 `rules/README.md`；新增 ADR 编号分界与适配注。
* 评估记录与规格索引：`specs/000-book-project-bootstrap/results/2026-12-19-sep-cn-reuse-and-rules-revision.md`、`specs/README.md`（ADR-0132）。
* `.specify/templates/` 中文模板：spec、plan、tasks、checklist、constitution（ADR-0132）。
* CI 工作流：`codeql.yml`、`scorecard.yml`、`links.yml`（含 `.github/lychee.toml`）、`format.yml`（ADR-0133）。
* 治理文档：`GOVERNANCE.md`、`CHANGELOG.md`、`.github/CODEOWNERS`、PR 模板与 issue 模板（ADR-0133）。
* `rules/adr/0131`–`0133` 与 `specs/001-critical-en-base-text` 文本同步记录。

* OCR 产物即 Markdown 与分语言 markdownlint 剖面（2026-12-25，ADR-0153）：Markdown 为 en／ru／zh 正文正本，TEI P5／ALTO 4.4／JSONL 保留为审计证据层；新增 `.markdownlint/base.markdownlint.jsonc` 共享核心与 `en/`、`ru/`、`zh/` 目录级剖面；全部 OCR 轮次与草稿转 Markdown 后按语言剖面把关。

### Changed

* 宪法 **v1.1.2**（2026-12-25，ADR-0154）：第 I 条文字基准同步 ADR-0145（默认正确文本取各卷最新订正重印／再版读法，初版初印保留为底本扫描记录与页锚基准）。
* 文档口径同步（2026-12-25，ADR-0154）：`AGENTS.md` 文字基准行、`rules/00` §8.7（六轴工具已随 `sep-core/` 就位）、`rules/05/rust-engineering.md` 适配注（`sep sync|clean|golden` 已实现但本书不适用）、`rules/README.md` 快速判例；`thorndike-core/README.md` JSON 信封补 `failure` 字段并细化退出码语义。
* `sep-core` 本书适配：`check python-zero` 在零跟踪 Python 时不再因冻结清单缺失伪报数据错误（`E_MANIFEST`）；`check --list-gates` 的 `run` 字段去除 `state/sep` 本地路径硬编码。
* Markdownlint 存量治理按用户 2026-12-25「跳过 lint 项目」指示**暂停**；审计已定位 44,865 条中 42,880 条仅来自两个 `.tpl.md` 行模板、余量以 MD060 为主；不保留未完成的配置改动，根因与失败教训见 `specs/083` §2 与 ADR-0154。

* 规范面四次再基线至 SEP-CN `9c61660f9`（ADR-0134）：同步 ADR 0116／0118 增补；`rules/00` §6.1（二 crate 工具链）、§8、§9；`rules/01` 与 `rules/layout.json` 新增 `sep-core`、`tools` 根级条目；`rules/05/ci-workflows.md` 更新 termbase 六项与覆盖率分 crate。
* `ci.yml`：termbase 门禁改 `sep` 六项；覆盖率分 crate（thorndike-core ≥90%／sep-core ≥60%）。
* `thorndike check quotes` 豁免两登记册装配产物（ADR-0135）。
* 宪法 v1.1.0（ADR-0131）：第 III 条改为 TBX 唯一机器源、两 Markdown 登记册为渲染装配产物；第 I 条补八卷初版初印文字基准与扫描底本分离（ADR-0130）。
* `rules/README.md` 规范层级加入 `00-book-project.md` 覆盖层，规则索引与快速判例按本书重写；标准表加继承参照注。
* `rules/00-book-project.md` 增 §9 再基线与适配纪律，§8 映射表补全站点、`tools/`、`rules/11`、standards 落点、ADR 编号与工作流。
* `specs/060-six-axis-quality-gates/`：六轴工具路线改为移植 SEP-CN Rust 实现；同步上游 T1 修订（q1 C-6、q5 误报排除、q6 ISBN／页码豁免）；plan／tasks／trial 状态更新。
* `specs/001-critical-en-base-text/` 四件套文本同步（不执行任务；状态不变）。
* `AGENTS.md` 与 `README.md` 当前阶段与硬约束同步到 2026-12-19 实际进度（卷 VI 底本扫描页 1–12，B 组进行中）。
* `rules/05/ci-workflows.md`：markdownlint 基线复测（2026-12-19），补新增工作流与第三方 action 说明。
* 标准登记联网复核记录（2026-12-19，见评估记录；“待核”条目已更新状态、来源与检索日）。

* 页边段落小标题重分类（2026-12-26，D-22）：本书页边与段首齐平的短文字不是注释，重定为页边段落小标题（side-head）；`layout.jsonl` `margin_notes`→`margin_headings`，`transcription.rs` 校验与测试同步；`en/` 保持段首加粗 run-in；证据 `results/2026-12-26-margin-headings-reclassification.md`。

### Fixed

* 2027-01-01 覆盖率门禁修复（ADR-0181；承 ADR-0177／specs/091）：`ci.yml` 两处 thorndike-core 覆盖率命令增 `--ignore-filename-regex 'sep-core'`，排除 path 依赖 `sep-core` 在 thorndike-core 覆盖率运行中未跑测试所致 0% 误计（总行覆盖曾降至 14.01%）；`termbase_sync.rs` 补 10 项单元测试（覆盖 pull／push／status／check／merge 分支与清单边界），thorndike-core 行覆盖 89.75% → 91.09%（`termbase_sync.rs` 51.80% → 96.16%）；同步 `rules/05/ci-workflows.md`、`thorndike-core/README.md`、`CONTRIBUTING.md`；阈值与 sep-core 口径不变。
* 扫描件水印清洗更正与终验收口（2026-12-28，ADR-0155／`specs/084-watermark-clean`）：修复烘焙类水印“Google”字标深色墨残留（标准墨色 min=49、放大变体墨色 min=9，108 页）与深色内容重叠页。改「字标区」（0.25–0.45×页宽、距底 ≤220 px）阈值 9 判据；`verify` 增字标区深色残留硬判据；新增深色重叠闭运算判据（字标区 `<9` 掩码半径 20 px 方窗，重叠 >0 即 `non_cleanable`），7 页（vol7 p26、vol1-3915 p2、vol6-arlima p748、vol3 p88、vol7 p40、vol6-osu p787、vol6-arlima p750）按 FR-04 不硬清；`verify` 要求不可清洗页主图逐像素未动；`wm` 单测 25 项。重洗 5 本后终态：烘焙 11 本 9,506 页＝**9,453 页清洗＋53 页 `non_cleanable`**（46 JPEG 封面书票＋7 深色重叠），对象 2 本 1,910 页清洗（另 2 页无载体），45 本／38,441 页零载体登记，合计 49,859 页。终验：PyMuPDF 13/13 逐页全绿（底带外零差异、原 0／255 零改动、底带非二值 0、字标区一致、不可清洗页未动）、Xpdf 文本层 13/13 逐字节相同、守恒 13/13、幂等 13/13、`check sources` ok；证据 `specs/084-watermark-clean/results/2026-12-28-overlap-fix-acceptance.md`（取代 2026-12-27 验收报告）。
* 判据层审计整改（2026-12-25，ADR-0154）：`pages`／`summary`／`quotes` 空扫假绿与重复页锚／脚注定义漏检；`summary` 仅认 `*` 列表与空目标；`quotes` 4 空格伪围栏与引号逆序；`transcription` `footnote_columns as u8` 溢出（256→0 绕过）、`"\n[^fn"` 正文误截断、跨文件重页、缺 `layout.jsonl` 不报；TEI 命名空间／NCName／`variantEncoding` 父级与 `location`、`span_matches` 倒置与混前缀、`gap` 非空文本、`xpath` 平方复杂度；`errata` `2026-02-31` 等非法日期通过；`content` 超大 `rows/cols` 内存放大、`render_locator` 路径逃逸、列位置互换漏检；`fb2` 缺脚注定义伪造空定义、输出路径静默覆盖、清单字典序章序错误；`witness --pages 1-4000000000` 展开 OOM、共享 Form XObject 二次绘制漏抽、`q` 栈无上限、registry 路径越界与 `u32` 截断；`rounds` ALTO `OtherTag` 属性注入、目录符号链接环、重复轮号伪共识、block `order` 非严格递增；CLI 参数错误退 2 与 BrokenPipe panic。
* H3（2026-12-23）：`sep check math-zh`／`style`／`pairs` 在缺输入、目录无 `.md`、`--all` 空扫时返回 `EXIT_INPUT_MISSING`（原为 0 文件绿灯）；`sep progress` 的 `load_baseline` 缺 `baseline/entries.json` 或损坏时返回 `EXIT_DATA_ERROR`（原静默按 0）。
* `thorndike rounds compare` 的相对 `--out` 未按 `--root` 解析（写到进程 CWD）；已修正并加端到端测试。
* clippy `-D warnings` 清理：`sep-core` `qchain.rs`／`termbase/audit.rs` 可折叠 `if` 与未用导入；`thorndike-core` `errata.rs`／`fb2.rs`／`rounds.rs` 的可折叠分支、`push_str` 单字符、冗余借用、`question_mark`、`if_same_then_else`。
* 宪法第 III 条与 TBX 单一源冲突；`rules/README.md` 快速判例引用不存在的 `sep` 同步命令、站点与 `html/` 的问题。
* `rules/layout.json` 指向的 `specs/README.md` 悬空索引。

### 早期基线（2026-12-16 至 2026-12-18）

* 建立 GitBook 骨架、继承 SEP-CN 规则与 Rust 检查内核 `thorndike-core`（ADR-0127）。
* 登记 8 个扫描底本与 35 个对校本（43 本口径）及哈希；`baseline/termbase/` TBX-Core 唯一机器源与渲染（ADR-0129）。
* 001 任务书四件套 rev 2：多版本直读转写、TEI P5 逐段校勘、八卷初版初印文字基准（ADR-0130）。
* CI 真实化（ADR-0128）：修复工作流 YAML、coverage 路径、`termbase check` 入 CI、markdownlint 只读与覆盖率门禁。
* `specs/060` 六轴判据表与试金石制度复刻（2026-12-17）。
* 卷一第 1 章印刷页 1–11 试点转写台账；卷 VI 底本扫描页 1–12 首批转写（2026-12-18）。
