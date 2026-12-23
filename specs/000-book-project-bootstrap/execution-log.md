# 执行记录：000-book-project-bootstrap

**日期**：2026-12-16｜**状态**：阶段一完成；翻译暂停、`zh/` 仅骨架；第 1 卷印刷页 1–11 转写与原文治理就绪

## 1. 底本获取与校验

八卷 PDF 已下载至本地 `_sources/`（未纳入 Git），SHA-256 已写入 `baseline/sources.json` 并通过 `thorndike check sources` 校验。

| 卷 | 版次/来源 | PDF 页数 | SHA-256 前 12 位 | 版本页核验 |
| ---- | ---- | ---- | ---- | ---- |
| I | Macmillan 1929 第二版修订重印；IA DLI `in.ernet.dli.2015.166236` | 894 | `8f53272dbf4f` | 已见书名页：Second Printing with corrections / Volume I / 1929 |
| II | Macmillan 1929 第二版修订重印；IA ARLIMA `ahistoryofmagicthorn2ed` | 1054 | `ab28dfb788c7` | 待 ex-04 |
| III | Columbia UP 1934；IGNCA ASI 38120（Wayback 20220922061521） | 860 | `4c14ff7eed92` | 待 ex-04 |
| IV | Columbia UP 1934；IA DLI `in.ernet.dli.2015.530350` | 794 | `566e6c6d5dcb` | 待 ex-04 |
| V | Columbia UP 1941；IA DLI `in.ernet.dli.2015.530351` | 726 | `f3f3e52dda51` | 待 ex-04 |
| VI | Columbia UP 1941；IA ARLIMA `ahistoryofmagicthorn6` | 796 | `eee87ee90fb0` | 待 ex-04 |
| VII | Columbia UP 1958；IGNCA ASI 38124（Wayback 20221017092417） | 714 | `94b7a4f60020` | 待 ex-04 |
| VIII | Columbia UP 1958；IGNCA ASI 38125（Wayback 20220922115324） | 822 | `df45c9dc6fe1` | 待 ex-04 |

## 2. 工程骨架

* GitBook 配置 `.gitbook.yaml`，目录唯一源 `zh/SUMMARY.md`。
* 八卷 `zh/` 与 `en/` 镜像目录及 `00_Front_Matter.md` 骨架；第 1 卷第 1 章 `01_Introduction.md` 已建立。
* 继承 SEP-CN `rules/`（241 个文件，含 ADR）；新增 `rules/00-book-project.md` 作为项目覆盖层。
* 项目宪法 `.specify/memory/constitution.md`、工程规格 `specs/000-book-project-bootstrap/spec.md`、入口 `AGENTS.md`、`README.md`、`RIGHTS.md`、`NOTICE`。
* 初始登记册 `zh/shu-yu-biao.md`、`zh/ren-ming-biao.md` 已录入第 1 章前 7 页所用术语与人名。

## 3. Rust 工具链

* 新增 workspace `thorndike-core/`，二进制 `thorndike`；`#![forbid(unsafe_code)]`，workspace lints `unsafe_code = "forbid"`。
* 已实现检查命令：`check sources`、`check summary`、`check quotes`、`check doc-size`、`check junk`、`check pages`、`check all`。
* `cargo fmt --check` 通过。
* `cargo clippy --all-targets --locked -- -D warnings -D unsafe_code` 通过。
* `cargo test --locked`：4 个单元测试全部通过。
* `thorndike check all --json`：`ok=true`，0 error / 0 warning；`pages.markers=7`、`translated_markers=7`。

## 4. 第 1 卷第 1 章进度

扫描页序与印刷页码映射（1929 年第一卷第 1 章，PDF 第 47–84 页，印刷页 1–38）：

* 已完成印刷页 1–7（扫描页 47–53）的英文逐页转写与中文翻译。
* 页级台账：`baseline/transcription/vol1/pages.jsonl`（7 条）。
* 页界标记：`en/` 中 7 个 `<!-- p.N -->`；`zh/` 中 7 个 `[^pgN]` 脚注与定义配对。
* 边注转写为对应段首加粗短句（`**Aim of this book.**` 等），译文同例。
* 原书脚注按 `fn<页>-<序号>` 键转写与翻译（fn1-1、fn2-1、fn3-1、fn5-1..4、fn6-1..6、fn7-1）。
* 待续：印刷页 8–38；前置页（扫描页 7–46）；第 2 章及后续各卷。

## 5. 未决与待办

* 书末索引与书目索引的翻译/保留方式，待用户裁定。
* 插图与图版处理方式，待遇到具体图版时裁定。
* 中文译文内容许可（是否采用 CC BY-SA 4.0）待定。
* 尚未执行 `git commit` / `git push`（待用户指示）。
* SEP-CN 目录保持只读；本次未对其执行任何写操作。

## 6. 复核、回退试点与工程改进（2026-12-16）

