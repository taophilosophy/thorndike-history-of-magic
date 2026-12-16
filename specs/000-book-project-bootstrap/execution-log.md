# 执行记录：000-book-project-bootstrap

**日期**：2026-12-16｜**状态**：阶段一完成，第 1 卷第 1 章转写进行中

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
