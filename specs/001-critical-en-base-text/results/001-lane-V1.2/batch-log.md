# 001 lane V1.2 批次日志

> 本文件由 `thorndike lane log render --lane V1.2` 从同目录 `batch-log.jsonl` 确定性生成，禁手改（ADR-0176）。

* 条目数：2
* 链尾 `entry_sha256`：`c71458e84a001785d161d533270a06c1b4c926baaefad7997cbb3ed0a801a69b`
* 口径：子代理实例数、并发数、波次数不设上限；按批计数、按周结算（ADR-0176）

## 条目

### 1. 2026-12-29T02:00:00+08:00 — V1.2 批 A 旧批（2026-12-29）— 2026-12-30 按 spec.md §7-4 作废

* 副本：`vol1_1929_dli`｜会话：`reconstructed:results/2026-12-30-v12-batch-a-void-and-redo.md`｜模型：`OCR subagent（类型未登记；重建）`
* 事件：`subagent`｜角色类型：OCR（旧批，类型未登记）｜用途：V1.2 批 A 试金石与首轮（scan 60–66 旧流程）
* 派发／完成／失败／停滞止损：30／30／0／0
* 峰值并发：—
* 授权：`standing`（据实回填；旧批后由 spec.md §7-4 作废）
* 重建标记：`reconstructed=true`

来源：results/2026-12-30-001-full-audit.md 与 results/2026-12-30-v12-batch-a-void-and-redo.md。作废理由三条：30 份 staging 记录零 R-17 元数据；p.16→p.17 跨页续注结构被破坏（as-／cribed 拆为 footnote／body）；比较器假共识（已于 2026-12-30 修）。旧批另留 22 份 rounds 记录与第三读旧稿；本记录仅记账，不恢复旧批数据。

### 2. 2026-12-30T12:00:00+08:00 — V1.2 批 A 作废重做（2026-12-30）：7 页×3 轮＝21 次调用

* 副本：`vol1_1929_dli`｜会话：`reconstructed:results/2026-12-30-v12-batch-a-void-and-redo.md`｜模型：`OCR1／OCR2／OCR3（三个不同子代理；重建）`
* 事件：`subagent`｜角色类型：OCR1／OCR2／OCR3｜用途：scan 60–66 三轮独立盲读，每轮 7 页；产出 21 份 R-17 全字段记录
* 派发／完成／失败／停滞止损：21／21／0／0
* 峰值并发：3
* 授权：`standing`（ADR-0159／ADR-0176 期间性授权；用户 2026-12-30 Q2 选项 A 批准重做）
* 重建标记：`reconstructed=true`

来源：results/2026-12-30-v12-batch-a-void-and-redo.md §2、§5。三轮均产出 7 页无一失败；rounds check 21/21、rounds compare 7/7 全页共识；七项高倍裁定（Mitteil.／Ilehn／p. 296／Ibid, p. 158.／Assyr.-Babyl.／kamkal／what is Semitic.）落 2026-12-30-v12-batch-a-void-and-redo.md。
