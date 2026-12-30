# 全仓与双站点只读审计报告（2026-12-30）

* **审计对象（三仓）**
  1. 主仓 `C:/Users/ykla/Documents/GitHub/thorndike-history-of-magic`（`6b9da429682a97cd3f33f39cce3632afc0fd8579`，`HEAD`，2,064 个受跟踪文件）
  2. 部署站源仓 `taophilosophy/taophilosophy.github.io` → <https://taophilosophy.github.io/>（本地只读克隆 `1f247d19`＝线上 `build-info.json` 所指；远端 `main`＝`6bff9591cfb8d3bc6e81b8fe531f9747d56b1739`）
  3. 演示站源仓 `taophilosophy/zola-sep` → <https://taophilosophy.github.io/zola-sep/>（`5240875378016b4cbdb2fd8015fbdc2d9834759d`，本地 `HEAD`＝远端 `main`＝线上 `build-info.json` 主题子模块指针）
* **审计性质**：评估类只读审计（`rules/08-intent-first.md` §14）。未修改任何受控文件、代码、台账或 `state/`，未提交、未推送。全部证据与脚本落在 `target/`（gitignore）内，并以只读方式访问 `_sources/` 与临时目录；审计前后主仓 `git status --porcelain` 哈希一致（`bfe882eb…`，仅含并发会话的未提交改动，见 §2.2）。
* **审计窗口**：2026-12-30 01:34–03:56（+08:00，UTC 2026-12-29 17:34–19:56）。
* **交付物位置**：本报告与 `evidence/` 证据包在 `target/audit-report/`（不入库、不影响 `check repo` / `check junk`）。
* **实施记录**：用户 2026-12-30 批准执行（法律项与 `ru/` 去留暂缓），实际提交、验证与剩余项见同目录 `2026-12-30-implementation-log.md`。
* **标准筛查（`rules/08-intent-first.md` §13）**：命中并引用 ISO/IEC/IEEE 15939:2017、GB/T 32424-2015（测量口径）；ISO/IEC 21778:2017、JSON Schema 2020-12（JSON/JSONL 契约，含 `jsonschema 4.26.0` Draft 2020-12 独立校验）；ISO 15489-1:2016、GB/T 26162-2021（记录可追溯）；ISO 8601-1:2019、GB/T 7408.1-2023（时间戳）；BCP 47（RFC 5646/5647）、ISO 639:2023、ISO 15924:2022（语言/文字标签）；ALTO XML 4.4 XSD（`altoxml/schema v4/alto-4-4.xsd` 实测校验）与 TEI P5（`tei check`）；Unicode UAX #15（NFC 比较键）；WCAG 2.1 AA／2.2 AA（axe-core 4.14 规则集，含 2.5.8 target-size）；GitHub Actions 安全基线（SHA 钉版、最小权限、Secret scanning push protection）；美国 17 U.S.C. §302/§304 版权保护期（法域评估参照）。ISO 17100／ISO 5060／GB/T 19363.1 属翻译产出阶段，本阶段不适用。

> 本文为 2026-12-30 全仓与三站点审计报告分册：三、覆盖矩阵、修复路线图与证据索引（§7–§10）。总索引见 `00-INDEX.md`；报告原文按 § 连续。

## 7. 模块与文件覆盖矩阵（如实声明深度）

