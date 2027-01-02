# 2027-01-02 E0 既有 000 阶段试点页归并复核（卷 I 印刷页 1–11）

* **任务**：001-E0（既有 000 阶段试点页归并，补遗 2026-12-20；D-12 已批准）
* **状态**：**复核完成，待用户批准处置**（本报告不改 `en/`、不改 `baseline/transcription/vol1/` 台账）
* **对象**：`en/Volume_I_The_First_Thirteen_Centuries_of_Our_Era/01_Introduction.md`（115 行）与 `baseline/transcription/vol1/{pages,layout}.jsonl`（各 11 行；扫描页 47–57 ↔ 印刷页 1–11）
* **底本**：`_sources/clean/vol1_1923_umich.pdf`（原始正本 SHA-256 `c67286b4…d477`；活动渲染正本以 `_sources/clean/manifest.json` 为准）；对校 1929 二印 `vol1_1929_dli`
* **依据链**：H1 溯源核订（`results/2026-12-21-vol1-p1-11-1923-provenance-review.md`）→ D1 九条裁定（`results/2026-12-23-d1-vol1-ch1-adjudication.md`，落地 `1c9a34d`）→ 2027-01-01 已批勘误核准（`results/2027-01-01-approved-rulings-verification.md`，落地 `5339deb`）
* **边界**：本轮只做复核与勘误一致性修补；**未改 `en/` 与两份台账**；`baseline/errata/shards/errata-vol01.jsonl` 仅更正 `E-0010` 的 1929 读法（见 §4）

## 1 复核方法

1. **结构机检**：解析 `en/` 的 11 个页锚、36 个脚注引用与定义、14 条加粗边注；与 `pages.jsonl`／`layout.jsonl` 的页序、脚注键、边注文字与 `paragraph_anchor` 逐项比对。
2. **页图直读**：2027-01-02 以 1923 初印 0.5 倍整页图直接核读 p.1–6 与 p.11（7 页），核对章首页、页界首词、边注文字、脚注编号与分栏；p.7–10 沿用 2027-01-01 已完成的原生像素高倍核读（`state/audit-2027-01-01-rulings/canonical/` 25 件裁片，含 `Ægypten`／`Ægypter`／`Altægyptischen`／`pp. 29-51.`／`1914,` 等）。
3. **差异对账**：以 H1 的 9 条异文候选、D1 的逐条裁定、2027-01-01 的 8 条勘误核准为清单，逐项在现文中定位并断言“改后读法在位、旧误读法清零”。

## 2 逐页核对表

| 印刷页 | 页锚位置（页界首词） | 脚注键（引用／定义） | 边注（加粗短句） | 正文差异处置 | 结论 |
| ------ | -------------------- | -------------------- | ---------------- | ------------ | ---- |
| 1 | 章首页，标题块之前（行 3） | `fn1-1`（1／1） | Aim of this book. | 无 | 通过 |
| 2 | `No`｜`adequate`（词间） | `fn2-1`（1／1） | Period covered. | C-16 `Hexenprozess`→`Hexenprocess` 已落地 | 通过 |
| 3 | `The ancient`｜`authors` | `fn3-1`（1／1） | How to study the history of thought. | 无 | 通过 |
| 4 | `subject`｜`sounder` | 无 | Definition of magic. | C-01 `umga`→`unga` 已落地 | 通过 |
| 5 | `doings and`｜`notions` | `fn5-1`–`fn5-4`（4／4） | Magic of primitive man: does civilization originate in magic? | 无 | 通过 |
| 6 | `have`｜`inclined` | `fn6-1`–`fn6-6`（6／6） | Divination in early China. | 无 | 通过 |
| 7 | `regarded by`｜`some` | `fn7-1`（1／1；无 `fn7-2`） | Magic in ancient Egypt. | C-02 `l’Institut`→`l’institut` 已落地；R-04 `Ægypten`／`Ægypter`、R-07 `29-51` 已落地；R-01 确认无 `fn7-2` | 通过 |
| 8 | `four`｜`thousand` | `fn8-1`–`fn8-7`（7／7） | Magic and Egyptian religion.／Mortuary magic. | C-05 `xxiii-xxiv`→`xiii-xiv` 已落地；R-03 确认 `Chaldean` 分写无误 | 通过 |
| 9 | `the Pyramid`｜`Texts` | `fn9-1`–`fn9-5`（5／5） | Magic in daily life. | C-08 取二印 `369-70` 在位；R-04 `Altægyptischen` 已落地 | 通过 |
| 10 | `course as`｜`sleep` | `fn10-1`–`fn10-7`（7／7；`fn10-7` 续 p.11） | Power of words, images, amulets.／Magic in Egyptian medicine. | C-09 分号、C-11 `Lüring` 已落地；R-02 确认 `Holmes`／`Material,` 并落 `1914,`（E-1008）；R-04 `Ægypter`（Lüring 书名内）已落地 | 通过 |
| 11 | `magic`｜`logic` | `fn10-7` 续＋`fn11-1`–`fn11-3`（3／3） | Demons and disease.／Magic and science. | C-12 `Kyphirecept` 已落地；R-04 `ægypt.`、`Palæopathology` 已落地；正文止于 `dominate all the`（与印本一致） | 通过 |

