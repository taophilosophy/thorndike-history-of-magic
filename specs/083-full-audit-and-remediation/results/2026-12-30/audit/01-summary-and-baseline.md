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

> 本文为 2026-12-30 全仓与三站点审计报告分册：一、摘要、基线与交叉纠错（§1–§5）。总索引见 `00-INDEX.md`；报告原文按 § 连续。

## 1. 执行摘要（结论先行）

本次审计对三仓做了**逐层、可复核**的核查：主仓 2,064 个受跟踪文件（1,205 `.md`、392 `.json`、178 `.rs`、147 `.jsonl`）全量静态扫描＋全部 Rust 门禁实跑＋净克隆 `6b9da42` 隔离复跑＋第三方标准校验器（`jsonschema 4.26.0`、`lxml` XSD、axe-core 4.14、真实 Chrome 159）；对生产站执行了 7,396 个 HTML 产物（459.9 MB）离线全量审计（1,392,925 条边）、线上 50 个随机页面逐字节比对、25 个线上 URL 真实浏览器矩阵；对演示站执行了 37 页离线审计与 37＋6 移动页真实浏览器矩阵；对 GitHub 侧读取了 workflows 运行史、deployments、CodeQL/Dependabot/Secret 告警、rulesets、Actions 权限。

**总计 48 项发现**：S2（High，高）12 项、S3（Medium，中）21 项、S4（Low，低）11 项、Info（正向/观察/限制）4 项。另单列 **X 组 7 条交叉验证与纠错**（纠正并行 001 审计稿 3 项结论、本审计中途 8 处初判误读，以及 1 个工具假阳性族）。

**最优先的七条结论：**

1. **法律与公开暴露（L-01/L-02，High）**：`RIGHTS.md` 只论证中国法公有领域，而仓库公开托管于美国 GitHub；按美国 95 年发表期规则，卷 III–VIII（1934/1941/1958）推算 2030／2036／2054 年才进入公有领域（未核续展）。`ru/` 收录 2018 年俄文商业译本 143,778 词（1.80 MB）无任何许可，`NOTICE` 未提。两者均属实质性版权合规风险。
2. **生产站部署停摆且门禁分裂（S-01/S-02，High）**：线上仍是 2026-12-29 12:00:43Z 的 `1f247d19`（docs `1359f015`），而 `main` 已是 `6bff9591`（docs `eb41ca0c`），落后约 7.8 小时。定时 run `52546587741` 因 `max_html_kb=2512.5 > 2500.0` 在 `site-metrics` 失败；`site-metrics` 只在 `deploy.yml` build 不在 `quality.yml`，`sync` 提交 `[skip ci]`，且 run 元数据 `head_sha` 仍显示 `1f247d19` 而实际构建的是 `sync` 推上去的 `6bff9591` —— 校验—构建—归属三者脱节。
3. **生产站 7,396 页中存在真实可访问性与结构缺陷，CI 仅抽 2 页不可见（S-03，High）**：真实 Chrome 159＋主题自带 `sepctl browser --fail-on serious` 在 22 个扩展页上 **13 页 fail**（axe serious **1,059**：`/summary/` 983 处 `target-size`、`/mu-lu-s/` 24 处、MathJax `\eqref` `link-name` 50 处等；DOM 54 条含 24 页侧栏 `sep-nav-d-catalog-*` 重复 ID 致 66 处 ARIA 引用失效、3 页多 H1）。CI 只测 `/` 与 `/a/abduction/` 两页全绿。
4. **核心门禁可被系统性绕过或误判（C-02/C-03/C-10，High）**：`rounds compare` 用单向差集与 `BTreeSet` 去重，三组夹具实证 **r01 独有页边/脚注或重复同文脚注块时判 `consensus:true` 假绿**；`thorndike summary` 的 `esc()` 不处理换行，两案实测让 **727 条链接变 726/724 条且三门（`summary build`、`summary build --check`、`check summary`、`check repo`）全 exit 0**；L1“六类内容形态全卷 `not_applicable`（D-20 收口）”被卷四跨页 139 原图目视证伪（真实图表 `TABULA…` 在 p.261），且 L1 只扫 6,271/49,859 页（12.58%）。
5. **勘误体系契约自相矛盾且无法机器执行（C-04，High）**：22 条 `printed_erratum` 的 `default_text` 全部等于整句 `errata_page.text`，其中 **17 条是英文编辑指令句**（16 条 `direct_correct`）；`first_printing.text` **13 条含中文**（12 条 `（原印…）` 占位＋1 条中英混排），ADR-0166 决策 4 自己把介词 `Before` 误作原印读法（原图 393R 目视证实）。标准校验器实测 HEAD Schema 1/36 失败（E-1001）；ADR-0149（已批 2026-12-24）三字段在 HEAD Schema 因 `additionalProperties:false` 被直接拒绝，从未落地。
6. **工具链与文档存在写库副作用陷阱（C-01，High）**：`sep check --all` / `sep check terms` 在干净克隆实测 **覆写 5 个入库历史证据文件**（约 +9,069/−9,067 行，含 2026-11-26 日期戳快照 `person-terminal-2026-11-26.tsv`）且静默吞掉写失败；`SECURITY.md:22` 未把 `sep check` 列为写盘命令，而 `rules/README.md`、`rules/06:69` 又指引把 `sep check --all` 当收工检查。
7. **演示站发布链已真实放行过 CI 红灯提交（S-05/S-06/S-07，Medium）**：`zola-sep` commit `1b60b2fd` 的 `build`（CI）失败而同刻 `Pages` 成功并生成真实 deployment `8877207156`；`release.yml` 推 `v*` 无 CI 前置、`v[0-9]*` 校验过宽、`v3` 标签可被 `push -f` 回退；`tiny_http 0.12.0` 命中 `RUSTSEC-2026-0729`/`-0730` 无任何依赖门禁；两站点仓 `rulesets=[]`、`secret_scanning_push_protection=disabled`，生产仓另有 3 条 open CodeQL 告警（2 High + 1 Medium）。