| 领域 / 对象 | 范围（规模） | 本次所做检查 | 深度 | 主要发现 |
| --- | --- | --- | --- | --- |
| 主仓全量静态 | 2,064 文件（1,205 `.md`／392 `.json`／178 `.rs`／147 `.jsonl`／71 `.tsv`） | 字节级 BOM/UTF-8/CRLF、JSON/JSONL/XML 解析、Markdown 内链全量解析、ADR 索引/状态、TOML/JSON 结构、toc/layout 清点、`.gitignore`/PDF/脚本审计 | 全量机检（100% 文件） | D-08（唯一 JSON 错）、42 死链、BOM/CRLF/XML/JSONL 全 0 |
| `thorndike-core`（25 `.rs`，25,814 行） | `rounds.rs`、`errata.rs`、`summary.rs`、`checks/summary.rs`、`fb2.rs`、`witness.rs`、`content.rs`、`cli.rs`、`checks/{sources,transcription,quotes,toolchain,doc_size,junk,pages}`、`tei.rs`、`termbase.rs`、`wm.rs`、`outcome.rs`、`util.rs`、`lib.rs` | 全 crate：fmt/clippy `-D warnings -D unsafe_code`/release build/doc/deny/test 1,546 pass/coverage 90.69%；核心模块逐逻辑通读＋动态夹具（rounds compare 6 组、rounds check 3 组、rounds alto、summary 注入 2 案、errata 全表 + jsonschema、fb2、witness、termbase fixture、tei、content）；`rounds.rs/errata.rs/summary.rs/fb2.rs/witness.rs/cli.rs` 等逐行 | **深**（核心缺陷模块逐行）；`tei.rs`（1,175 行）、`wm.rs`（2,361 行）、`termbase.rs`（1,731 行）、`rounds alto` 等只做门禁/功能/单测层面或抽查，未逐行审计 | C-01 至 C-15 主部 |
| `sep-core`（153 `.rs`，推断入，属 SEP-CN `9c61660f9` 完全复用副本 ADR-0134） | 164 跟踪文件（含 3 新增 + BOOK-ADAPTATION.md） | 全 crate 测试（1193+322 等，属 1,546 汇总）与覆盖率 73.53%；与上游 164 文件 diff；逐行深读 10 个共享/高危文件（`http.rs`/`atomic_file.rs`/`qchain.rs`/`sync_guard.rs`/`checks/all.rs`/`checks/clean.rs`/`checks/terms.rs`/`checks/layout` 相关/CLI fetch 等）；运行 `sep check --all`、`sep check layout/quotes` | **中-深**（共享内核/写盘/网络/门禁）；其余 ~140 个 SEP-CN 专属模块未逐行重读（按 `rules/00` §8 冻结规则以门禁与上游一致性为准） | C-01、C-11、C-12、C-14、P-02 |
| CI/工作流/配置 | 主仓 5 个 workflow＋9 配置；壳仓 3 个 workflow；`zola-sep` 9 个 workflow＋actions；Dependabot/CodeQL/Scorecard/lychee/ruleset/permissions | 逐文件通读、`gh api` 运行史/告警/权限、inputs/outputs 静态对账（跨 17 个 workflow 检查 `inputs.*` 与 `needs.*.outputs.*` 声明一致性——全部通过）、`release.yml`/`deploy-pages.yml` 流程走查 | **深**（全部 workflow 文件） | P-01 至 P-05、S-05 至 S-07 |
| `rules/`（291 文件，含 169 ADR） | 全部 291 文件 | 全部链接/索引/状态扫描；逐行读 `00/01/02/03/04/06/08`、`05/rust-engineering`、`05/ci-workflows`、`README`；ADRs 0145/0149/0156/0166/0167/0168/0135/0130/0131/0127 等精读；其余 ADR 经结构与状态解析 | **中-深**（规则主体深读；169 篇 ADR 未逐篇全文重读） | D-03、D-06、D-07、C-12、C-13 |
| `specs/`（20 目录，663 文件） | 001（72 节点、四件套、contracts、results 采样）、083、008/013/058 等 | 结构/layout/spec.md/README 索引；001 `spec.md`/`plan.md`/`tasks.md`/`ren-wu-shu-001.md` 全文带关键词计数；083 spec 与 README；各 results 目录抽样与 JSON/JSONL 机检 | **中**（001 与 083 深，其余目录结构＋关键文件） | D-04、D-06、C-05（b0-trial） |
| `baseline/`（115 文件） | `sources.json`/`alt-sources.json`/`ru-sources.json`/`toc.json`/`layout?`（在 rules）`errata*`/`ru-paragraphs.jsonl`/`witnesses/textlayer/registry.json`/`termbase/*.tbx` | 58 本来源汇总/去重/页数（49,859）；36 条勘误全表＋SHA；`errata.schema.json` 标准校验；registry 结构/计数；TBX conceptEntry 计数；`ru-paragraphs` 路径；visual 对照 spread 139/393、scan 58、p 7/10/11/12 | **深** | C-04、C-08、C-09、D-08 |
| `en/`（347 `.md`）`zh/`（349 `.md`）`ru/`（36 `.md`） | 全文文本计数/引号/lint | `en/` 实际仅有 12 页 B 组实质转写（卷 VI scan 1–12）＋000 卷 I p.1–11 试点；A5 三页试金石；逐行读 `en/` 卷 I 导言前 100 行与卷 VI 前言；`zh/` 305 章骨架；`ru/` 35 正文全部词数（143,778）与内容抽查；`mkdownlint` en/ru/zh 0 问题 | **内容层样本深、全量仅机检**（翻译阶段本审计不做译文语义审校） | C-15、L-02、L-03、D-05 |
| 生产站 `https://taophilosophy.github.io/` | 7,396 HTML/459.9 MB（13,462 文件/737.9 MB）；25 浏览器 URL；线上采样 50 字节级＋120 外链 | 全量产物离线审计（链接/锚点/重复 ID/多 H1/SEO/SRI/CSP/模板残留/体积）；真实 Chrome 159＋axe 4.14 矩阵；HTTP 头与探针（robots/security.txt/favicon/404）；GitHub runs/deployments/CodeQL；主题/壳工作流源码 | **极深**（全量离线＋运行态＋源码＋GitHub API） | S-01、S-02、S-03、S-04、S-07、S-09、S-10 |
| 演示站 `https://taophilosophy.github.io/zola-sep/` | 37 sitemap 页；37＋6 移动浏览器 URL；全部 `zola-sep` 源码（workflows、tools、templates） | 全量离线（37 页）＋真实 Chrome 矩阵＋源码与 workflow 逐文件＋GitHub deployments/runs/告警＋工具箱 376 单测/覆盖率/clippy/deny/fmt | **极深** | S-05、S-06、S-07、S-08、S-09 |

