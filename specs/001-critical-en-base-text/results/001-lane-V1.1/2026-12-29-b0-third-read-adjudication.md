# B0 第三读裁定表（固定口径 r04–r06；主会话回页图核定）

* 日期：2026-12-29；lane `V1.1`；批次 `B0`；副本 `vol1_1923_umich`；扫描页 47–57（印刷页 1–11）
* 依据：R-17（≥3 轮一致或经用户裁定后方可标 `ok`）；ADR-0159-2（第三读、逐条裁定由主会话执行）
* **用户裁定（2026-12-29）**：全部批准（状态 `approved-user-ratification`）；本表可用于标 `ok`、追加台账、生成 ALTO 与轮次草稿。
* 轮次处置：r01–r03 为固定口径前试读（页眉入块、直引号、双空格等口径漂移），已原样移存 `_sources/ocr/vol1_1923_umich/rounds-pilot-convention-drift/` 备查，不计共识；正式比较用 `rounds/` 下 r04–r06 共 33 件（`rounds check` 33/33 通过；`rounds compare` 共识 1/11＝扫描页 50）。
* 证据：高倍裁图存 `state/001-lane-V1.1/crops/`（临时物，不入 Git），每页落点见 JSON `evidence` 字段。

## 1 逐页裁定摘要

| 扫描页 | 印刷页 | 裁定要点（主会话第三读） |
| ---: | ---: | ---- |
| 47 | 1 | `THIS book aims`（小型大写，非 This）；`Archi-medes`（非 meles）。 |
| 48 | 2 | 文本三轮一致；`languages=["en","de"]`（仅德文书名，无拉丁文）；`running_head.left="2"`（三轮均漏）。 |
| 49 | 3 | 文本三轮一致；`running_head.right="3"`（r6 漏）。 |
| 50 | 4 | 三轮共识（`consensus=true`）；第三读补 `running_head.left="4"`（三轮均漏，文本不变）。 |
| 51 | 5 | `infancy—for`（非 entirety）；`(p. 337)`（非 332）；`and ideal distinction` 无引号；`281-303),` 有逗号；`of\nthe Medicine-Man` 断行；脚注 4 条：fn5-1 Frazer、fn5-2 Doutté、fn5-3 `³Golden Bough…` 接 `W. I. Thomas…` 跨左→右栏、fn5-4 `⁴Chaldean Magic…`（r5 误拆 5 条并误标 ⁵）；正文上标 `exists.”³`、`Sorcery⁴`。 |
| 52 | 6 | `Huvelin`（非 Havelin）；`Mâcon`（非 Macon／Maçon）；`languages=["en","fr"]`；`running_head.left="6"`；`margin_headings.text="Divination in early China."`（去连字符；printed_lines 保留 `Divina-`）。 |
| 53 | 7 | `pp. 29-51.`（三轮均误 20-51）；`Catho-`／`liques`（非 Catholi-）；脚注 2 条（fn7-1、fn7-2 存在，r4 误并）；`Magie und Zauberei`（非 Magic）；`l’Égypte`；`running_head=I／INTRODUCTION／7`。 |
| 54 | 8 | `whom the tale is told`（whom 后无逗号）；`pp. xiii-xiv.`；`p. 233 et seq.`；`Chaldean Magic`（非 Chaldæan）；`running_head.left="8"`。 |
| 55 | 9 | `Die Altaegypti-schen Pyramidentexte`（非 Aeltägyp-／Altägypti-）；`pp. 249-50`；`languages=["en","de"]`；`running_head.right="9"`。 |
| 56 | 10 | `therapeusis`；`Breasted`；`Holmès`；`Egypt; the Hieratic Material.`（分号）；`Lüring`；`Aegypter`；`Material.`、`1914.` 句点；单空格（r4 有 8 处双空格不合固定口径）；脚注 7 条 ¹–⁷，补 `²Budge, pp. xi, 170-1.`（三轮均漏，其后编号顺延为 ³–⁷）；`running_head.left="10"`。 |
| 57 | 11 | `vergleichen`；`Ein Ky-`／`phirecept`；脚注编号 ¹History／²Ibid. p. 102.（Ibid. 后无逗号）／³Budge；`languages=["en","de"]`；`running_head.left="I"`（罗马数字，三轮均作 1）。 |

## 2 说明

1. 上表裁定为**主会话第三读**结果；按 R-17 尚需用户裁定确认，确认后方可标 `ok` 并追加 `baseline/transcription/vol1/`。
2. 扫描页 56 的脚注 ² 为三轮共同漏读，属第三读新增更正；其余多数为三轮间择一或口径归并。
3. 机读逐条记录见 `2026-12-29-b0-third-read-adjudication.json`（含每项各轮读法、裁定、裁图证据）。
