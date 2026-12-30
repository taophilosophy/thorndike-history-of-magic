# 083 — 全仓审计与规范化整改

* 编号：`specs/083-full-audit-and-remediation`；立项：2026-12-25；状态：**已完成（2026-12-25）**（源码、安全、仓库卫生与文档整改完成；markdownlint 存量治理按用户指示跳过）
* 上位：`.specify/memory/constitution.md`、`rules/00-book-project.md`、`rules/05/rust-engineering.md`、`rules/06-governance.md`、`rules/08-intent-first.md`
* 关联 ADR：**ADR-0154**（本规格的决策记录）；ADR-0141（前一次安全审计）、ADR-0142（质量债）、ADR-0153（并发会话的分语言 markdownlint 剖面）

## 0 方向声明（`rules/08-intent-first.md` §1）

| 字段 | 内容 |
| ---- | ---- |
| 意图复述 | 用户要求对项目做全量审计（功能、安全、标准化、规范化、测试覆盖率、避免手动 hack、深度原生适配），批准子代理，完成全量测试、避免回归、推送并确保 CI 跑通、无告警。用户于 2026-12-25 追加指示：**跳过 lint 项目**。 |
| 目标 | ① 以源码阅读与实证（本地门禁、GitHub API、SonarCloud）列出可判定的功能／安全／假绿／退出码／DoS／路径围栏问题并修复；② 以 Rust 原生实现替换脚本式手工修补，统一退出码与原子写；③ 扩充错误分支与攻击面测试；④ 清理误入库文件并建立防复发门禁；⑤ 修订与最新 ADR 冲突的规则／宪法口径；⑥ 全量回归、推送并保证最终 HEAD 的 CI／CodeQL／Scorecard／SonarCloud 无告警。 |
| 非目标 | 不推进翻译、不修改 `en/` 转写正文与 `zh/` 译文；不改写 Git 历史、不 force push；不修改 `C:\Users\ykla\Documents\SEP-CN`；**不执行 markdownlint 存量治理（用户 2026-12-25 指示跳过）**；不覆盖并发会话（ADR-0153）的未提交改动与 `ci.yml`／`format.yml`；不新增 Python 工具、不使用 `unsafe`。 |
| 验收判据 | `cargo fmt --all -- --check`、`cargo clippy --all-targets --locked -- -D warnings -D unsafe_code`、`cargo test --locked` 全绿；`cargo llvm-cov` 两 crate 达阈值（thorndike-core ≥90%、sep-core ≥60%）；`sep termbase` 六项通过；`thorndike check repo`／`check all`（58 本口径）通过；Git 索引无 `.py`／`.pdf`／控制字符路径／超 10 MiB 文件；SonarCloud 质量门 OK 且 0 未解决问题；最终 HEAD 的 CI、CodeQL、Markdown 格式、Scorecard 全部 success、无未关闭代码扫描告警。 |
| 作废条件 | ① 发现为过测试而降低规则／关闭规则；② 发现机械改写破坏表格或正文语义；③ 发现覆盖并发会话未提交工作或 force push；④ 发现以自报结论代替独立复算；⑤ 修改 `en/`／`zh/` 正文或 SEP-CN 目录。 |
| 约束与代价 | 并发会话在 `ci.yml`／`format.yml`／`rules/adr/README.md` 与 `.markdownlint/` 有未提交工作，本规格不触碰；lint 跳过意味着默认规则面历史债保留，CI 中相关步骤维持告警级；覆盖率复核与 CI 阈值调整需等并发会话的 CI 改动落地后再合并。 |
| 适用规范基线 | `rules/standards.json` 已登记：ISO/IEC 25010:2023（仅工具质量）、ISO/IEC 5055:2021（源码质量度量）、GB/T 8567-2006、GB/T 38674-2020、ISO/IEC 27001/27002（参考不认证）、SLSA v1.0、NIST SP 800-218；工程条文 `rules/05/rust-engineering.md` R1–R10；提交纪律 ADR-0059（禁 force push）；本规格不新增标准偏离。 |

## 1 审计方法

