# 001 lane V1.1 批次日志

> 本文件由 `thorndike lane log render --lane V1.1` 从同目录 `batch-log.jsonl` 确定性生成，禁手改（ADR-0176）。

* 条目数：3
* 链尾 `entry_sha256`：`2085af9dca94162d7e6635a2d86ea5e59a2b28488c4a58252f9db071ada91a3e`
* 口径：子代理实例数、并发数、波次数不设上限；按批计数、按周结算（ADR-0176）

## 条目

### 1. 2026-12-29T02:04:00+08:00 — V1.1-B0 首轮派发 r01–r03（波 1–3，各 11 并行）

* 副本：`vol1_1923_umich`｜会话：`reconstructed:results/001-lane-V1.1/batch-B0-detail.md`｜模型：`general-purpose（OCR 角色；重建）`
* 事件：`subagent`｜角色类型：OCR1–OCR10（general-purpose 替代）｜用途：V1.1-B0 旧 11 页 rev 5 重做 r01–r03（3 波×11 页）
* 派发／完成／失败／停滞止损：33／33／0／0
* 峰值并发：11
* 授权：`standing`（ADR-0159／ADR-0176 期间性授权；V1.1 用户 2026-12-29 批准转录计划）
* 类型替代：general-purpose（宿主未暴露 OCR1–OCR10）
* 重建标记：`reconstructed=true`

来源：results/001-lane-V1.1/batch-B0-detail.md §B0.1–B0.3（2026-12-31 回填；工作日记旧叙事移存 batch-B0-detail.md）。渲染源 _sources/clean/vol1_1923_umich.pdf；页图 11 页。旧文顶部“累计调用 44 次”系 r01–r04 中间口径；全批 66 次（r01–r03 33＋r04 11＋r05–r06 22）以本 jsonl 三条记录为准。子代理边界：只许 ViewImage 读指定页图、Write 写 state/001-lane-V1.1/staging/vol1_1923_umich/rNN/scan_XXXX.json；禁读其他文件与文本层、禁命令、禁联网、禁本地 OCR／LLM、禁比较与裁定、禁写仓库文件。

### 2. 2026-12-29T04:00:00+08:00 — V1.1-B0 自动加轮 r04（第 4 波 11 并行）

* 副本：`vol1_1923_umich`｜会话：`reconstructed:results/001-lane-V1.1/batch-B0-detail.md`｜模型：`general-purpose（OCR 角色；重建）`
* 事件：`subagent`｜角色类型：OCR1–OCR10（general-purpose 替代）｜用途：三轮无共识，依 R-17 自动加轮 r04（提示增补固定转录口径）
* 派发／完成／失败／停滞止损：11／11／0／0
* 峰值并发：11
* 授权：`standing`（ADR-0159／ADR-0176 期间性授权）
* 类型替代：general-purpose（宿主未暴露 OCR1–OCR10）
* 重建标记：`reconstructed=true`

来源：batch-B0-detail.md §B0.1、§B0.3。r04 起页眉只入 layout 不入 blocks；r01–r03 口径漂移记录见 B0.3。

### 3. 2026-12-29T12:00:00+08:00 — V1.1-B0 固定口径追加轮 r05–r06（各 11，共 22 次）

* 副本：`vol1_1923_umich`｜会话：`reconstructed:results/001-lane-V1.1/batch-B0-detail.md`｜模型：`general-purpose（OCR 角色；重建）`
* 事件：`subagent`｜角色类型：OCR1–OCR10（general-purpose 替代）｜用途：2026-12-29 用户批准后追加 r05、r06（固定口径，各 11 页）
* 派发／完成／失败／停滞止损：22／22／0／0
* 峰值并发：11
* 授权：`standing`（ADR-0159／ADR-0176；用户 2026-12-29 批准）
* 类型替代：general-purpose（宿主未暴露 OCR1–OCR10）
* 重建标记：`reconstructed=true`

来源：batch-B0-detail.md §B0.5–B0.7。r01–r03 移存 rounds-pilot-convention-drift/；正式 rounds/ 为 r04–r06（33 件）；rounds check 33/33、rounds compare 11 页共识 1（扫描页 50），其余 10 页已第三读并获用户 2026-12-29 批准；产出与裁定见 2026-12-29-batch-B0-aggregate.json、2026-12-29-b0-third-read-adjudication.{md,json}。
