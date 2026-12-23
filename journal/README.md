# journal 目录

本目录存放本书各章的**事件日志**（NDJSON），与 `tasks/` 同构。规则依据：`rules/00-book-project.md` §5、`rules/04-translation-workflow.md`；任务状态记录见 `tasks/README.md`。

## 存储约定

* 一卷一目录、一章一文件：`journal/vol<NN>/<章文件名去 .md>.ndjson`（例：`journal/vol01/01_Introduction.ndjson`），与 `tasks/vol<NN>/<章文件名去 .md>.json` 一一对应。
* 目录名 `vol01`…`vol08` 与 `tasks/` 的卷目录同名；章文件名与 `en/`、`zh/` 镜像文件同名去扩展名。
* 文件为 UTF-8、LF 换行、每行一个 JSON 对象；只追加（append-only），不删行、不改写既有行、不重排。
* 事件日志入库（git 分发）；新增条目按小步提交，提交信息中文一行。
* 当前无 `thorndike journal` 命令；文件由人工或会话受控追加，工具化另立任务。
* 与继承规则的差异：`rules/01-repository-structure.md` 仍写 `journal/<letter>/<slug>.ndjson`（SEP-CN 词条式）；本书卷／章式路径由 2026-12-18 文档修复批次确定，继承规则文本待后续 ADR 同步。

## 记录 schema（最小字段）

| 字段 | 类型 | 必填 | 说明 |
| ---- | ---- | ---- | ---- |
| `at` | string | 是 | ISO 8601 时间（含时区，如 `2026-12-18T01:40:00+08:00`） |
| `actor` | string | 是 | 执行者标识（如 `session`、`ykla`） |
| `event` | string | 是 | 事件类型；首用新类型须先在本 README 登记 |
| `slug` | string | 是 | 任务标识，与 `tasks/` 的 `slug` 同值（如 `vol01/01_Introduction`） |
| `evidence` | string | 否 | 证据位置（文件、提交、检查输出） |
| `note` | string | 否 | 事件摘要，不得包含未留痕的裁定 |

* **不得写状态**：journal 条目不设 `state`／`status` 字段，也不得声称推进状态；状态的呈现在 `tasks/<卷>/<章>.json` 的 `state` 与 `steps`（承 ADR-0068 的“日志为事实、状态为视图”；本书任务记录见 `rules/00-book-project.md` §5.2）。
* 事件类型登记：`task-opened`（任务档案建立）、`evidence-added`（证据补入）、`blocker-raised`／`blocker-cleared`（阻塞登记与解除）、`decision-recorded`（用户裁定或 ADR 记录）、`rework-registered`（返工登记）、`correction`（更正既有记录，须在 `note` 引用原条目时间）。未登记类型不得使用。

## 与 `tasks/`、`execution-log.md` 的分工

* `tasks/`：当前状态与步骤快照（`state`／`steps`／`blockers`），每次推进重写受控字段。
* `journal/`：逐章事件流，只追加；用于回放“何时、何人、以何证据做了什么”，不承载状态。
* `specs/<NNN>/execution-log.md`：规格级执行叙事与门禁记录；跨章、跨工具的批次结论写在那里。

## 示例

```json
{"at":"2026-12-18T01:40:00+08:00","actor":"session","event":"task-opened","slug":"vol01/01_Introduction","evidence":"tasks/vol01/01_Introduction.json","note":"任务档案初建；翻译暂停，未进入状态推进"}
```

## 当前状态

* `journal/` 尚无事件文件；不回填历史事件。事件从首次实际推进（翻译恢复后）开始追加。
* 空目录由本 README 保留；`journal/vol<NN>/` 在首次写入时创建。
