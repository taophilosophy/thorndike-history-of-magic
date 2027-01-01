# B0 第三读裁定表（固定口径 r04–r06；主会话回页图核定）

* 日期：2026-12-29；lane `V1.1`；批次 `B0`；副本 `vol1_1923_umich`；扫描页 47–57（印刷页 1–11）
* 依据：R-17（≥3 轮一致或经用户裁定后方可标 `ok`）；ADR-0159-2（第三读、逐条裁定由主会话执行）
* **用户裁定（2026-12-29）**：全部批准（状态 `approved-user-ratification`）；本表可用于标 `ok`、追加台账、生成 ALTO 与轮次草稿。
* **2027-01-01 勘误核准修订（用户 2026-12-30 Q3“B 的轻量版”授权，见 `results/2026-12-30-approved-rulings-errata-list.md`）**：经主会话回 1923 初印（及 1929 二印）原生像素高倍裁片逐条核准，原第三读有 **5 处 `ruling` 被更正**（扫描页 53 脚注条数、55 `Altægypti-`、56 `Holmes`、`Ægypter`、`Material,`），另有 2 处成立但措辞／注记补充（53 `pp. 29-51` 位置、56 脚注编号与空格）。机读 JSON 中已更新 `ruling` 并将原裁定保存在 `original_ruling`，逐条证据见本文 §3 与 `results/2027-01-01-approved-rulings-verification.md`。**未核准前的原表曾把 `fn7-2` 判为存在，该判断自 2027-01-01 起作废，任何装配不得引用 `fn7-2`。** r04–r06 原始轮次 JSON 与 `md-draft` 轮次稿保留原貌不改写（其中 `fn7-2` 等为轮次误读留痕）。
* 轮次处置：r01–r03 为固定口径前试读（页眉入块、直引号、双空格等口径漂移），已原样移存 `_sources/ocr/vol1_1923_umich/rounds-pilot-convention-drift/` 备查，不计共识；正式比较用 `rounds/` 下 r04–r06 共 33 件。2026-12-29 当时 `rounds check` 33/33 通过、`rounds compare` 共识 1/11（扫描页 50）；**2027-01-01 在当前 088 T-2 判据下复跑**：`files=33`、`valid=33`，但信封 `ok=false`（exit 1）——33 件均报 `E_ROUNDS_META`（这些 12-29 历史轮次只含 `session_id`／`model`／`image_sha256` 三个 R-17 字段，缺 `created_at`／`output_sha256`，触发“含部分 R-17 字段即强制全套”谓词）与 `W_ROUNDS_PAGE_SIZE`，且 `r04/scan_0056.json` 另报 `E_ROUNDS_FN_SPLIT`（该轮自身 `layout.footnotes` 列 7 条而 `blocks` 只有 6 个脚注块，文本亦漏 `²` 块，故 **r04–r06 三轮在 `blocks` 层均漏了脚注 ² 块**）。上述属 088 T-2（2026-12-31）与 12-29 存量数据之间的判据衔接问题，非本次台账修正引起；按不可改写原始轮次原则，33 份轮次 JSON 全部未动。
* 证据：高倍裁图存 `state/001-lane-V1.1/crops/`（临时物，不入 Git），每页落点见 JSON `evidence` 字段；2027-01-01 核准裁片见 `state/audit-2027-01-01-rulings/canonical/`（哈希与裁切参数入库登记于 `results/2027-01-01-approved-rulings-crops.json`）。

## 1 逐页裁定摘要