**整体评价**：主仓工程化底子扎实（`cargo fmt/clippy -D warnings -D unsafe_code/test 1,546/doc/deny/coverage 90.69%·73.53%/check toolchain` 全绿；零 `unsafe`；零入库 PDF/脚本；生产站 7,396 页零断链、SRI 20/20、50/50 随机页字节一致；演示站运行态全 0 缺陷），文档与治理体系的构想也罕见地完整。但“**机检绿＝内容对**”的链条在若干核心判据（SUMMARY/rounds/errata/L1）上并不成立，且三仓均存在可立即整改的治理与合规缺口。多数 High 项可在 1–2 天内以核对、回滚、禁用与配置修改止血；内容性 High 项（L1/勘误/法律）需要用户裁定。

## 2. 审计基线与对象

### 2.1 三仓基线（截至 2026-12-29 19:56 UTC）

| 对象 | 版本 | 关键计数 |
| --- | --- | --- |
| 主仓 `thorndike-history-of-magic` | `HEAD = 6b9da429682a97cd3f33f39cce3632afc0fd8579`（2026-12-29 23:48 +08） | 2,064 文件：specs 663、zh 350、en 348、rules 291、sep-core 164、baseline 115、ru 38、thorndike-core 27、.specify 17、.github 13、tools 8、tasks 2、journal 1；扩展名：`.md` 1,205、`.json` 392、`.rs` 178（25＋153）、`.jsonl` 147、`.tsv` 71；`.pdf` 0、`.py` 0 |
| 生产站壳仓 `taophilosophy.github.io` | 远端 `main = 6bff9591cfb8d3bc6e81b8fe531f9747d56b1739`（2026-12-29 14:57:56Z）；**线上 `/build-info.json`**：`sha 1f247d19`、`docs 1359f015`、`theme 52408753` | 3 workflows（deploy/quality/pins）、`docs` 子模块钉 SEP-CN、`themes/zola-sep` 子模块钉主题 |
| 演示站 `zola-sep` | `HEAD = 远端 main = 5240875378016b4cbdb2fd8015fbdc2d9834759d`（2026-12-29 11:38:47Z） | 9 workflows（assets-pins/ci/compat/deploy-pages/gates/pages/pins/release/visual）；`tools/` Rust 工作区 376 单测 |
| SEP-CN 上游 `taophilosophy/SEP-CN` | 远端 `main = 8f8c975d2fb241f6c7c73412a92fb62b205dad48`（2026-12-29 19:01:50Z） | 仅读；与壳仓 `docs` 指针 `eb41ca0c` 对比：`main` 又领先一层 |

