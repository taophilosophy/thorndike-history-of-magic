# 001 lane V1.1 批次日志（ADR-0159-3：逐批记调用数、用途与日期）

* 口径：OCR 配额不设上限，按周结算；每批记子代理调用数、角色、用途、覆盖页与结果。汇总口径见 `transcription-plan.md`。
* 周结算（2026-12-29 起）：累计调用 **44** 次（批次 B0）。

## 周结算总表

| 周起 | 批次 | 副本 | 扫描页（印刷页） | 轮次 | 调用数 | 用途 | 结果 |
| ---- | ---- | ---- | ---- | ---- | ---: | ---- | ---- |
| 2026-12-29 | V1.1-B0 | `vol1_1923_umich` | 47–57（1–11） | r01–r04 | 44 | 旧 11 页 rev 5 重做：每页 3 轮独立直读＋1 轮自动加轮 | 44/44 记录通过 `rounds check`；`rounds compare` 0/11 共识，11 页 `needs_extra_round` |

## B0 批次详情（2026-12-29）

### B0.1 派发与角色

* 渲染源：`_sources/clean/vol1_1923_umich.pdf`（sha256 `55031683b9606cba…`）；页图 1500×约 2400–2535 px、8 位灰度 PNG，落 `state/001-lane-V1.1/pages/vol1_1923_umich/`；清单 `state/001-lane-V1.1/render-manifest.json`（11 页尺寸、字节、SHA-256）。
* 子代理类型：本会话无 OCR1–OCR10 类型（试调 OCR1 返回 `Task agent OCR1 is not available`），按 ADR-0159-1 改用具备视觉输入的 `general-purpose`，提示内以 OCR1–OCR10 标角色；每波 11 个并发（≤20）。
* 波次与轮次：波 1＝r01（11 个），波 2＝r02（11 个），波 3＝r03（11 个）；三轮后 `rounds compare` 无共识，依 R-17 自动加轮，波 4＝r04（11 个，提示增补固定转录口径）。每任务单页单轮、独立上下文；`session_id` 逐条记入 `2026-12-29-batch-B0-aggregate.json`。
* 子代理边界：只许 `ViewImage` 读指定页图、`Write` 写 `state/001-lane-V1.1/staging/vol1_1923_umich/rNN/scan_XXXX.json`；禁读其他文件与文本层、禁命令、禁联网、禁本地 OCR／LLM、禁比较与裁定、禁写仓库文件。

### B0.2 汇总落盘

* 44 个单轮记录写入 `_sources/ocr/vol1_1923_umich/rounds/r01…r04/scan_0047…0057.json`（每轮 11 件）；补 `image_sha256`、`session_id`、`model`、`role_label`、`batch`、`recorded_at`。
* 机械修补 0 处（44/44 的 `block.text`、整页 `text`、`order` 不变量原样成立）。
* `thorndike rounds check _sources/ocr/vol1_1923_umich/rounds`：exit 0，`files=44`、`valid=44`、`statuses.ok=44`（输出 `state/001-lane-V1.1/rounds-check.json`）。
* `thorndike rounds compare _sources/ocr/vol1_1923_umich/rounds --out _sources/ocr/vol1_1923_umich/rounds-compare.jsonl`：exit 0，`pages=11`、`consensus_pages=0`、`records=11`。

### B0.3 比较结果（4 轮）

| 扫描页 | 印刷页 | ok 轮次 | 共识 | 结构差异 | 语言差异 | 差异计数（layout／punct／wording／language） |
| ---: | ---: | ---: | ---- | ---- | ---- | ---- |
| 47 | 1 | 4 | 否 | 否 | 否 | 1／3／5／0 |
| 48 | 2 | 4 | 否 | 是 | 是 | 4／0／52／1 |
| 49 | 3 | 4 | 否 | 是 | 是 | 3／0／56／1 |
| 50 | 4 | 4 | 否 | 是 | 否 | 4／0／43／0 |
| 51 | 5 | 4 | 否 | 是 | 是 | 8／15／112／1 |
| 52 | 6 | 4 | 否 | 是 | 是 | 2／6／86／2 |
| 53 | 7 | 4 | 否 | 是 | 否 | 2／2／93／0 |
| 54 | 8 | 4 | 否 | 是 | 否 | 3／10／75／0 |
| 55 | 9 | 4 | 否 | 是 | 否 | 3／9／131／0 |
| 56 | 10 | 4 | 否 | 是 | 否 | 16／1／132／0 |
| 57 | 11 | 4 | 否 | 是 | 是 | 1／1／64／2 |

* 全部 11 页 `uncertain_markers=false`（无 `[unclear]`／`[?]`）。
* 第 1–3 轮把页眉（running head）转成 `heading` 块，第 4 轮按固定口径改为只入 `layout`，故 48–57 出现结构差异；第 1–3 轮内部亦有直／弯引号、句末双空格、上标后空格等口径差异。此类差异属口径漂移，非原文异读。

### B0.4 待第三读／裁定的实质性异读（主会话下一批处理）