| 扫描页 | 印刷页 | 裁定要点（主会话第三读，含 2027-01-01 核准更正） |
| ------ | ------ | ------------------------------------------------ |
| 47 | 1 | `THIS book aims`（小型大写，非 This）；`Archi-medes`（非 meles）。 |
| 48 | 2 | 文本三轮一致；`languages=["en","de"]`（仅德文书名，无拉丁文）；`running_head.left="2"`（三轮均漏）。 |
| 49 | 3 | 文本三轮一致；`running_head.right="3"`（r6 漏）。 |
| 50 | 4 | 三轮共识（`consensus=true`）；第三读补 `running_head.left="4"`（三轮均漏，文本不变）。 |
| 51 | 5 | `infancy—for`（非 entirety）；`(p. 337)`（非 332）；`and ideal distinction` 无引号；`281-303),` 有逗号；`of\nthe Medicine-Man` 断行；脚注 4 条：fn5-1 Frazer、fn5-2 Doutté、fn5-3 `³Golden Bough…` 接 `W. I. Thomas…` 跨左→右栏、fn5-4 `⁴Chaldean Magic…`（r5 误拆 5 条并误标 ⁵）；正文上标 `exists.”³`、`Sorcery⁴`。 |
| 52 | 6 | `Huvelin`（非 Havelin）；`Mâcon`（非 Macon／Maçon）；`languages=["en","fr"]`；`running_head.left="6"`；`margin_headings.text="Divination in early China."`（去连字符；printed_lines 保留 `Divina-`）。 |
| 53 | 7 | `pp. 29-51.`（三轮均误 20-51；2027-01-01 复核两印均作 `pp. 29-51.`，位置在本页左栏 Groff 条目）；`Catho-`／`liques`（非 Catholi-）；**脚注 1 条（`fn7-1` 跨左右栏两段，第二段 `The following later…` 段首无序号；原裁“2 条 fn7-1、fn7-2”已于 2027-01-01 推翻）**；`Magie und Zauberei`（非 Magic）；`l’Égypte`；书名内 `Ægypten`／`Ægypter`（大写 `Æ` 合字，见 §3 R-04）；`running_head=I／INTRODUCTION／7`。 |
| 54 | 8 | `whom the tale is told`（whom 后无逗号）；`pp. xiii-xiv.`；`p. 233 et seq.`；`Chaldean Magic`（非 Chaldæan；2027-01-01 四倍最近邻裁片复核 `ea` 分写确认成立）；`running_head.left="8"`。 |
| 55 | 9 | **`Altægypti-`／`schen`（小写 `æ` 合字 U+00E6；原裁 `Altaegypti-` 分写 `ae` 已于 2027-01-01 推翻）**；`pp. 249-50`；`languages=["en","de"]`；`running_head.right="9"`。 |
| 56 | 10 | `therapeusis`；`Breasted`；**`Holmes`（无重音符；原裁 `Holmès` 已于 2027-01-01 推翻）**；`Egypt;`（分号）；`Lüring`；**`Ægypter`（大写 `Æ` 合字；原裁 `Aegypter` 已于 2027-01-01 推翻）**；**`Material,`（逗号，原裁句点已推翻）与 `1914.`（1923 初印句点；1929 二印作 `1914,` 逗号，`en/` 按 D-16 取重印 `1914,`）**；单空格；脚注 7 条 ¹–⁷（原书自带编号 `¹`–`⁷`，其中 `² Budge, pp. xi, 170-1.`；编号映射 `fn10-1`–`fn10-7`）；`running_head.left="10"`。 |
| 57 | 11 | `vergleichen`；`Ein Ky-`／`phirecept`；脚注编号 ¹History／²Ibid. p. 102.（Ibid. 后无逗号）／³Budge；`languages=["en","de"]`；`running_head.left="I"`（罗马数字，三轮均作 1）。续注内另核准 `ægypt.` 与 `Palæopathology`（均小写 `æ`，见 §3 R-04）。 |

## 2 说明