* 源码：主会话逐文件阅读 `thorndike-core` 全部生产代码（`checks/`、`witness.rs`、`content.rs`、`errata.rs`、`fb2.rs`、`rounds.rs`、`tei.rs`、`cli.rs`、`outcome.rs`、`util.rs`、`junk.rs`）与 `sep-core` 的 `termbase`、`qchain`、`http`、`all`、`python_zero`、`atomic_file` 等；窄范围只读子代理补充 `summary/pages/quotes/sources`、`transcription/tei`、`cli/outcome/rounds`、`witness`、`fb2` 审计，结论由主会话逐条核对。
* 实证：本地 fmt／clippy／test／doc／deny／llvm-cov／termbase／`check repo`／`check all`；GitHub Compare API（强推分叉、CRLF 路径提交树）、GitHub Events（PushEvent）、code-scanning／dependabot／secret-scanning API；SonarCloud quality gate 与 issues API；Scorecard／CodeQL 运行日志。
* 证据存档：`script/audit-2026-12-25/`（CI 日志、LCOV、Sonar 查询、GitHub run 列表、备份 diff）；`state/audit-backup/`（未提交改动的备份，已 gitignore）。

## 2 主要发现（均已修复或登记）

| 类别 | 发现 | 处置 |
| ---- | ---- | ---- |
| Git 历史完整性 | 提交 `9a01f4c`–`68110bb` 的全部 1,204 个树条目路径含字节 `0x0D`（`\r`），由 CRLF 喂入 `git update-index --index-info` 造成；随后 `f8d2b68c`→`0d6a306` 为**非快进强推**（Compare API `status=diverged`，22 提交被换）。导致 `.gitignore` 与路径门禁失效，PDF／`.py`／中间产物混入，GitHub 在这些提交上未触发 CI。 | 各仓库新增 Git 索引卫生门禁（控制字符／反斜杠／`..`／段尾空格点号／`.py`／`.pdf`／>10 MiB）；ruleset 增加 `non_fast_forward`；开启 secret scanning push protection；历史事故记录于 ADR-0154（不重写历史）。 |
| SonarCloud | 15 个误入库 `specs/**/results/**` Python 脚本触发 14 条 BLOCKER/MAJOR 告警，质量门 ERROR。 | 全部移出 Git 索引（本地保留），`.sonarcloud.properties` 排除 `specs/**/results/**`；质量门恢复 OK、0 未解决问题。 |
| 假绿门禁 | `pages` 缺/空 `en/` 退 0；`summary` 仅认 `*` 列表、`-` 列表零检查通过；`quotes` 空 `zh/` 或全豁免退 0；`transcription` 无 `layout.jsonl` 时不报缺版式；`content check` 仅校验存在 `content.jsonl` 的卷。 | 逐项 fail-closed（缺输入退 2、非 UTF-8/权限退 3），补重复检测与空扫保护；`content` 部分卷记 `W_CONTENT_PARTIAL`。 |
| 退出码 | 非 UTF-8 被误映射为输入缺失 2；CLI 参数错误由 clap 退 2 且非 JSON；BrokenPipe panic 退 101。 | 新增 `util::read_text`（NotFound→2、其他→3）；CLI 用法错误 `E_DATA` 退 3 并输出 JSON 信封；BrokenPipe 不再 panic。 |
| 路径与写盘 | `extract` 可覆盖源 PDF；`tei project --out` 可覆盖输入 TEI；`fb2` 登记路径可 `../` 写出仓库；`witness` registry 路径可越界读取；证据文件多份各自复制原子写。 | `same_file` 拒绝输出等于输入；`safe_join_root` canonicalize 围栏；`fb2` 登记路径与纯文件名校验；`util::write_atomic` 唯一实现（create_new、fsync、读回、rename）。 |
| DoS | `witness --pages 1-4000000000` 先展开后校验（OOM）；`content` 超大 `rows/cols` 二维分配；`q` 栈无上限；Form 递归错误被标 `empty`；TEI `xpath` 兄弟扫描 O(N²)；`rounds` 目录 symlink 环。 | 页码范围展开前校验、表格尺寸上限＋格点集、`MAX_GS_DEPTH`、递归超限归 `garbage`、一次遍历兄弟索引、遍历防符号链接与深度上限。 |
| 语义漏洞 | `page as u32`/`from,to as u32` 截断；`footnote_columns as u8` 使 256→0 绕过；`valid_date` 接受 `2026-02-31`；TEI 无命名空间与 NCName 校验、`from>to` 回退通过；`rounds` 重复轮号可伪共识；ALTO `OtherTag ID` 未转义。 | 全部改为 `try_from`／日历校验／TEI 命名空间与 NCName／`span_matches` 统一数值比较；重复轮号去重并报 `E_ROUNDS_DUP`；ALTO 属性与控制字符净化。 |
| 内容比对 | `content` 单元格文本按“非空序列”比较，列位置互换仍通过。 | 改为按 `(row, col)` 网格映射比较并输出差异位置。 |
| 文档漂移 | 宪法／`AGENTS.md`／`rules/README` 仍写“初版初印为文字基准”，与 ADR-0145／`rules/00` §1.2 冲突；`rules/00` §8.7 与 `rules/README` 写六轴“未实施”；`rules/05` 适配注把已实现的 `sep sync | clean | golden` 写作“未实现”。 | 宪法 v1.1.2 同步 ADR-0145；AGENTS／rules README／rules 00／rules 05 修订；`contracts/rounds-jsonl.md` 补建（原模块文档引用悬空）。 |
| Markdown lint | 44,865 条中 42,880 条只来自两个 `.tpl.md` 行模板（`@@ROW:id@@` 被当表格行）；余量 1,985 条中 1,280 条为 MD060 `compact` 表格管道对齐，`--fix` 不可修，等宽填充又与 `compact` 语义冲突。 | **按用户 2026-12-25「跳过 lint 项目」指示暂停**；不保留未完成配置改动；根因、尝试与失败原因留档本规格与 ADR-0154，供后续专项（ADR-0153 会话）处理。 |

