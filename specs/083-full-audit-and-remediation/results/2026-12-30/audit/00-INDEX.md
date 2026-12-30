# 2026-12-30 全仓与三站点审计（分册索引）

原单文件 `full-repository-and-sites-audit.md` 为 368 行 / 119,425 字节，超 `thorndike check doc-size` 的 100 KB 上限（2026-12-30 审计自身的 D 类规则），故按 § 拆为三册（内容逐字保留，未改写结论）：

| 册 | 内容 | 文件 |
| --- | --- | --- |
| 一 | 执行摘要、审计基线、严重度、X 组交叉纠错、正向确认（§1–§5） | `01-summary-and-baseline.md` |
| 二 | 问题台账 L/P/C/D/S 五组（§6） | `02-findings.md` |
| 三 | 模块覆盖矩阵、修复路线图与待裁定事项、审计限制、证据索引（§7–§10） | `03-roadmap-and-evidence.md` |
| 四 | **整改状态对照**：48 项逐条（已修／并发会话处置／有意撤回／后置）与提交落点 | `04-remediation-status.md` |
| 五 | **回归防线与常见误判**：不变量→门禁→本地复跑、平台误判清单、并发写域观察点 | `05-regression-guard.md` |

配套材料：

* `../consolidated-metrics.json`：报告中全部数字的唯一底稿（逐项带测量来源）。
* `../implementation-log.md`：整改实施台账（提交 SHA、验证命令、线上验证与未完成项）。
* [`../legal-assessment.md`](../legal-assessment.md)：法律状态评估（分法域、逐卷、方法与备选方案；**评估存档，不构成发布限制**）。
* 分册正文中的 `target/audit-report/evidence/…` 为审计期本地证据包路径（未入库，含浏览器原始 JSON、门禁输出与复算脚本清单）。