**两个站点与本仓的真实关系（澄清）**：主仓自身**没有**公开部署站（`has_pages=false`、`homepage=null`、`deployments=[]`、`rules/00` §8.2 明写“本书无站点构建链”；`tphil.gitbook.io` 307 跳转后 404；`taophilosophy.github.io/thorndike-history-of-magic` 404）。用户指认的“部署网站”与“演示网站”实为 **SEP-CN 项目**的阅读站（`docs` 子模块+主题子模块）与 **zola-sep 主题演示站**，二者均不部署本仓任何内容，仅共用 `taophilosophy` 组织与技术栈。本报告按用户指认审计这两个真实站点，同时明确该边界，避免把 SEP-CN 站点缺陷张冠李戴到本书仓。

### 2.2 主仓工作树并发改动（非 HEAD，不归入 HEAD 缺陷）

审计期间另一会话在 `HEAD` 之后继续编辑工作树（11 个 `M`＋ 1 个未跟踪 `specs/001-critical-en-base-text/results/2026-12-30-001-full-audit.md`），并在 03:23 重编了 `target/release/thorndike.exe`。本报告严格执行以下隔离：

* 所有“HEAD 实测”均使用**隔离净克隆** `target/audit-work/head-src/`（`git clone --no-checkout` + `checkout 6b9da42`）内 01:58 构建的 `thorndike.exe`（`sha256 541a95e7…`）＋只读联接的真实 `_sources`，**不是**被并发会话覆盖过的 `target/release/thorndike.exe`（`sha256 7f602432…`，03:23:55 重建）。
* 并发未提交改动涉及：`rounds.rs`（+350）、`errata.rs`（+250，出现 ADR-0171 注释）、`fb2.rs`（+88）、`cli.rs`（+11）、`baseline/errata/errata.schema.json`（+166，`allOf` 13→18、`default_property` 增加 `adjudicator` 等）、`baseline/ru-paragraphs.jsonl`（4 行修正）、`rounds-compare.jsonl`、`rules/adr/0169`、两份契约、`execution-log.md`、`errata.md`。这些**多半正在修复并行 001 审计稿提出的问题**，但截至审计结束尚未提交、未通过任何门禁复验，故不计入本报告的“已修复”或“HEAD 缺陷”；相关条目（如 E-1001、fb2 4 行、`adjudicator`）均以 HEAD 为准并标注 WIP 现状。**04:00 追加观察**：并发会话在最后几分钟又修改了 `spec.md`、`tasks.md`、`plan.md`、`ren-wu-shu-001.md`、`content.rs`、`l1-not-applicable.json`，并新增未跟踪 `specs/001-critical-en-base-text/results/2026-12-30-d20-supersede-l1-reopen.md`（名称显示其正在处理 D-20/L1 复议）——可见本报告 C-10/D-06 等条目正被对方独立响应；本报告所有结论仍以 `HEAD 6b9da42` 为基线，不受这些未提交改动影响。

### 2.3 方法与可复现性工具链（实际执行）