## 3 已完成提交（origin/main）

| 提交 | 内容 |
| ---- | ---- |
| `69a1d44` | 仓库卫生与安全防复发：移出 61 项误入库文件（本地保留）、`.gitignore`、Sonar 排除、`junk` Git 索引门禁、worktree／分支清理、禁强推与推送保护 |
| `edaf1d9` | `pages`／`summary`／`quotes`／`sources` 假绿、重复漏检、围栏缩进、引号顺序、读出错误分级 |
| `cf3b60f` | `transcription` 列数截断、正文误截断、跨文件重页、缺版式台账；TEI 命名空间／NCName／跨度／gap、`xpath` 线性化、`project` 覆盖源保护 |
| `7655044` | `errata` 日历日期强校验；`content` 表格尺寸上限与格点集、`render_locator` 围栏、网格位置比对 |
| `bac9ae3` | `same_file` 跨平台测试前提（Linux canonicalize） |
| `0e31e46` | `fb2` 登记路径围栏、脚注缺失失败、输出重复拒绝、原子写；`witness` 拒覆盖源 PDF、页码限界、共享 Form 文本恢复、栈深上限、registry 围栏、`u32` 溢出 |
| `b27d890` | `rounds` ALTO 注入与控制字符、遍历防环、JSONL 单轮、重复轮号伪共识、块序严格、原子写去重 |
| `cdcaf55` | CLI 参数错误 `E_DATA`／JSON 信封、BrokenPipe、README 信封与退出码 |
| `e29d4a1` | `sep-core`：零 Python 时冻结清单缺失不伪报；`--list-gates` 去除 `state/sep` 硬编码 |

## 4 残余与延后

1. **markdownlint 历史债**：按用户指示跳过；默认规则面仍有 44,865 条历史问题（其中 42,880 条来自两个 `.tpl.md` 模板，已在审计中定位）。后续若重启，须先校准 `MD060 compact + aligned_delimiter` 的确切格式（等宽填充不是正确解），并区分 `.tpl.md` 模板作用域。
2. **覆盖率**：已完成实测——`thorndike-core` 行覆盖率 **91.59%**（13,281/14,500，较整改前基线 90.94% 提升 0.65 个百分点；最低三文件 `witness` 85.04%、`fb2` 85.53%、`rounds` 87.77%），`sep-core` **74.22%**（46,167/62,205）；CI 阈值维持 90%／60%（上调需在并发会话的 `ci.yml` 改动落地后单独提交，避免覆盖）。
3. **`sep-core` 未适配方**：`BOOK-ADAPTATION.md` 已列明大量 SEP-CN 语料门在本书不适用；本规格仅修 `python-zero` 与 `--list-gates` 硬编码，其余保持“不适用／待适配”登记，不作为本书有效门禁。
4. **低风险项**：`fb2` 副标题／链接／行内代码的 Markdown 转义；`content check` 无参时仅告警缺卷；`rounds alto` 缺输入仍为判据违例（1）而非输入缺失（2）；`witness` 对 `strip=no-op`／`text_layer=no` 与门槛字段的校验仍待细化；旧 `thorndike termbase` 过渡实现保留但不入门禁。
5. **并发协调**：ADR-0153 会话负责分语言 markdownlint 剖面与 `ci.yml`／`format.yml`；其 `.markdownlint/` 目录须按 ADR-0153 登记到 `rules/layout.json` 与 `rules/01`，否则 `check junk` 会在其提交后变红。

