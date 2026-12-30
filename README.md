# 魔法与实验科学史（中译）

林恩·桑代克（Lynn Thorndike，1882—1965）《A History of Magic and Experimental Science》（1923—1958，八卷）简体中文翻译项目。

* 译本目录：[zh/SUMMARY.md](zh/SUMMARY.md)
* 英文底本：`en/` 为据扫描页逐页转写的忠实原文，保留原书页码锚点。
* 中文译本：`zh/` 与 `en/` 路径逐字镜像，原书页码以脚注承载。
* 工程治理：沿用 SEP-CN 项目的规则、任务状态机、术语与审校流程及 Rust 工具链；项目特定约定见 `rules/00-book-project.md`。
* 许可与版权：[RIGHTS.md](RIGHTS.md)、[NOTICE](NOTICE)、[LICENSE](LICENSE)。**许可分层**：`LICENSE`（BSD-2-Clause）只覆盖代码与项目自有文本；原著转写随原著在各法域状态而定，俄译本 `ru/` 为无许可的内部校对材料，扫描件不入库——详见 `RIGHTS.md` §1 与 `NOTICE` §2。

## 当前阶段

翻译流程暂停，`zh/` 仅保留卷/章骨架与标题；全部精力投入 `en/` 原文逐页转写与原文治理（进度见 [specs/001-critical-en-base-text](specs/001-critical-en-base-text/spec.md) 与 `specs/001-critical-en-base-text/results/`）：

* 底本：8 个扫描底本＋50 个对校本共 58 本已登记哈希（`baseline/sources.json`、`baseline/alt-sources.json`）；八卷文字基准统一为初版初印（ADR-0130）。
* 逐页转写：B 组卷 VI 底本 `vol6_arlima` 扫描页 1–12 已转写（ok=5、blank=7），B 组覆盖率 12/50,252＝0.0239%（现行 58 本、页当量口径；旧 36,525 为历史口径）；A5 三页试金石（卷 I p.12、卷 III p.5、卷 VIII p.5）与卷 I 第 1 章印刷页 1–11 试点另计（H1 已完成 1923 底本溯源核订，9 条异文候选移交 D 组；H 组 H1–H6 收口完成，2026-12-23）。
* 原文治理：`baseline/transcription/vol1/pages.jsonl`（页级台账）、`layout.jsonl`（页眉、边注折行与侧别、脚注分栏与跨页续接）、`baseline/errata/`（全局勘误表：JSONL 机器源＋生成人读册，`thorndike errata`）、`baseline/witnesses/`。
* 译前对照：`ru/` 为俄语出版译本（Елена Ламанова 译，2018）的 GitBook 结构转换，覆盖原书卷 I 第 1–23 章，供翻译阶段交叉比较（`baseline/ru-paragraphs.jsonl` 1:1 段落清单；非文字基准，ADR-0146）。
* 台账格式、页面结构实测与校验命令见 [baseline/README.md](baseline/README.md)。

## 工程与验证

检查内核 `thorndike-core`（纯 Rust，无 Node.js / Python / Bun 运行时依赖）提供九项判据与 `tei`／`errata`／`fb2`／`rounds`／`summary` 子命令；三语 `SUMMARY.md` 由 `thorndike summary build` 从 `baseline/toc.json` 确定性生成、禁手改（ADR-0167）。`sep-core` 为 SEP-CN Rust 内核的完全独立副本（二进制 `sep`；六轴、termbase 引擎与 50+ 检查模块，ADR-0134）。术语／人名库为 SEP-CN `9c61660f9` 快照（`sep-cn` 剖面；ADR-0135）。开发、测试与门禁命令见 [thorndike-core/README.md](thorndike-core/README.md) 与 [sep-core/README.md](sep-core/README.md)；迁移总案与沙盘见 [specs/081-sep-cn-full-reuse-and-flow-rehearsal](specs/081-sep-cn-full-reuse-and-flow-rehearsal/spec.md)。

```sh
cargo test --locked
cargo run --locked --release -- check repo                         # CI 仓库门禁（不含底本 PDF 哈希；含 summary-build）
cargo run --locked --release -- summary build --check               # 三语 SUMMARY 与 toc.json 一致
./target/release/sep --json termbase check --kind terms --idempotent   # TBX 幂等验
./target/release/sep --json termbase render --kind terms --check       # 两登记册渲染一致
./target/release/sep --json termbase check-md --kind terms           # 装配产物验（persons 同）
cargo run --locked --release -- check all                          # 本地全量（需 _sources/ 底本与对校本在位）
```

CI 工作流：`ci.yml`（Rust 质量、测试、覆盖率分 crate、markdownlint、`sep termbase` 六项、仓库门禁）与 `codeql.yml`、`scorecard.yml`、`links.yml`、`format.yml`、`dependabot.yml`（见 `rules/05/ci-workflows.md`）。

参与方式见 [CONTRIBUTING.md](CONTRIBUTING.md)，安全报告见 [SECURITY.md](SECURITY.md)，治理与变更见 [GOVERNANCE.md](GOVERNANCE.md)、[CHANGELOG.md](CHANGELOG.md)，依赖清单见 [DEPENDENCIES.md](DEPENDENCIES.md)。

中文翻译暂停期间，尚未完成的条目仅保留标题骨架；原文转写与治理进度见上文。
