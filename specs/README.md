# 规格索引

本目录存放本书工程的规格（`specs/<NNN>-<slug>/`）。规格管方向、需求、标准基线与验收定义；任务正文、计划、判据表与证据存同目录相应文件。规则冲突时以 `rules/00-book-project.md` 与 `rules/` 为准（见 `rules/README.md` 规范层级）。

## 当前规格（2026-12-19）

* **000** — [000-book-project-bootstrap](000-book-project-bootstrap/spec.md)：书籍翻译工程立项与启动（SEP-CN 复用、出版本登记、目录骨架、规则继承、首批转写）。状态：执行中（翻译暂停；原文转写与原文治理阶段）。
* **001** — [001-critical-en-base-text](001-critical-en-base-text/spec.md)：多版本直读转写、逐段校勘与 `en/` 学术底本建立（rev 2）。状态：B 组进行中；A7、C–F 待批准（不执行任务）。
* **060** — [060-six-axis-quality-gates](060-six-axis-quality-gates/spec.md)：六轴独立质量工序（引文、逻辑、语法、语域、计量、标点）判据与试金石制度（本书版）。状态：判据与制度就位；工具待移植；执行待中译恢复。

## 容器 schema（`rules/layout.json` 的 `specs_container`）

* 目录名：`<NNN>-<slug>`（三位编号＋连字符＋小写英文 slug）。
* 必需文件：`spec.md`。
* 常用子目录与文件：`plan.md`、`tasks.md`、`execution-log.md`（只追加）、`results/`（证据与报告）、`bin/`（一次性脚本或形式化证明）、`checklists/`（判据表）。
* 禁止：`tmp/`、`__pycache__/`、`node_modules/`、`.ipynb_checkpoints/`；根目录不放散落 JSON 结果（`root_json_policy: deny`）。

## 编号与新建规则

* **编号避让**：继承规则引用 SEP-CN 原项目规格 `specs/001`–`specs/080`；本书已占 `000`、`001`（`001-critical-en-base-text`）与 `060`（沿用 SEP-CN 号以使 `rules/04` 的判据引用可解析）。新建规格编号宜用 ≥081，或经 ADR 另定；不得再用 061–080，以免与继承规则中的链接混淆（`rules/00-book-project.md` §8.4）。
* **新建规格**：先写方向声明（意图复述、目标／非目标、验收判据、作废条件、约束与代价、适用规范基线），再建目录与 `spec.md`；模板见 `.specify/templates/`。涉及新手段／新工具时按 `rules/08-intent-first.md` §10 列试金石。
* **修订**：规格的实质修订（目标、范围、验收、标准基线）须记录版本与理由；执行证据只追加写入 `results/` 与 `execution-log.md`，不改写历史。
* **证据与提交**：命令、输出摘要、哈希与复核记录放 `results/`；只提交跟踪文件，不提交 `_sources/`、`state/`、临时物。

## 相关

* 规则与规范层级：`rules/README.md`、`rules/00-book-project.md`
* 标准登记唯一事实源：`rules/standards.json`
* ADR：`rules/adr/README.md`
* 评估记录：`000-book-project-bootstrap/results/2026-12-19-sep-cn-reuse-and-rules-revision.md`