## 5 验收证据

* 本地 `cargo test --locked -p thorndike-core`：**249 项库测试 + 7 项 CLI 集成 + 2 项 TEI 集成全部通过**（含真实仓库 `check repo` 集成用例）；`cargo test --locked -p sep-core --lib`：**1,182 通过 / 48 忽略**；两 crate `fmt`、`clippy -D warnings -D unsafe_code` 通过。
* `sep --json check python-zero`：`ok=true`、0 跟踪 Python；`thorndike --json check repo`：真实仓库通过（含新增 Git 索引门禁）。
* SonarCloud：质量门 **OK**，未解决问题 **0**（原 14）。
* GitHub：`main` ruleset 含 `non_fast_forward`；secret scanning push protection enabled；`cdcaf55`、`b27d890`、`e29d4a1` 等工作流运行 successful；历史失败提交（`69a1d44`／`edaf1d9`／`cf3b60f`）已由后续修复提交取代，最终 HEAD 验证以远端 Runs 为准。
* 覆盖率：`thorndike-core` **91.59%**（13,281/14,500，`--fail-under-lines 90` 通过；干净 worktree `e29d4a1` 实测，日志 `script/audit-2026-12-25/cov-thorndike-clean2.log`）、`sep-core` **74.22%**（46,167/62,205，阈值 60%；LCOV `target/llvm-cov/sep-final.info`）；CI 在 `09fd076` 的覆盖率步骤亦通过。
* 安全扫描终态：GitHub 开放代码扫描告警 **0**、Dependabot 开放告警 **0**、密钥扫描开放告警 **0**；SonarCloud 未解决问题 **0**、质量门 **OK**。
* 远端 CI：`09fd076` 的 CI、CodeQL、Markdown 格式（只读）、OpenSSF Scorecard **四类工作流全部 success**。

## 6 回退

* 源码整改：`git revert 69a1d44 edaf1d9 cf3b60f 7655044 bac9ae3 0e31e46 b27d890 cdcaf55 e29d4a1`（按提交粒度可单独回退；`bac9ae3` 为测试前提修复，建议最后回退）。
* 规则与文档：`git revert <ADR-0154 落地提交>`；宪法回退须在提交信息注明“修订宪法 v1.1.1”。
* 仓库卫生数据面：被移出索引的文件仍在本地 `specs/**/results/`，如需恢复跟踪，反向 `git add` 并同步修订 ADR-0154 与 `junk` 门禁白名单。
* 门禁：Git 索引卫生检查为只读，回退代码即可恢复旧行为；ruleset 与推送保护可在 GitHub 设置中关闭。

## 7 2026-12-30 第二次全量审计（追加，ADR-0172）

本规格原先承载 2026-12-25 的审计与规范化整改（ADR-0154）。2026-12-30 又做了一次**只读全量审计**，范围扩到三仓（本仓＋生产站壳仓＋演示站主题仓），结论与整改另档：

* 报告三册：`results/2026-12-30/audit/00-INDEX.md`（入口；`01` 摘要与基线、`02` 问题台账、`03` 路线图与证据、`04` 48 项整改状态对照）。
* 数字底稿：`results/2026-12-30/consolidated-metrics.json`；实施台账：`results/2026-12-30/implementation-log.md`。
* 裁定与新增门禁：ADR-0172（`sep check` 只读、ADR/JSON/layout 机检、SUMMARY 标记、PR 链接档、主题 `fmt` 门、CodeQL dismiss 口径、ruleset 不加 required checks）。
* 后置项（未做）：法律三项（`RIGHTS.md`／`ru/`／`NOTICE`）、`termbase render --dry-run`、`content.rs` unwrap、`rounds` 契约失配、L1 重开——后四项处并发会话写域。