## 3 机检与计数

| 检查项 | 实测 |
| ------ | ---- |
| 页锚 | 11 个（`p.1`–`p.11`），顺序正确、与 `pages.jsonl` 印刷页集合一一对应 |
| 脚注 | 36 个引用／36 个定义；键集合完全相等；与 `layout.jsonl` 的 36 键逐页一致（`fn10-7` 跨页合一条定义） |
| 边注 | 14 条，全部以加粗短句内嵌段首；文字与 `layout.jsonl` `text` 全等；14 个 `paragraph_anchor` 均在正文可定位 |
| 台账 | `pages.jsonl` 11 行、`layout.jsonl` 11 行；`source_sha256` 11 条同值且与卷 I 底本登记一致 |
| `thorndike check pages` | exit 0（`en_files 347`、`markers 17`、`translated_markers 0`） |
| `thorndike check transcription` | exit 0（`ledger_entries 24`、`footnotes 36/36`、`margin_headings 14`；仅预期 `W_TR_LEDGER_PRE_EN`） |
| 差异断言 | D1 九条＋2027-01-01 八条共 17 条记录，对应 23 项“新读法在位／旧误读清零”断言全部通过 |

**差异计数**：H1 报 9 条候选（8 条两印同读的转写误读＋1 条两印异文 E-0008），D1 全部裁定并已落地；2027-01-01 追加 8 条连合字母与标点勘误（E-1002–E-1008），亦已落地。复核未发现新的正文异文，未发现页锚、脚注键或边注层面的待改项。

## 4 复核中新发现的勘误一致性问题（已修）

`E-0010`（p.10 `fn10-6` 出版项标点）原记“两印均 `1914.`、`en` 逗号系转写误”，`comparison_type=transcription_error`；但 2027-01-01 的 600 dpi 原生裁片已确认 **1923 作 `1914.`、1929 作 `1914,`**，且 `E-1008` 已按 `printing_variant` 登记同一事实、`en/` 已取二印 `1914,`。两条记录互相矛盾，且 `E-0010` 的 1929 读法与实物不符。

处置（2027-01-02）：

* `E-0010.reprint.text`／`default_text` 改为 `Cincinnati, 1914, 34 pp.`，`comparison_type` 改 `printing_variant`，`locator` 收窄为“出版项整体：Cincinnati 后年份标点”；
* `notes` 明示更正原因与 `E-1008` 的细分关系；`evidence` 补 2027-01-01 裁片与核准报告；
* `errata check --shards`、`errata render --merge`、`errata render --merge --check` 均 exit 0；`errata.jsonl`／`errata.md` 已确定性重装配。

## 5 处置建议（待批准）

**建议：保留现状，E0 以此收口。**

* `en/01_Introduction.md` 已是 D1＋2027-01-01 两轮裁定后的正确读法，页锚／脚注／边注／台账全部一致；**无需再改写任何正文或台账**。
* E0 的“归并”实质是确认该 11 页试点可作为卷 I 第 1 章的既成底本，进入 E1 装配序列；本报告即其复核记录。
* 如你要求更严口径，可选“按 E1 重转 p.1–11”（成本高、无已知收益，且会另造轮次数据），本报告不推荐。

## 6 哈希与回退

| 文件 | SHA-256（复核后） |
| ---- | ----------------- |
| `en/.../01_Introduction.md` | `7c25e1d12d11194287d6a33c1698070e8dcc326baf2b89132efc775119d2b310` |
| `baseline/transcription/vol1/pages.jsonl` | `9f7ca2578a57ad7c5347a54ed46094a4dff5f3ab61dc28cf27c16d9bfe1842f5` |
| `baseline/transcription/vol1/layout.jsonl` | `f68c211264a88908cb9c81d641c186ac26d2026990d98422ee4926ff4d3f9b78` |
| `baseline/errata/shards/errata-vol01.jsonl` | `a53ec43e4adf2e297c13e2635f5388d9f0e7112554cde914baa72525f8ac42a2` |

* `en/` 与两份台账在本轮复核前后**字节未变**（本轮只新增本报告与 `E-0010` 更正）。
* 一行回退：`git revert <本报告提交>`（撤报告与 `E-0010` 更正；`en/`／台账本未改，不受影响）。

## 7 批准记录

* 2027-01-02：用户“批准继续”，授权执行本复核；**处置结论（保留现状）待用户逐项批准后，E0 方可标完成**。