* 静态全量：`git cat-file --batch` 逐字读取 HEAD 全部 2,064 blob（BOM/UTF-8/CRLF/JSON/JSONL/XML/链接/ADR/TOML 结构）；自写 `audit-head-static.mjs`（UTF-8/BOM 0、CRLF 0、XML 错 0、JSON 错 1、JSONL 0）。
* Rust 门禁：净克隆 `cargo fmt --check`、`cargo clippy --all-targets --locked -- -D warnings -D unsafe_code`、`cargo build --release --locked`、`cargo test --locked`、`RUSTDOCFLAGS=-D warnings cargo doc --no-deps`、`cargo deny check`、`cargo llvm-cov`（自算 LCOV `LH/LF`）、`check toolchain`、`thorndike --json check all`／`check repo`／`errata check --shards`／`errata render --check`／`fb2 render --check`／`witness check`（默认与 `--archive`）／`rounds check`／`tei check`／`content check`／`termbase check`。
* 独立复算与夹具：标准 `jsonschema 4.26.0`（Draft 2020-12 Validator，HEAD Schema 独立文件）；`lxml 6.2.1` 对官方 ALTO 4.4 XSD 校验；`summary` 注入夹具（两案）；`rounds compare` 6 组夹具；`rounds check` 3 组夹具；`rounds alto` 导出；`termbase render` 一次性夹具；`sep check --all` 在净克隆执行并对比 `git status`/`git diff --stat`；`sep-core` 上游 `9c61660f9` 快照对比。
* 扫描页目视：PyMuPDF 渲染 `vol1_1929_dli` scan 58（A5 p.12，1200 dpi 单字裁片）、`vol1_1923_umich` p.7/p.10/p.11/p.12 脚注区、`vol4_1934_spread` 跨页 139（p.260＋p.261 图表）与跨页 393 右半（出版方 `ERRATA AND ADDENDA` 全页）、`vol6_arlima` scan 11，共约 20 张页面/裁片逐张目视。
* 站点：全量爬取与离线产物审计（`crawl-v2.mjs`、`offline-site-audit.mjs`，1.39M 边）；`sepctl browser`（真实 Chrome 159、axe-core 4.14、主题自己的 allowlist 与 `--fail-on serious`）对生产 25 URL＋演示 37 URL＋演示 6 移动 URL 实测，结果 JSON 全部落盘；线上 HTTP 头与探针（`curl`/`fetch` 手动跟随重定向）；GitHub API（runs、deployments、rulesets、actions permissions、code-scanning/dependabot/secret alerts）。

## 3. 严重度定义与问题总览

| 级别 | 定义 | 数量与编号 |
| --- | --- | --- |
| **S2 / High** | 可直接导致错误内容/错误放行、门禁系统性失效、显著法律合规风险、核心工具写库副作用 | 12：L-01、L-02、C-01、C-02、C-03、C-04b、C-04d、C-10、C-15、S-01、S-02、S-03 |
| **S3 / Medium** | 局部逻辑/契约缺陷、可复现配置缺口、文档与事实源实质漂移、性能或可复现性风险 | 21：L-03、P-01、P-02、P-03、P-04、C-04a、C-04c、C-05、C-06、C-07、C-08、C-09、C-11、D-01、D-02、D-03、D-04、S-04、S-05、S-06、S-07 |
| **S4 / Low** | 轻微不一致、文档表述失准、小范围改进 | 11：L-04、P-05、P-06、C-12、C-13、C-14、D-05、D-06、D-07、D-08、S-08 |
| **Info** | 正向确认、边界说明、审计限制 | 4：P-07、P-08、S-09、S-10 |

> 说明：下文台账条目按组别连续编号（L 法律、P 平台/治理、C 代码、D 文档数据、S 站点），每条含 **位置 / 证据 / 影响 / 修复建议**；所有行号均为 `HEAD 6b9da42` 行号（`zola-sep` 为 `52408753`，壳仓文件为其 `1f247d19`＝`6bff9591` 同内容，除 `docs` 指针外无差异）。

## 4. 交叉验证与纠错台账（X 组）

本组单独列出，目的是让读者能区分“一手实测结论”与“并行审计稿/中途初判被推翻的结论”，这也是本报告最需要被复核的部分。