* **翻译暂停**：回退 `zh/Volume_I_The_First_Thirteen_Centuries_of_Our_Era/01_Introduction.md` 为 H1 骨架；`zh/shu-yu-biao.md` 与 `zh/ren-ming-biao.md` 清空试点条目。`zh/SUMMARY.md` 与八卷前置页骨架保持可解析。
* **页级台账补齐**：`baseline/transcription/vol1/pages.jsonl` 补入印刷页 8–11（共 11 条），p.10/p.11 条目记录 `fn10-7` 跨页续接与 p.11 页末断句；`source_sha256` 与 `sources.json` 卷一对账通过。
* **两处细节核对**：
  1. `fn10-7` 在 p.10 右栏底部起始，p.11 左栏继续、跨至右栏顶部后才是 `fn11-1..3`（逐页扫描图与裁切块核对）。
  2. p.11 两条右边注 `Demons and disease.` 锚定第 2 段（“In ancient Egypt, however…”）、`Magic and science.` 锚定第 3 段（“In the case of medicine…”）；页末止于句中 “dominate all the”，须与 p.12 首句拼接后再记页锚点。
* **版式台账**：新增 `baseline/transcription/vol1/layout.jsonl`（11 条），记录每页页眉、边注侧别/折行/锚点、脚注分栏与续接；`baseline/README.md` 补字段表与卷一实测结构说明。
* **脚注定义整理**：`en/.../01_Introduction.md` 的 36 条脚注定义按页码/页内序号重排（内容未改，校验 36 refs = 36 defs）。
* **工程改进**：`thorndike-core` 拆分为 `lib.rs` + `src/bin/thorndike.rs` 薄入口与 7 个检查模块；新增 `check repo` 与版式台账判据；`sha2` 升级 0.11.3、移除 `serde_json` 的 `preserve_order`（去 `indexmap`）；`deny.toml` 清理无效 skip 并全绿；新增 CI、Dependabot、`DEPENDENCIES.md`、`CONTRIBUTING.md`、`SECURITY.md`、`CITATION.cff`、`thorndike-core/README.md`。
* **门禁实测**：`cargo fmt --check`、`cargo clippy --all-targets --locked -- -D warnings -D unsafe_code`、`cargo test --locked`（45 单元 + 5 集成）、`RUSTDOCFLAGS=-D warnings cargo doc --no-deps --locked`、`cargo deny check`、`cargo llvm-cov`（行 92.68% ≥ 90%）、`thorndike check repo`（0 error / 0 warning）、release 二进制 2.0 MB。
* **未提交**：以上改动仍待用户指示提交/推送；详情与待决项见 `results/2026-12-17-full-review.md`。

## 7. SEP-CN 适配复核与工程收口（2026-12-17）

* **复核**：`results/2026-12-17-full-review.md`。规则再基线与本书适配决定见 `rules/adr/0127-规则再基线与本书适配.md`；六轴判据与试金石复刻见 `specs/060-six-axis-quality-gates/`。
* **门禁修复**：`rules/layout.json` 本书化并作为 `thorndike check junk` 唯一白名单源；`.gitignore` 增运行态例外；`cargo test`、`check repo`、`check all` 复绿（52 单元＋5 CLI 集成全过）。
* **数据与登记**：`baseline/sources.json` 卷 III–V 版次改用实际后印次并置 `edition_verified=true`；新增 `baseline/alt-sources.json`（35 对校本）；`check sources` 覆盖 43 本口径。术语／人名改为 TBX-Core 机器源（`baseline/termbase/`），`thorndike termbase check/render` 落地。
* **CI 与 markdownlint**：CI 增 markdownlint 只读步骤（en 硬门，默认全仓告警级）；`en/` 修复 MD012 后 en 只读 0 issue；规则与 `ci-workflows` 表更新。
* **覆盖率**：本地 `cargo llvm-cov` 行覆盖 91.93%（CI 阈值 90%）。
* **未提交**：本批改动待本次提交/推送；001 任务书重写列为 B 组待办（用户 2026-12-17 指示）。

## 8. 更正与复测（2026-12-18）

* **check repo 复绿**：§6 记录的 `E_JUNK`（根目录 `.workbuddy`）已由 ADR-0127 第 3–4 条修复（`check junk` 读取 `rules/layout.json` 单一源、`.gitignore` 增运行态例外）；2026-12-18 复测 `cargo run --locked --release -- check repo` 输出 `ok`（exit 0）。§6 所记“check repo 因 `.workbuddy` 红”为当时实测，保留不改。
* **ADR-0127/0128 已落地**：首轮再基线至 SEP-CN `86517e6`、二次再基线至 `a1c9a40ac` 与 CI 真实化，见 `rules/adr/0127-规则再基线与本书适配.md`、`rules/adr/0128-二次再基线与CI真实化.md`；改动在当前工作树，尚未提交。
* **门禁复测**：2026-12-18 同日代码并发改动定稿后，`cargo test --locked` 102 项单元 + 6 项 CLI 集成全过；`cargo llvm-cov --locked --workspace --summary-only --fail-under-lines 90` 行覆盖率 93.17%。此前同日 01:25 时点曾测得 52 单元 + 5 集成、91.93%（与 2026-12-17 记录一致）；中间 101+6／93.14% 为加入 termbase 测试前状态。本日志以定稿后的 102+6／93.17% 为最新。§6 的“45 单元 + 5 集成／92.68%”为 2026-12-17 代码拆分前的旧实测，保留为历史；`spec.md` §8 的同一旧数已更正。
* **底本字段**：`baseline/sources.json` 的 `verification.pages_checked` 更名为 `page_count_verified`，口径见 `baseline/README.md`；该更名不改变 `check sources` 的机检字段（哈希、字节数、`pdf_pages` 仍为必填）。