## 8. 修复路线图与待用户裁定事项

### 8.1 路线图（按优先级）

**P0（24–48 小时内，止血 / 防继续产生错误数据）**

| 序号 | 动作 | 对应条目 |
| --- | --- | --- |
| 1 | 在规则/README/任务书撤回 `sep check --all` 作为收工检查的指引；修复前先备份或 `git restore` 已被写脏的 5 文件；给 `check terms` 加只读开关 | C-01 |
| 2 | 暂停任何用 `default_text` 自动改写 `en/`/`zh/` 的批处理（22 条 printed_erratum 的 16 条 `direct_correct` 是编辑指令句）；在裁决 C-04b 前只允许人工对照勘误页原图操作 | C-04b |
| 3 | 清理生产站部署阻塞：手动 `workflow_dispatch` 一次；把 `site-metrics` 纳入 `quality.yml`；`shu-yu-biao` 拆页或调预算（留余量）；维护一次 `main` 的 `deploy` 验证 | S-01、S-02 |
| 4 | 修 `rounds compare` 三处假共识（对称多重集 + `is_punct` 含上标）；回查 V1.2 lane 批 A 7 页中凡“页边/脚注只在一轮出现”的页是否被误判 `consensus:true` | C-02 |
| 5 | 对 L1/D-20 复议：“六类全 not_applicable”在卷四 p.261 已被证伪，暂停以其为前提的下游结论；补内容形态复核 | C-10 |
| 6 | 法务：暂缓新增卷 III–VIII 公开内容，出具中/美/续展评估；`ru/` 做下架/授权抉择 | L-01、L-02 |

**P1（1 周内）**