| 编号 | 原说法（来源） | 复核结论（证据） |
| --- | --- | --- |
| **X-01** | 并行 001 审计稿：`errata.schema.json` 使 **23/36** 条失败（22 条缺 `reprint`） | **推翻**。用标准 `jsonschema 4.26.0` `Draft202012Validator` 对 HEAD `errata.schema.json`＋`errata.jsonl` 实测：**仅 1/36 失败** —— 第 10 行 `E-1001`（`classification='slip_typo' not one of ['typesetting_only','other']`，`allOf[2]` 漏 `slip_typo`）。`allOf[10]` 用 `if comparison_type != printed_erratum then required reprint`，22 条 `printed_erratum` 正确豁免；并行稿手写求值器未处理 `if/then + not`。`evidence/head-gates/` 与 `scripts/schema-lib.mjs` 均留档。 |
| **X-02** | 并行稿：`rounds alto` 不符合 ALTO 4.4 XSD 必需属性 | **推翻**。下载官方 `altoxml/schema` `v4/alto-4-4.xsd`（LOC 站点被 Cloudflare 拦截，经 GitHub 官方仓库取得）＋匹配 `xlink.xsd`，`lxml 6.2.1` 对自测导出实测 **`valid: True`、0 error**（ALTO 4.4 XSD 中 `HPOS/VPOS/WIDTH/HEIGHT` 为 `use="optional"`，仅 `PHYSICAL_IMG_NR` required 且已输出）。真实缺陷改为：零几何坐标（违项目 R-16）、《XSD 注释》定义 `String` 为空白分隔词串而整行 `"Hello world"` 塞入单个 `<String>`（无 `<Space>`）、`margin`/`footnote` 块均置于 `PrintSpace`、`fileName` 指输入 JSON。见 C-05 与 `evidence/rounds-alto-sample.xml`、`evidence/alto-xsd-validation.txt`。 |
| **X-03** | 并行稿：`spec.md` D-14 的“OCR1/OCR2 成对”仍作现行条款且无修订注 | **部分推翻**。`spec.md:49` D-14 行末**已有**“有效；OCR 子代理成对条款已被 ADR-0159 取代（2026-12-29）”。真正未注且直接矛盾的是：`spec.md:5`（承办行）、`spec.md:208`（0a 条）、`ren-wu-shu-001.md:7`（“成对调用例外**不变**”）、`:68`（R-17）、`:189`（B4）。见 D-06。 |
| **X-04** | 并行稿：`D-21`/`D-23` 在 001 四件套出现 0 次 | **确认成立**（HEAD 逐文件 `grep -c`：`spec.md`／`plan.md`／`tasks.md`／`ren-wu-shu-001.md` 均 0）。补：任务书 `:6` 日期清单 `D-14–D-19、D-22` 漏 `D-20`/`D-21`/`D-23`。 |
| **X-05** | 并行稿：A5 卷 I p.12 脚注 5 印本 `E. B. Havell`，预览误作 `F. B. Jevons` | **确认成立**。本审计中途曾以错误 `y` 区间裁片仅截到 `E` 顶横误判为 `F`；改用 1200 dpi 全高裁片（`target/audit-work/visual-crops/scan58_initial_real.png`）与底横清晰可见，且 3 份独立 ABBYY 文本层（`vol1_1923_bwb-c0abp560`／`princeton`／`umich`）均读 `E. B. Havell`，书目事实（E. B. Havell 著 *A Handbook of Indian Art*, 1920）一致。见 **C-15**。 |
| **X-06** | 审计过程中自身八处初判误读（均已按一手证据修正） | ① 生产首页 `<meta CSP>` 存在，首轮正则未匹配 minify 后的 `http-equiv=Content-Security-Policy`（无引号、属性重排）；② `$/` 自引用语法合法（GitHub 2026-07-30 changelog，runner ≥2.336.0）；③ 主仓 `dependabot.yml` 已含 `cargo` 周检（此前怀疑缺）；④ 两站点仓默认 token 权限已是 `read`（主仓才是 `write`）；⑤ `cspIssues=2471` 是 `alias.html` 纯 meta-refresh 页（无脚本）预期缺省，非漏洞；⑥ `rc2-dup-footnote-clean` 文件名含 “clean” 但内容实为“r01 单块两行 vs 单块一行”（`consensus:false` 正确）；真正的“双独立同文脚注块假共识”由 `rc-two-blocks-out.jsonl` 实证 `consensus:true`；⑦ `sepctl` 的 38 条 `audit/anchor` 是**工具假阳性**（`audit.rs:352–369` 未 percent-decode；live DOM 86/86 raw miss→decode 后 0 miss）；⑧ `templateLeftovers:25` 系 `<span class="sep-math">` 内 LaTeX 双花括号（`{{\rm opt}}`），非模板残留。 |
| **X-07** | 并行稿 `rounds check` 不校验“`status=ok` 含 `[?]`”被引为缺陷 | **复核后降级**：按 HEAD 契约 `rounds-jsonl.md:22`，单轮记录 `status` 是“该轮是否成功完成转写”的五值枚举（`ok/unclear/missing/blank/unreadable`），不是页面共识状态；`compare_page` 的 `round_has_uncertainty`（`rounds.rs:735–737`）会因 `[?]`/`[unclear]` 判 `consensus:false`。故 `rounds check` 放行单轮 `status=ok`＋`[?]` 本身不违契约；真实缺陷是契约×实现 4 处失配（C-06）与 compare 假共识（C-02）。 |