| 扫描页 | 异读候选（轮次） |
| ---: | ---- |
| 47 | `TURES`(r1)／`TURIES`(r2–r4)；`meles`(r1,r4)／`medes`(r2,r3)；`Plato's`／`Plato’s`；`¹Lectures`／`¹ Lectures` |
| 48 | `prozess`(r1–r3)／`process`(r4)；`Lea's`／`Lea’s`；`¹That`／`¹ That` |
| 49 | `Pliny's`／`Pliny’s`；`¹Some`／`¹ Some`；r3 页语言含 `la` |
| 50 | 仅页眉块与双空格口径差异（r1–r3 vs r4） |
| 51 | `337),`(r1)／`332),`(r3)；`fn5-1` 栏流 `left`／`left,right`；引号直／弯；`exists.” ³` 空格；页眉 `I`／`INTRODUCTION`／`5` 入块与否 |
| 52 | `xx, “Art and Magic.” J. Capart, Primitive Art in Egypt.`(r1)／`xx.`(r2)；`1-47;`(r1)／`1-471;`(r2)；`Macon,`／`Maçon,`；引号直／弯；r2 页语言含 `fr` |
| 53 | `Études`(r1,r3)／`Etudes`(r2)；`l’ori-`／`l’or-`／`l'ori-`；`20-31.`(r1,r3)／`20-51.`(r2)；`Ägypten, Ägypter`(r1)／`Aegypten`(r2,r3)；r2 合并 fn7-1／fn7-2 为一块；页边小标题句点 `Egypt`／`Egypt.` |
| 54 | `scarceley`(r1)／`scarcely`(r2–r4)；`whom`(r1)／`whom,`(r2–r4)；`253`(r1,r2)／`233`(r3)；`Chaldaean`(r1,r2)／`Chaldean`(r3)；引号直／弯 |
| 55 | `mids`(r1)／`mid`(r2–r4)；`249-50`(r2)／`240-50`(r3)；`309-70,`(r2)／`390-70,`(r3)；`fn9-1…5` 栏流 `full`／`left`／`right` 三说；`Sethe's`／`Sethe’s`；`Ikhnaton's`／`Ikhnaton’s` |
| 56 | 页眉块（r1 缺、r2–r4 口径不一）；`therapeusis`(r1,r3)／`therapeutics`(r2)；`Material.`／`Material,`；`1914.`／`1914,`；`Loring,`(r1,r2)／`Luring,`(r3)；`al-`／`alt-`；`ten`／`en`；`p.`／`pp.`；`4.`(r1,r2)／`xi, 170-1.`(r3)；`Egypt;`／`Egypt:`；r1、r3 缺 `fn10-6`（r2 有） |
| 57 | `den`(r1,r3)／`dem`(r2)；`310-11,`／`310-11.`；`phirecept`(r1,r3)／`phiercept`(r2)；`Palæopathology`(r1,r3)／`Palaeopathology`(r2)；`vergleichen`(r1,r2)／`verglichen`(r3)；页眉 `1`／`11` 入块与否；r1 页语言含 `la` |

### B0.5 状态与下一步

* 状态：2026-12-29 用户批准 `transcription-plan.md` §6 三项后，续派 r05、r06（固定口径，各 11 个，共 22 次调用）；r01–r03 原样移存 `rounds-pilot-convention-drift/`，正式比较 `rounds/` 下 r04–r06（33 件）。
* 机检：`rounds check` 33/33 通过；`rounds compare` 共识 1/11（扫描页 50），其余 10 页 `needs_extra_round`。
* 第三读：主会话已完成逐页回页图核定，产出 `2026-12-29-b0-third-read-adjudication.md/.json`，状态 `pending-user-ratification`；含 2 处三轮共同漏读与 9 页页眉补正（见 B0.6）。
* 下一步：待用户裁定确认 → 追加 `pages.jsonl`／`layout.jsonl`（不覆盖旧 11 行）→ 生成逐轮 ALTO 4.4 与轮次 Markdown 草稿并过 `en` 剖面 lint → 滚动下一批。
* 证据：`2026-12-29-batch-B0-aggregate.json`、`2026-12-29-b0-third-read-adjudication.{md,json}`、`state/001-lane-V1.1/{rounds-check-v2.json,rounds-compare-v2.json,aggregate-report-v2.json,diff-report-r456.txt,render-manifest.json}`（后五件为临时物，不入 Git）。

### B0.6 固定口径追加轮（r05–r06）与第三读