| 序号 | 动作 | 对应条目 |
| --- | --- | --- |
| 7 | 提交 `errata` 统一裁定后的 Schema/`errata.rs`/契约/ADR-0166/0149 同步（含 12+1 条中文占位清理、17 条指令句结构化、8 条 transcription_error 增 `transcribed_text`/applied） | C-04a/b/c/d |
| 8 | 修 `summary` 注入（`esc` 换行、`path` 校验、失配计数对账）＋补负控单测；修 `rounds check` 对 `.jsonl` 的收集；补 `rounds` 契约×实现 4 处失配 | C-03、C-05、C-06 |
| 9 | 修 `fb2 foreword_path` 并重生成 `ru-paragraphs.jsonl`；把 `1.fb2`/`2.fb2` 入归档与 `check sources`；修 `witness.rs` vol4 补登逻辑并清理 registry | C-08、C-09 |
| 10 | 生产站 a11y：修主题 `dom_id` 重复 ID、MathJax `\eqref` `<a>` 命名、`/summary/` `/mu-lu-s/` `target-size`、`--urls-file` 扩面进 CI；修 `sepctl audit/anchor` percent-decode | S-03、S-04 |
| 11 | `zola-sep`：升级 `tiny_http 0.12.2`；`dependabot` 增 cargo `/tools`；CI 加 `cargo deny`；`pages.yml` 待 `ci` 成功；`release.yml` 加 CI 前置、semver 正则、`v3` 单调与 tag 保护；补 `fmt` 门与 `rust-toolchain.toml`；在 CI 自测 `deploy-pages.yml` | S-05、S-06、S-08 |
| 12 | 两站点仓开 ruleset（deletion/non_fast_forward/required checks）＋`secret_scanning_push_protection`；处理生产仓 3 条 open CodeQL 告警（`quality.yml` `inputs.ref` 收紧或拆文件） | S-07 |
| 13 | 修 42 条死链并让 `links.yml` 可在 PR 触发；补 `specs/008/013/058` `spec.md` 与 README 索引；`toc.json structure.rules` 文本更新；`check_structure_counts` 加 `max_path_len` 校验 | P-01、P-02、D-01、D-03、D-04 |
| 14 | `NOTICE` 重写（HathiTrust/卷四本地扫描、`sep-core` 实况、ru）；`AGENTS.md` 三个数字修正；任务书/spec 同步 ADR-0159；`textfree-check-vol1.json` 重生成 | L-03、D-05、D-06、D-08 |

**P2（2–4 周内 / 结构与长期）**

| 序号 | 动作 | 对应条目 |
| --- | --- | --- |
| 15 | `rounds.rs` LCS 算法改线性空间（Hirschberg/分块），设页长上限与基准回归；`rounds alto` 补坐标或明确 text-only 并修 R-16 声明 | C-07、C-05 |
| 16 | ADR-0149 实施闭环（Schema/契约/spec/任务书/新记录强制字段）；ADR 状态统一词汇＋状态/索引机检；`check repo` 增 layout/死链/ADRSchema 校验 | C-04d、D-07、P-02 |
| 17 | 主仓 Actions 权限收紧（`read`/禁自动批准/`selected`）＋main 规则集加 `required_status_checks`＋`links.yml` 去掉 `continue-on-error` | P-03、P-04、P-01 |
| 18 | `sep-core` 修 `http.rs` 吞错、`qchain.rs` 工具名、`sync_guard.rs` subject/worktree；`SECURITY.md`/`rules/README`/`rules/06` 重写 `sep check`/`termbase` 边界说明 | C-11、C-13、C-01、C-12 |
| 19 | 文档化 Windows `core.longpaths` 与路径上限；`specs/083` 证据归档；项目许可根级区分；演示站图标/build-info/security.txt/未实现命令标注；`/guan-yu/`、`/qian-yu/` 拼音标题修复（SEP-CN 上游） | P-06、D-04、L-04、S-08、S-03 |
| 20 | `content.rs` unwrap 清理与 `sep-core` `unwrap_used` 分区治理；L1 重做（全 58 本样本） | C-14、C-10 |

### 8.2 需用户裁定的事项（建议先答，再动代码/数据）