## 5. 正向确认（质量基础，避免失真）

* **工程门禁全绿（净克隆实测）**：`fmt` 0 diff、`clippy --all-targets -D warnings -D unsafe_code` 0、`build --release --locked` 0、`cargo test --locked` **1,546 passed / 0 failed / 60 ignored**、`doc -D warnings` 0、`cargo deny check` 0、`cargo llvm-cov` **thorndike-core 90.69%（17,750/19,573 行，门槛 90）**、**sep-core 73.53%（48,353/65,761 行，门槛 60）**、`check toolchain` 0；`Cargo.toml [profile.release]` 具 `lto="thin"`、`codegen-units=1`、`panic="abort"`、`strip="symbols"`、`trim-paths="object"`。
* **安全编码纪律**：两 crate `#![forbid(unsafe_code)]`（`thorndike-core/src/lib.rs:18`、`bin/thorndike.rs:1`、`sep-core/src/lib.rs:1`），全仓 178 `.rs` 无 `unsafe` 块；`thorndike-core` 非测试 `unwrap` 10 处、`expect` 10、`panic!` 0（详见 C-14）。
* **仓库卫生**：`git ls-files '*.pdf'`＝0、`'*.py'`＝0；`check repo` 0 error（summary 727/727、quotes 347 文件 0、doc-size 405 文件 0、junk 0 unknown、pages、transcription、summary-build、toolchain 全过）；HEAD 2,064 文件中 BOM 0、CRLF 0、XML 错 0、JSONL 0 错（唯一 JSON 错见 D-08）。
* **三语 SUMMARY 与目录结构**：`paths_count` 351＝实测（337 `.md`＋14 目录路径），`section_files_count` 17＝实测，`en/` 与 `zh/` 路径镜像差 0（`enOnly=[]`、`zhOnly=[]`），三语链接 727＝346+346+35（与实际 SUMMARY 行数逐一对齐）；`toc.json max_path_len=186` 与实际最大值一致。
* **站点运行健康**（详见 S-09）：生产 7,396 页离线审计 **0 断链**（1,392,925 边）、SRI 20/20、sitemap 2,518 全部 200、alias 2,471 张均 `noindex+canonical+refresh` 齐备、50/50 随机线上页与本地构建逐字节一致、浏览器矩阵 0 console/0 JS 异常/0 网络失败/0 CSP 违规；演示站 37＋6 移动页 axe 全 0、DOM 全 0、离线 0 断链/0 锚错/SRI 20/20。
* **上游复用与依赖**：`Cargo.lock` 锁定＋CI `--locked`；`cargo deny` 通过（主仓 `ureq/rustls/webpki-roots` 等合规，`deny.toml` 仅允许 Linux/Windows-gnullvm 两目标）；`zola-sep`/壳仓 `actions/permissions` 均为 `allowed_actions=selected`＋`sha_pinning_required=true`＋`default_workflow_permissions=read`（比主仓更严）；三仓开放 Dependabot 告警 0、Secret 告警 0（主仓 Secret push protection 已启）。
* **水印清洗（084）**：`wm` 25 单测随 `cargo test` 通过；49,859 页清洗与 53 页 `non_cleanable` 的终验引 `specs/084-watermark-clean/results/2026-12-28-overlap-fix-acceptance.md`（本会话未重跑 PyMuPDF 复算，列入 §9 限制）。
* **文档自省质量**：`specs/083`、`specs/001` 历史审计做到逐项问题编号＋修复映射；`rules/adr/0166` 等对自身实施边界有诚实记录（尽管存在本报告指出的新矛盾）。
