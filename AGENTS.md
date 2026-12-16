# AGENTS.md

本仓库是林恩·桑代克《A History of Magic and Experimental Science》（八卷）的简体中文翻译项目：GitBook 结构，`en/` 为英文原文忠实转写，`zh/` 为中文译本。本文件是 AI 代理入口指针；规则正文以 `rules/` 为准。

## 规范层级（冲突时上位覆盖下位）

1. **项目宪法** `.specify/memory/constitution.md`
2. **项目特定规则** `rules/00-book-project.md`：与继承规则冲突时以本文件为准
3. **继承规则** `rules/`：复用自 SEP-CN 的规则与 ADR；未被 `rules/00-book-project.md` 覆盖者继续适用
4. **工程规格** `specs/<NNN>-*/`
5. **访客文档** `README.md`、`RIGHTS.md`

## 按任务类型的必读

| 要做什么 | 先读 |
| ---- | ---- |
| 任何任务开始 | `rules/00-book-project.md`、`rules/08-intent-first.md` |
| 转写底本 | `rules/00-book-project.md` §2；`baseline/sources.json`；`specs/000-book-project-bootstrap/spec.md` |
| 翻译、校对章节 | `rules/04-translation-workflow.md`、`rules/02-style.md`、`rules/03-terminology.md`、`rules/07-academic-norms.md` |
| 改目录、标题、结构 | `rules/00-book-project.md` §3；`rules/01-repository-structure.md`；`zh/SUMMARY.md` |
| 改 Rust 工具链 | `rules/05/rust-engineering.md`；`specs/070-full-rust-migration/ren-wu-shu-rust-engineering.md` |
| 引入新手段、新工具 | `rules/08-intent-first.md` §10（试金石与留痕） |
| 提交、治理、ADR | `rules/06-governance.md`、`rules/adr/` |

## 硬约束速览

| 约束 | 要点 | 权威 |
| ---- | ---- | ---- |
| SEP-CN 只读 | 不得修改 `C:\Users\ykla\Documents\SEP-CN` 内任何文件；只读或复制到本仓库。 | 用户 2026-12-16 |
| 零信任 | 不信任既有 OCR 或他人转录；不以 PG、IA/DLI 文本、既有译文作底稿。必须由当前模型直接读取扫描页图逐页转写。PG 文本仅作辅助见证本，差异登记 `baseline/witnesses/`。 | 用户 2026-12-16；`rules/00-book-project.md` §2 |
| 底本图像 | 八卷 PDF 登记 `baseline/sources.json`；文件存 `_sources/`（gitignore，不入库）。 | `rules/00-book-project.md` §2 |
| 页码 | `en/` 在原书页界处内联 `<!-- p.N -->`；`zh/` 在对应位置用脚注 `[^pgN]`，脚注文本为“原书第 N 页。”；不标译文页码。 | 用户 2026-12-16；`rules/00-book-project.md` §4 |
| 目录结构 | GitBook；`zh/SUMMARY.md` 唯一目录源；一册一个文件夹，文件夹名为英语卷名；章文件 `NN_English_Title.md`；`en/` 与 `zh/` 路径逐字镜像。 | 用户 2026-12-16；`rules/00-book-project.md` §3 |
| 体例 | 沿用 SEP-CN `rules/02`：中文弯引号，禁止直角引号；中英文间半角空格；译者注入文末 `## 译者注释` 节（有需才设）。 | `rules/02-style.md` |
| 术语 | 先登记后使用；登记册 `zh/shu-yu-biao.md`、`zh/ren-ming-biao.md`。 | `rules/03-terminology.md` |
| 流程 | 任务按状态机推进，禁止跳步；每步留 `evidence`，任务记录在 `tasks/`。 | `rules/04-translation-workflow.md` |
| Rust | 禁止 `unsafe`；crate 级 `#![forbid(unsafe_code)]`；能并发的并发。 | `rules/05/rust-engineering.md`；用户全局要求 |
| 提交 | 小步提交，中文一行信息，只提交相关文件；不提交 `_sources/`、`state/`、临时物。 | `rules/06-governance.md` |

## 当前阶段

* 八卷扫描底本已获取并登记哈希。
* GitBook 骨架与继承规则库已建立。
* 当前工作：第 1 卷（1929 年第二版修订重印本）前置页与第 1 章逐页转写。
