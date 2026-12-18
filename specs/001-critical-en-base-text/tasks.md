# 001 任务勾选摘要（`tasks.md`）

* 正本：`ren-wu-shu-001.md`；验收：`spec.md` §0.5；顺序：`plan.md`
* 状态词见任务书 §0.1。**A1–A4 已完成（A4 于 2026-12-18 补遗执行）；阶段 1 的 3 页试金石已完成（2026-12-18）；B 组获用户 2026-12-18 继续授权，进行中（卷 VI 首批）；G1 已由 000 复核（ADR-0127）另行完成。**

## A 组 立项、基准与 Lean 证明

| 任务 | 状态 | 验收要点 | 证据 |
| ---- | ---- | -------- | ---- |
| A1 任务书与四件套 | 完成 | 任务书＋spec/plan/tasks/execution-log 齐备 | `specs/001-critical-en-base-text/` |
| A2 Lean 4 形式化证明 | 完成 | Lean 4.37.0 编译 exit 0、无 `sorryAx`、无 Mathlib | `bin/lean/Thorndike001.lean`、`results/lean-check.txt` |
| A3 立项包机检 | 完成（2026-12-18 复核）；历史 `.workbuddy` E_JUNK 已由 ADR-0127 修复，`check repo` 复测 `ok` | doc-size 通过；新增 md markdownlint 0 error；新增文件不产生 repo 错误 | `results/a3-checks.txt`（历史红记录）、`execution-log.md` 2026-12-18 条 |
| A4 副本基线登记 | 完成（2026-12-18 补遗） | 43 行无缺无重、哈希对账 0 差 | `results/copy-registry.json`、`results/2026-12-18-a4-check.txt` |
| A5 三页试金石 | 完成（2026-12-18） | 卷 I p.12、卷 III p.5、卷 VIII p.5 直读转写；台账、版式与 lint 通过 | `results/2026-12-18-trial-stones.md`；中间产物 `_sources/critical/ocr/<copy_id>/` |

## B 组 逐副本全页转写（进行中）

| 任务 | 状态 | 范围 |
| ---- | ---- | ---- |
| B1–B8 | 进行中（2026-12-18 起；卷 VI 底本扫描页 1–12 完成，页 13 起与其余副本待推） | 卷 I–VIII 全部有效副本（共 43 本）逐页会话直读转写；每卷本数 7/8/4/4/4/6/6/4 |

## C 组 页级对齐与版本比较（待批准）

| 任务 | 状态 | 范围 |
| ---- | ---- | ---- |
| C1–C8 | 待执行 | 卷 I–VIII 每页读数矩阵与差异分类，未分类差异 0 |

## D 组 异文逐条裁定（待批准）

| 任务 | 状态 | 范围 |
| ---- | ---- | ---- |
| D1–D8 | 待执行 | 卷 I–VIII 逐条裁定，`verdict`／证据入记录 |
| D9 勘误登记 | 待执行 | 原书疑点入 `baseline/errata/` |
| D10 升级用户裁定 | 待执行 | `unresolved` 逐条清单交用户 |

## E 组 `en/` 正本装配（待批准）

| 任务 | 状态 | 范围 |
| ---- | ---- | ---- |
| E1–E8 | 待执行 | 卷 I–VIII `en/` 正本与台账装配 |
| E9 门禁 | 待执行 | markdownlint 只读全绿、`thorndike check repo` 相关门禁全绿 |

## F 组 验收与独立复算（待批准）

| 任务 | 状态 | 验收要点 |
| ---- | ---- | -------- |
| F1 覆盖复算 | 待执行 | 43 本页覆盖与异常页独立重算一致 |
| F2 差异闭合复算 | 待执行 | 原始差异＝已分类；裁定覆盖 100%；未裁定 0 或已批准留档 |
| F3 门禁复跑 | 待执行 | markdownlint、`check repo`、Lean 重编译通过 |
| F4 边界核验 | 待执行 | `zh/` 无改动；PDF 未入库；排除项未混入 |
| F5 收口报告 | 待执行 | `results/001-final-report.md` 归档 |

## G 组 登记维护（G1 已随 000 复核执行；G2 另行批准）

| 任务 | 状态 | 验收要点 | 证据 |
| ---- | ---- | -------- | ---- |
| G1 `sources.json` 元数据校正 | 已执行（2026-12-17，随 000 复核／ADR-0127；提交 `7d9f52b`） | 卷 II 核验状态、卷 III–V 印次注记如实；`check sources` 43 本口径通过 | `baseline/sources.json`、`baseline/alt-sources.json`、`_sources/audit/baseline_verification-2026-12-16.md` |
| G2 版次证据留档 | 部分完成：`baseline/README.md` 与 000 复核报告已引用；001 最终报告（F5）未建 | 核验/抽校结论接入报告引用 | `_sources/audit/baseline_verification-2026-12-16.md`、`baseline/README.md`、`specs/000-book-project-bootstrap/results/2026-12-17-full-review.md` §3 |

## 计数口径

* 有效扫描本：8（底本）＋35（`alt`）＝**43**；任务书与 `spec.md` 同口径。
* 排除：ABBYY 5 个、calibre 电子书、`witnesses/` 文本与 OCR。
* 轮次：A1–A4 已完成（A4 为 2026-12-18 补遗）；B 组待批准后按卷八批执行；C/D/E 各卷各批；F/G 收口批（其中 G1 已随 000 复核完成）。