* 派发：r05、r06 各 11 个单轮任务（共 22 次调用），提示与 r04 同一固定口径；每任务单页单轮、独立上下文；`session_id` 见汇总 JSON。
* 口径漂移存档：r01–r03（33 件，页眉入块、直引号、双空格等）移存 `_sources/ocr/vol1_1923_umich/rounds-pilot-convention-drift/`（附 README 说明），正式 `rounds/` 仅 r04–r06；记录未改写。
* 比较：`rounds check` 33/33；`rounds compare` `pages=11`、`consensus_pages=1`（扫描页 50）、`needs_extra_round=10`（扫描页 47、48、49、51、52、53、54、55、56、57）；无 `[unclear]`／`[?]`。
* 第三读：主会话自 `_sources/clean/vol1_1923_umich.pdf` 高倍裁图（`state/001-lane-V1.1/crops/`）逐项核定；三轮共同漏读 2 处：扫描页 53 `pp. 29-51.`（三轮均 20-51）、扫描页 56 脚注 `²Budge, pp. xi, 170-1.`（三轮均漏，其后编号顺延为 ³–⁷）；页眉补正 9 页：48 左 2、49 右 3、50 左 4、52 左 6、53 I／INTRODUCTION／7、54 左 8、55 右 9、56 左 10、57 左 I（罗马数字）。
* 其余裁定：扫描页 51 采 r4／r6 的 4 条脚注结构与 `infancy`／`337`／`ideal` 无引号，采 r6 的 `281-303),` 与断行；扫描页 52 采 `Huvelin`、`Mâcon`；53 采 `Catho-`、2 条脚注、`Magie`、`l’Égypte`；54 采 `whom` 无逗号、`xiii-xiv.`、`233`、`Chaldean`；55 采 `Altaegypti-`、`249-50`；56 采 `therapeusis`、`Breasted`、`Holmès`、`Egypt;`、`Lüring`、`Aegypter`、`Material.`、`1914.`、单空格；57 采 `vergleichen`、`phirecept`、`²Ibid. p. 102.`；语言集 48／55／57 采 `["en","de"]`、52 采 `["en","fr"]`。
* 裁定状态：`pending-user-ratification`（R-17：经用户裁定后方可标 `ok`）；裁定前不写 `baseline/transcription/vol1/`、不写 `en/`。

## OCR 页数统计（截至 2026-12-29 02:04）

| 口径 | 页数／记录数 | 分母 | 占比 | 说明 |
| ---- | ---: | ---: | ---: | ---- |
| 本批 B0 去重页数 | **11** | — | — | `vol1_1923_umich` 扫描页 47–57＝印刷页 1–11 |
| 本批 B0 单轮记录 | **66** | — | — | 11 页 × 6 轮（试读 r01–r03 33 件＋正式 r04–r06 33 件），全部 `ok` |
| 正式口径单轮记录 | **33** | — | — | r04–r06，`rounds/` |
| 本批 B0 共识页 | **1** | 11 | 9.1% | 扫描页 50；其余 10 页已第三读，待用户裁定 |
| V1.1 lane 覆盖页 | 11 | 4,416（5 副本） | 0.249% | 页读 66／13,248＝0.498%（正式口径 33／13,248＝0.249%） |
| 卷 I 覆盖页 | 11 | 8,862（10 副本） | 0.124% | 页读 26,586 |
| 全书 B 组有 OCR 记录页 | **23** | 50,252 页当量（页图 49,859） | 0.0458%（页图 0.0461%） | 旧流程 `vol6_arlima` 12 页＋本批 11 页 |
| 全书 B 组累计单轮记录 | **78** | 150,756 页读目标 | 0.052% | 旧流程 12 条＋本批 66 条 |
| rev 5 合规（≥3 轮共识标 `ok`）页 | **1** | 50,252 | 0.0020% | 仅扫描页 50 机检共识；其余待裁定 |

* 注：`baseline/transcription/vol1/` 既有 11 行（旧 000 试点）与 A5 三页试金石（卷 I p.12、卷 III p.5、卷 VIII p.5）另计，不计入上表 B 组新增覆盖；旧 11 行正由本批 B0 重做，不得改写。

### B0.7 用户批准（2026-12-29）

* 用户 2026-12-29 批准四项建议；其中本批 B0 第三读裁定**全部批准**（`2026-12-29-b0-third-read-adjudication.json` 状态 → `approved-user-ratification`）。
* 下一批执行事项：本批 11 页标 `ok`（scan 50 已机检共识、其余 10 页经用户批准）；按不覆盖旧 11 行原则落 `baseline/transcription/vol1/` 台账；生成 ALTO 4.4 与轮次 Markdown 草稿并过 en 剖面 lint；再滚下一批 B1（建议底本 `vol1_1923_umich` 扫描页 58–72），并与 V1.2 6 任务链路试金石并行。
* **用户裁定（2026-12-29，B0 台账归并）**：B0 获批结果留 `_sources/ocr/vol1_1923_umich/`（`pages.jsonl`／`layout.jsonl`／`alto/`／`rounds/`）与 `results/001-lane-V1.1/`；**不动 `baseline/transcription/vol1/` 旧 11 行与 `en/…/01_Introduction.md`**（000 试点，E0 待执行），留 E0 启动时按 B0 获批读法归并替换，并一并修 `fn11-cont` 键、p.7 脚注集合与 p.10／11 续接（干测曾被 `check transcription` 拦 3 类错）；本批 B0 以 lane 级证据收口。