1. 上表裁定为**主会话第三读**结果；按 R-17 尚需用户裁定确认，确认后方可标 `ok` 并追加 `baseline/transcription/vol1/`。2026-12-29 用户已批准；2027-01-01 按用户已批 Q3“B 的轻量版”授权完成勘误清单核准与更正。
2. 扫描页 56 的脚注 ²：印本确有 `² Budge, pp. xi, 170-1.`（`²` 后有一空格，`170-1` 用短横 `-`），r04–r06 三份轮次记录的 `blocks` 均只排出 6 个脚注块、漏掉 `²` 块（r04 的 `layout.footnotes` 虽列 7 个 key 亦与自身块数不符），其后编号错位；但 **000 阶段 `en/` 原稿并不缺该注**（`en/` 本有 `[^fn10-2]: Budge, pp. xi, 170-1.`），原裁注“三轮均漏”仅对 r04–r06 轮次记录成立。原印本自带编号即为 `¹`–`⁷` 七个，不是人为“顺延”重编。
3. 机读逐条记录见 `2026-12-29-b0-third-read-adjudication.json`（含每项各轮读法、更正后 `ruling`、被更正项的 `original_ruling` 与 `correction_2027_01_01`、裁图证据）。

## 3 2027-01-01 勘误核准与共同误读记录（ADR-0149 条 6.1）

* **共同误读实例 1（R-01，`fn7-2` 伪脚注）**：r05、r06 两个独立轮次把 `fn7-1` 右栏无编号缩进续段读成 `²The following…`，r04 未拆；第三读据“2 轮有、1 轮无”误判 r04“误并”，用户 2026-12-29 据此批准。原生像素裁片（`canonical/01_R01_p53_right_1923.png`，两印同核）证明该段前无 `²`，**r04 才对**。属 ADR-0149 条 6.1 所指“角色／轮次独立仍不能排除的同源共同误读，且多数轮次误读可反向误导第三读”。处置：`fn7-2` 废止；`_sources/ocr/vol1_1923_umich/layout.jsonl` 该页 `footnotes` 只留 `fn7-1`；`en/` 与 `baseline/transcription/vol1/` 原本即为单 `fn7-1` 与缩进续段，无需改动；`r05`／`r06` 原始轮次文件保留作误读实证。
* **R-02（`Budge, pp. xi, 170-1.`）**：原裁定结论成立（确有脚注 ²、连字符 `-`、页底 7 条编号 `¹`–`⁷`），措辞已按上文 §2-2 修正；连字符后空格细节：`²` 与 `Budge` 之间印有一个词间空格。
* **R-03（`Chaldean Magic`）**：原裁定成立（`ea` 分写，非 `æ`）。
* **R-04（`Æ`／`æ` 连合字母）**：本卷斜体印字大量使用 `Æ`（U+00C6）与 `æ`（U+00E6）合字。核准结果：
  * 第 53 页（p.7）`Zauberei im Alten Ægypten` 与 `alten Ægypter`：均为 `Æ` 合字（`en/` 原误 `Ä` 已改，第三读 r04／r06 展开成 `Ae` 亦不取）。
  * 第 56 页（p.10）`alten Ægypter`：`Ægypter`（第三读原裁 `Aegypter` 已改）。
  * 第 55 页（p.9）`Altægypti-`／`schen`（`Altægyptischen`）：小写 `æ`（`en/` 原 `Altägyptischen` 与第三读原 `Altaegypti` 均已改）。
  * 第 57 页（p.11）`ægypt.` 与 `Palæopathology`：均为小写 `æ`（`en/` 原 `aegypt.` 与 `Palaeopathology` 已改）。
  * 对照反例：同书 p.8 `formulae` 确为分写 `ae`、p.8 `Chaldean` 确为分写 `ea`，均不改；`en/` 既有 `æsthetic` 不改。逐处定，不全局替换。
  * 原清单建议核对“p.71”系坐标笔误：1923 底本 p.71（扫描页 117）为第二章 Pliny 页，无此词；实际位置为本卷 p.7（扫描页 53）。
* **另核同页两印异文（R-02 连带）**：`1914` 后标点 1923 初印作 `1914.`（句点），1929 二印作 `1914,`（逗号），已按 D-16 以重印读法 `1914,` 落入 `en/` 并登记 `E-1008`（`printing_variant`）。
* 全部 7 项核准详情、裁片参数与 SHA-256 见 `results/2026-12-30-approved-rulings-errata-list.md` 与 `results/2027-01-01-approved-rulings-verification.md`。