1. **ADR-0166 决策 3 vs 决策 4 冲突**：是否采用“`default_text` 存订正后目标词/句；`errata_page.text` 存整句原文；`first_printing.text` 记原印真实串（可空）＋新增 `operation/anchor` 字段”的方案？22 条数据由谁/何时重制？
2. **`transcription_error` 增加 `transcribed_text` 与 `applied` 字段**（并回填 8 条已修正记录）是否采纳？
3. **L1/D-20 复议**：是否撤回“六类全卷 not_applicable”并在全 58 本重做内容形态普查？`content.rs` 是否纳入“无 content.jsonl 时友好模板”改造？
4. **L-01/L-02 法律处置**：卷 III–VIII 是否改为不公开托管（或仅元数据）？`ru/` 是否移出公开仓库（需否重写 Git 历史）？
5. **`sep check --all`/`sep check terms` 写盘**：是否将 `sep` 全部 `check` 子命令改只读并在本书规则删除“收工跑 `sep check --all`”指引？或仅加 `--write` 显式开关？
6. **ADR-0159 与任务书**：“成对调用 OCR1/OCR2”条款在任务书 L7/L68/L189 与 spec L5/L208 是否统一改注废止？同时补 D-21/D-23 到四件套？
7. **`v3` 标签与演示站**：是否废弃可动 `@v3` 改推荐精确版本/40 位 SHA？`pages.yml` 是否必须等 `ci.yml` 成功才部署？
8. **修复顺序批准**：先按 §8.1 P0 中 1–6 还是先做 P1 中的 `errata`（C-04）整套？本报告不代行任何改动。

## 9. 审计限制与未验证项（诚实声明）

* **未在本会话重跑的重活**：84 水印的 PyMuPDF 49,859 页全量复算（引 `specs/084` 验收留档 + 本会话 25 单测随 `cargo test` 通过）；`cargo test` 的 `zola-sep` 376 测与主仓 1,546 测之外，未对 `sep-core` 140+ 文件逐行重读（按 ADR-0134 冻结复用约定以门禁/覆盖率/上游 diff 抽检）。
* **采样性**：生产站外链仅抽 120/18,137；线上字节一致性随机 50 页（非全量线上 7,396 页抓回，全量是基于本地同提交重建产物离线审计＋50 随机页字节比较，校验线上与本地一致）；浏览器只跑 Chrome 159（未跑 Firefox/Safari/Edge）；无屏幕阅读器真实走查；移动端只测 375×667 Chrome 6 页。
* **未查外部数据库**：美国版权续展登记未逐卷查（需联网查 Stanford Copyright Renewal Database / Catalog of Copyright Entries）；`tiny_http` 0.12.2 修复版仅 `--dry-run` 验证兼容未实际升级（修复由用户执行）。
* **并发会话**：工作树持续被另一会话修改（`--audit` 结束 03:56 时 `git status` 仍有 11 M）；`target/release/thorndike.exe` 已是对方 03:23 构建物，本报告全部 HEAD 结果均来自隔离 `head-src`；对工作树 WIP 的评估仅截至 03:56。
* **非断言**：本报告未对译文（`zh/`）语义做六轴审校（`zh/` 现仅 305 章骨架，翻译阶段未启）；未对 SEP-CN 文档内容正确性做全量审查（站点审计仅限其站点形态与配置）。
* **GitHub Pages 缓存**：线上 `build-info`、HTTP 头取自 19:49–19:56 UTC 的单次快照；边缘缓存节点可能短时不同。

## 10. 证据索引与复现命令

所有证据在 `target/audit-report/evidence/`（可随报告带走；大文件留在本机临时位置，均标注）：

