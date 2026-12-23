# 任务目录

本目录存放本书各章（或前置页）的**任务状态记录**（JSON）。流程规则见 `rules/04-translation-workflow.md` 与 `rules/00-book-project.md` §5；本 README 只定义记录格式与操作约定。

## 存储约定

* 一章一文件：`tasks/vol<NN>/<章文件名去 .md>.json`（例：`tasks/vol01/01_Introduction.json`）。
* 任务标识 `slug` 采用 `vol01/01_Introduction` 形式（`rules/00-book-project.md` §5.1）。
* 记录入库（git 分发），与 `baseline/sources.json`、`baseline/transcription/` 的版本钉互为凭证。
* 当前无 `thorndike task` 命令；任务 JSON 由人工或会话受控编写，字段变更须留痕并记入 `execution-log.md`（工具化另立任务，见 `specs/060-six-axis-quality-gates/tasks.md`）。
* `journal/` 存章级事件日志（`journal/vol<NN>/<章文件名>.ndjson`，与 `tasks/` 同构）；只追加事件、不写状态，格式与纪律见 `journal/README.md`。

## 记录 schema

| 字段 | 类型 | 说明 |
| ---- | ---- | ---- |
| `slug` | string | 任务标识，同文件名去 `.json`，如 `vol01/01_Introduction` |
| `kind` | string | `retranslate`（本书章译） |
| `zh_doc` | string | 中文文档路径，如 `zh/Volume_I_.../01_Introduction.md` |
| `en_doc` | string | 英文转写路径，与 `zh_doc` 镜像 |
| `state` | string | 状态机当前节点（见下） |
| `steps` | array | 每步一条：`step` / `status` / `actor` / `at`（ISO 8601 时间）/ `evidence`（凭证位置与摘要） |
| `blockers` | array | 阻塞说明；blocked 标志独立于 state |
| `created_at` | string | 任务创建时间（ISO 8601 UTC） |
| `versioned` | bool | 是否已登记版本钉 |
| `version_pin` | object | 底本版本钉：`edition`、`sha256`、`printed_pages`、`source_json` |
| `direction` | string | 方向声明首条（意图复述、目标／非目标、验收判据；`rules/08-intent-first.md` §1） |

## 状态机（`rules/00-book-project.md` §5.2）

```text
pending → cleared → ex-04_checked → tr-02_checked → tr-03_checked → tr-04_checked
→ rv-01_checked → rv-02_checked → rv-03_checked → rv-04_checked → rv-05_checked
→ rv-06_checked → rv-07_checked → rv-08_checked → rv-09_checked
→ sg-01_checked → sg-02_checked → sg-03_checked → done
```

* **禁止跳步**；每步在 `steps` 登记 `actor`、`at`、`evidence`。
* 六轴 `rv-03`–`rv-08` 判据见 `specs/060-six-axis-quality-gates/checklists/q1-cite.md` … `q6-punct.md`。
* `sg-03` 终审仅用户显式指定会话执行；未指定时任务停 `sg-02_checked`（ADR-0054）。
* 当前中文翻译暂停（用户 2026-12-16 裁定）：`zh/` 仅骨架，任务不得推进过 `cleared` 至翻译节点；已建任务是档案初建，不表示开工。

## 当前任务

| 文件 | 状态 | 说明 |
| ---- | ---- | ---- |
| `tasks/vol01/01_Introduction.json` | `pending` | 卷一第 1 章档案；翻译暂停中，未进入状态推进 |
