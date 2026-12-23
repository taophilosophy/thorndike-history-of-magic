# 0142. 质量债专项：Markdown 表格式与 sep-core 重复逻辑／路径适配

状态：accepted | 日期：2026-12-21 | 用户批准：2026-12-21（R11）

## 背景

安全审计与质量复核发现两笔长期质量债：

1. **Markdown 表格式债**：2026-12-21 默认 markdownlint 规则面实测 44,063 issues／120 files（313 files 扫描），主要为 MD055（28,358）、MD056（14,183）、MD060（1,020）；`en/` 硬门 9 文件 0 issue 仍通过。旧基线 717／103 已失真，且大量表格式问题位于规则/规格/ADR 文档，不适合在安全整改中机械改写（ADR-0033／ADR-0121 禁机械语义改写）。
2. **sep-core 重复逻辑与路径假设**：`rebuild_catalog.rs` 维护约 27 个字符实体的简化实现，与 `checks/catalog.rs` 从 `html4_entities.json` 加载的完整表不一致；`checks/gen_en_summary.rs`、`summary_sync.rs` 与 `catalog.rs` 复制标题/摘要逻辑；大量检查器假定 SEP-CN 单字母目录（`zh/<letter>/<slug>.md`、`en/<letter>`），本书为 `Volume_*` 卷目录，未适配门禁可能空跑或假绿。

## 决策

1. 以 `specs/082-quality-debt-remediation/` 立专项规格（状态 planned），单独排期：
   * 表格式清理先产出按目录/规则分类的清单与逐文件白名单，只允许人工或经评审的定向补丁；禁止对 `en/`、`zh/` 使用 `--fix`；`rules/05/ci-workflows.md` 如实保留基线数值，不把告警绿门当质量通过。
   * `sep-core` 重复实现先抽公共模块或在上游合入，再以本地补丁／再基线回移；无上游合入前不得另复制第三份实现。
   * 为本书布局增加明确适配层或把未适配方检查器从“有效门禁”清单中降级标注（已在 `BOOK-ADAPTATION.md` §3 与 `specs/081`），不得报告为空跑绿。
2. 本 ADR 只立项与定边界，不在安全审计批次内执行大规模文档/代码重排；执行须按 082 的验收判据与证据要求另批。

## 后果

* 质量债有单一登记与验收入口；不阻塞当前安全整改与 D-13 收口。
* 082 完成前，任何“全量 markdownlint 通过”或“sep check --all 全绿”表述均不成立；门禁仅以 CI 实际配置与本书 `thorndike check repo` 为准。