| 证据文件 | 内容 |
| --- | --- |
| `consolidated-metrics.json` | 本报告全部关键数字的唯一抽取底稿（HEAD 计数、toc、registry、browser 汇总、offline 汇总、TBX、AGENTS 差异） |
| `head-static-summary.json` | 全仓 2,064 文件静态扫描原始摘要（JSON/XML/链接/ADR/specs/toc/sources/tasks） |
| `broken-markdown-links-head.json` | 42 条死链（file:line:target，含 lychee 是否排除标志） |
| `errata-full-dump.txt` | `errata.jsonl` 36 条中 22 条 `printed_erratum` 与 8 条 `transcription_error` 全字段表＋disposition×comparison_type 矩阵 |
| `alto-4-4.xsd`、`xlink.xsd`、`rounds-alto-sample.xml`、`alto-xsd-validation.txt` | 官方 ALTO 4.4 XSD 与 `lxml` 校验结果（`valid: True` 0 error） |
| `head-gates/` | 纯 HEAD 门禁 JSON：`purehead-with-sources-check-all.json`、`purehead-fb2-render-check.json`、`cleanhead-rounds-b0.json`、`worktree-witness-default.json`、`worktree-witness-archive.json`、`worktree-fb2-check.json`、`worktree-tei-check.json`、`rounds-check-uncertain-ok.json`、`rounds-blank-min.json`、`rounds-head-string.json`、`termbase-render-fixture.json` 等 |
| `browser-reports/{prod-ci,prod-ext,prod-404,demo-all,demo-mobile}.json` | `sepctl browser` 原始 JSON（含每页 axe/dom 明细） |
| `site-deep-results.json` | 重复 ID 全表（30 页）、ARIA 断引 24 页 66 处、liveRandom50（50/50 字节相等）、外链 120 抽样（0 死链） |
| `live-headers-and-probes.json` | 两站首页/robots/security.txt/favicon/build-info/404 的 HTTP 状态与头 |
| `github-open-alerts.txt`、`github-meta/` | 三仓 CodeQL/Dependabot/Secret 开放告警；rulesets、branch rules、Actions 权限 JSON |
| `logs/rust-gates.log`、`rust-cov-seq.log`、`zola-rust-gates.log`、`live-local-build.log`、`browser-runs.log`、`markdownlint-runs.log`、`ml-summary-0.25.0.json` | 各门禁原始输出（含 1,546 / 376 测试行、覆盖率、RUSTSEC、7,396 页构建） |
| `scripts/` | 本审计全部复算脚本：`audit-head-static.mjs`、`offline-site-audit.mjs`、`site-deep-verify*.mjs`、`robustness-tests-2.mjs`、`summary-gate-bypass-test.mjs`、`errata-verify.mjs`、`crawl-v2.mjs`、`dump-errata-full.py`、`build-metrics.py`、`schema-lib.mjs` 等 |
| 大件（本机，不入报告包） | 生产离线 7,396 页产物与 1.39M 边：`C:/Users/ykla/AppData/Local/Temp/thorndike-audit-sites-20261230/taophilosophy.github.io/public` 与 `…/offline-audit-clean/offline-edges.jsonl`（143 MB）；`head-src` 净克隆、6 组 compare 夹具与全部裁片：`target/audit-work/` |

**关键复现命令**（在主仓根或标注目录执行）：

```bash
# 主仓门禁（应有主仓 _sources 与 RUSTUP_TOOLCHAIN=stable-x86_64-pc-windows-gnullvm）
cargo fmt --all -- --check && cargo clippy --all-targets --locked -- -D warnings -D unsafe_code \
  && cargo test --locked && cargo doc --no-deps --locked && cargo deny check
cargo llvm-cov --locked --workspace --exclude sep-core --lcov --output-path target/t.json --fail-under-lines 90
cargo llvm-cov --locked -p sep-core --lcov --output-path target/s.json --fail-under-lines 60
./target/release/thorndike --json check all          # 含 _sources：0；无 _sources：59 errors
./target/release/thorndike --json check repo         # 0
./target/release/thorndike --json errata check --shards
./target/release/thorndike --json fb2 render --check # HEAD：rc=1 E_FB2_DRIFT 1 文件
# 标准 JSON Schema 复核 errata（需 pip jsonschema>=4.20）
python -m pip install --target target/audit-work/pylib "jsonschema>=4.20,<5"
# 见 scripts 内 build-metrics.py / dump-errata-full.py / verify-errata-fb2.py

# 站点离线与浏览器（PowerShell/CMD 背景见 logs/browser-runs.log）
sepctl browser --target online --base-url https://taophilosophy.github.io/ \
  --urls-file prod-ext-urls.txt --chrome-path "<chrome.exe>" --viewport 1440x900 \
  --theme light --fail-on serious --axe axe-core/4.14/axe.min.js \
  --allowlist tests/browser/allowlist.toml --out prod-ext.json
# GitHub API
gh api repos/taophilosophy/taophilosophy.github.io/code-scanning/alerts?state=open
gh api repos/taophilosophy/zola-sep/deployments?per_page=5
gh api repos/taophilosophy/taophilosophy.github.io/actions/workflows/deploy.yml/runs?per_page=5
```

---

**报告签署**：WorkBuddy（只读评估审计）｜生成时间 2026-12-30 03:57 +08:00｜审计对象三仓 SHA 见 §2｜本报告及其 `evidence/` 包均位于 `target/audit-report/`，不在版本控制内，不改变任何受控文件、合同或站点状态。
