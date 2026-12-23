# 2026-12-21 卷 I p.1–11 1923 底本溯源核订报告（H1；2026-12-23 定稿）

* **任务**：001-H1（卷 I p.1–11 1923 底本溯源核订；对应审计 R4）
* **状态**：完成（核订主体 2026-12-21；直读补证与精核 2026-12-22／12-23）
* **底本**：`_sources/vol1_1923_umich.pdf`（SHA-256 `c67286b436819f67e34c08a7ce55ae80a4e649f080e61f1da07126a53169d477`；UMich/Google `mdp_39015017128631`，3211px，886 页）
* **对象**：扫描页 47–57 ↔ 印刷页 1–11 ↔ `en/Volume_I_The_First_Thirteen_Centuries_of_Our_Era/01_Introduction.md`（115 行）与 `baseline/transcription/vol1/{pages,layout}.jsonl`（各 11 行）
* **边界**：本报告只做溯源核订与证据固定；**未改 `en/` 任何文字**（异文一律移交 D 组 D1／D9／D10 逐条裁定）；未改 `baseline/transcription/vol1/` 台账内容（仅核对其与底本一致性）；未调用本地 OCR／LLM。

## 1 方法

1. **底本层**：核对 `baseline/sources.json` 卷 I 底本源哈希与 `baseline/transcription/vol1/pages.jsonl` 的 `source_sha256`（11 条全部等于 `c67286b4…477`），页序 47–57 与印刷页 1–11 一一对应。
2. **直读层**：会话模型直接读取页图（`state/audit-vol1-1923/read_0047.jpg`…`read_0057.jpg`，由 `scan_0047.png`…`scan_0057.png` 降采样所得；裁片放大用于脚注与边注小字）。按用户 2026-12-21 裁定，2026-12-31 前 OCR 类任务成对调用 OCR1／OCR2；本任务分配：OCR2 完成 p.1–6 转写、p.7–11 转写与独立复核、p.4／p.7／p.8／p.9／p.10／p.11／p.2 三轮定点精核；OCR1 两次尝试均因图像通道 `Access Denied`／`API Limit` 失败（失败记录 `state/audit-vol1-1923/ocr1_p1-6.BLOCKED.md`、`ocr1_p7-11.BLOCKED.md`），其 `ocr1_p1-6.md` 为**明示未转写**的占位，不计入任何证据。
3. **比对层**：以 1923 页图读法为初印读法基准，与 `en/` 现有读法逐项比对；文本比对、哈希、统计由本机机械执行（本代理执行，非 OCR）。
4. **结构层**：核对页眉体例、边注侧别与原文、脚注编号／分栏／跨栏／跨页续接、页锚位置。

## 2 页映表与结构核对

| 扫描页 | 印刷页 | 页眉 | 边注 | 脚注 | 首段 | 页锚 |
| ------ | ------ | ---- | ---- | ---- | ---- | ---- |
| 47 | 1 | 章首页：书名三行＋CHAPTER I＋INTRODUCTION | 右：Aim of this book.（1） | 1（单栏） | 章首 | `<!-- p.1 -->` 行 3 ✔ |
| 48 | 2 | 2 ／ MAGIC AND EXPERIMENTAL SCIENCE ／ CHAP. | 左：Period covered.（1） | 1（左→右） | 续 p.1 | 行内 ✔ |
| 49 | 3 | I ／ INTRODUCTION ／ 3 | 右：How to study the history of thought.（1） | 1（左→右） | 续 p.2 | ✔ |
| 50 | 4 | 4 ／ MAGIC AND EXPERIMENTAL SCIENCE ／ CHAP. | 左：Definition of magic.（1） | 0 | 续 p.3 | ✔ |
| 51 | 5 | I ／ INTRODUCTION ／ 5 | 右：Magic of primitive man: does civilization originate in magic?（1，原书两行断词 “civ-ilization”） | 4（1–2 左，3 跨栏，4 右） | 续 p.4 | ✔ |
| 52 | 6 | 6 ／ MAGIC AND EXPERIMENTAL SCIENCE ／ CHAP. | 左：Divination in early China.（1） | 6（1–3 左，4 跨栏，5–6 右） | 续 p.5 | ✔ |
| 53 | 7 | I ／ INTRODUCTION ／ 7 | 右：Magic in ancient Egypt.（1） | 1（跨栏，Zaubersprüche） | 续 p.6 | ✔ |
| 54 | 8 | 8 ／ MAGIC AND EXPERIMENTAL SCIENCE ／ CHAP.（其后无章序数） | 左：Magic and Egyptian religion.／Mortuary magic.（2） | 7（1 左，2–7 右） | 续 p.7 | ✔ |
| 55 | 9 | I ／ INTRODUCTION ／ 9 | 右：Magic in daily life.（1） | 5（1–3 左，4–5 右；3 跨栏） | 续 p.8 | ✔ |
| 56 | 10 | 10 ／ MAGIC AND EXPERIMENTAL SCIENCE ／ CHAP. | 左：Power of words, images, amulets.／Magic in Egyptian medicine.（2） | 7（1–6 左，6 跨栏，7 右起续 p.11） | 续 p.9 | ✔ |
| 57 | 11 | I ／ INTRODUCTION ／ 11 | 右：Demons and disease.／Magic and science.（2） | p.10 fn7 续（跨栏）＋本页 1–3（右） | 续 p.10 | ✔ |

**结构一致性结论**：`pages.jsonl` 与 `layout.jsonl` 的页序、页码、边注侧别与数目、脚注键（`fn1-1`…`fn11-3`）、分栏与跨栏／跨页标记与 1923 页图**全部一致**；`en/` 的 11 个页锚位置与 `pages.jsonl` 印刷页集合一一对应；脚注引用键与定义键各 36 个，集合完全匹配（`fn10-7` 跨页续文在定义中合为一条）。`en/` 侧页眉、页脚水印已按体例省略（水印为 Google 数字化物，非原书内容），符合 `rules/00` §2。

## 3 异文候选（1923 页图读法 vs `en/` 现读法）

分类按 `contracts/errata-jsonl.md` 枚举；处置按 D-16 默认正确文本原则（重印／再版为默认正确文本，初印读法留证；手滑类直接改正不出注；仅实质性差异或残留错误出注）。**以下均待 D 组裁定，本任务不改 `en/`。**

| 编号 | 页／位置 | 1923 初印页图读法 | `en/` 现读法 | 候选分类 | 建议处置 | 证据 |
| ---- | -------- | ----------------- | ------------ | -------- | -------- | ---- |
| C-01 | p.4 正文 Definition of magic | `imga` 或 **`unga`** | `umga` | `slip_typo` | 直接改正（`unga`），不出注；置信中高，D 组须再核 | OCR2 定点核 p4（读图，未见放大裁片） |
| C-02 | p.7 fn7-1 | `l’institut égyptien`（小写 i） | `l’Institut égyptien`（大写 I） | `typesetting_only`（大小写体例） | 依原书排印体例，初印小写；是否改正由 D 组按“书刊名首字母”惯例裁定 | OCR2 全分辨率裁片，高 |
| C-03 | p.7 fn7-1 右栏 | `Magie und Zauberei im Alten Ägypten`（Ä） | `im Alten Ägypten` ✔ 一致 | 一致 | 无需处置 | OCR2 高 |
| C-04 | p.7 fn7-1 右栏 | `Die Amulette der alten Ägypter`（Ä） | `Ägypter` ✔ 一致 | 一致 | 无需处置 | OCR2 高 |
| C-05 | p.8 fn8-3 | `Budge, pp. xiii-xiv.` | `Budge, pp. xxiii-xxiv.` | `slip_typo`（罗马数字多写一个 x） | 直接改正为 `xiii-xiv`，不出注；末数在裁切边缘，D 组复核后定 | OCR2 首数高、末数推定 |
| C-06 | p.8 fn8-1 末 | `Papyrus Westcar`（大写 P） | `Papyrus Westcar` ✔ 一致 | 一致 | 无需处置 | OCR2 中高 |
| C-07 | p.9 fn9-1 | `Die Altägyptischen Pyramidentexte`（大写 A） | `Die Altägyptischen Pyramidentexte` ✔ 一致 | 一致 | 无需处置 | OCR2 高 |
| C-08 | p.9 fn9-5 | `pp. 309-70`（另有 390） | `pp. 369-70` | `slip_typo` 或 `residual_error` | 1923 页图 309、`en` 369；两读法均有合理性（369-70 与 390 相邻更连贯，309-70 跨度过大）。**建议出注**并交 D 组核他本（1929 二印）读法 | OCR2 中（中间位磨损，369 未完全排除） |
| C-09 | p.10 fn10-6 右栏 | `Medicine in Ancient Egypt; the Hieratic Material`（分号） | `Medicine in Ancient Egypt: the Hieratic Material`（冒号） | `slip_typo`（标点） | 直接改正为分号，不出注；D 组复核 | OCR2 高 |
| C-10 | p.10 fn10-6 右栏 | `Cincinnati, 1914. 34 pp.,`（句点） | `Cincinnati, 1914, 34 pp.,`（逗号） | `slip_typo`（标点） | 直接改正为句点，不出注；D 组复核 | OCR2 高 |
| C-11 | p.10 fn10-7 起 | `H. L. Lüring`（u 加两点） | `H. L. Löring`（o 加两点） | `slip_typo`（元音） | 待定：二人名均罕见；1923 页图读 u，`en` 读 o。**建议出注**并核 1929 二印；若二印为 Löring 则属初印误植、重印订正，按 D-16 直接改正并留证 | OCR2 中高 |
| C-12 | p.11 fn10-7 续 | `Ein Kyphirecept aus dem Papyrus Ebers` | `Ein Kopferecept aus dem Papyrus Ebers` | `slip_typo`（词形） | 直接改正为 `Kyphirecept`，不出注；D 组复核 | OCR2 高（跨栏 `Ein Ky-`／`phirecept`） |
| C-13 | p.11 fn10-7 续 | `Zeitschrift f. aegypt. Sprache`（ae） | `Zeitschrift f. aegypt. Sprache` ✔ 一致 | 一致 | 无需处置 | OCR2 高 |
| C-14 | p.11 fn11-2 | `Ibid, p. 102.`（逗号，Ibid 斜体） | `*Ibid.*, p. 102.` ✔ 一致 | 一致 | 无需处置 | OCR2 高 |
| C-15 | p.11 fn10-7 续 | `M. A. Ruffer, Palaeopathology of Egypt, 1921.` 无独立编号（归 fn10-7） | `en` 亦并入 `fn10-7` ✔ 一致 | 一致 | 无需处置（编号归属为推定读法，登记为确定性说明） | OCR2 中 |
| C-16 | p.2 fn2-1 | `Zauberwahn`（`Zau-`／`berwahn` 断词）、`Hexenprocess`（`Hexen-`／`process`，c 非 z） | `Zauberwahn`、`Hexenprozess`（z） | `slip_typo`（s/z） | 1923 印作 `process`，`en` 作 `prozess`；德语正字为 `Prozess`。属初印旧拼写／`en` 现代化。**建议登记，`en` 保留初印读法或按 D-16 论定为手滑**；D 组裁定 | OCR2 高 |
| C-17 | 全书 11 页 | 行末断词连字符在正文中保留（如 “experi-mental”“supersti-tions”） | `en` 已全部合并为完整词 | `typesetting_only` | 已正确处置：转写合词，不登记为异文（作为整体规则记录于 `rules/00` §2.3） | 机械核对（15 处连字符全部为专名或复合词） |

**重要说明（`en/` 系统性缺陷）**：C-17 的机械核对发现 `en/` 试点文件把 1923 初印行末断词连字符**全部合并**（正确），但**同时**把专名与复合词连字符保留（`Folk-lore`、`Pseudo-Callisthenes`、`medicine-man`、`view-point`、`hocus-pocus`、`life-giving`、`Witch-Cult`、`Lancet-Clinic`、`xxiii-xxiv`），与 1923 页图一致，故非缺陷。此外 `en` 全书使用弯引号（17 处）无直引号，`B.C.` 与 `B. C.` 两种写法并存——后者见 p.8–9 脚注，与 1923 页图一致（原书体例不统一），按原样保留。

## 4 页锚、脚注键与台账核对

* **页锚**：`en` 11 个页锚（`<!-- p.1 -->`…`<!-- p.11 -->`）位置与 1923 印刷页界一致；章首页锚置于第一行文字之前（行 3），其余置于页界断句处（词内或句间），符合 `rules/00` §2.4。
* **脚注键**：`fn<印刷页>-<原书序号>` 11 页共 36 条定义与 36 个引用，集合完全匹配。`fn10-7` 跨页（p.10 右栏起、p.11 左栏续、p.11 右栏顶续）在 `en` 中合为一条定义，`pages.jsonl` 与 `layout.jsonl` 均标 `fn10-7:left,right` 与续页说明，一致。
* **边注**：`en` 以加粗短句内嵌于段首（`**Aim of this book.**` 等），共 14 条，与页图 14 条（p.1 1／p.2 1／p.3 1／p.4 1／p.5 1／p.6 1／p.7 1／p.8 2／p.9 1／p.10 2／p.11 2）一一对应；左侧边注与右侧边注的侧别不体现在 `en` 体例中（按 `rules/00` §2 只保留文字），`layout.jsonl` 已记录侧别。
* **源哈希**：`pages.jsonl` 11 条 `source_sha256` 全部为 `c67286b4…477`，与 `baseline/sources.json` 卷 I 底本一致；未按 D-13 之外的方式改动。

## 5 未决与移交

1. **移交 D 组**：C-01、C-02、C-05、C-08、C-09、C-10、C-11、C-12、C-16 共 9 条异文候选；D 组须逐条核 1929 订正二印与后印读法，按 D-16 判定 `classification`／`disposition`／`annotation_required`，并登记入 `baseline/errata/errata.jsonl`（I2）。
2. **待补证**：C-01（`unga`／`umga`）与 C-05（`xiii-xiv` 末数）、C-08（`309-70`）置信度未达高，建议 D 组以 1929 二印与 `vol1_1923_umich-39015004052919` 等初印对校本交叉核对后定。
3. **不采纳项**：OCR1 的 `ocr1_p1-6.md` 为占位（明示未转写），不得引用；`ocr2_p7-11.md`（首轮）与 `ocr2_p7-11_verify.md`（独立复核）均保留为轮次证据，但不作为唯一依据（同一代理两轮，非独立第三方）。
4. **未做**：未改 `en/`、未改 `baseline/transcription/vol1/` 台账内容、未写 `baseline/errata/` 之外的新差异记录（差异登记在 I2 随 D 组完成）、未按 rev 5 重转（B 组后续批次负责）。

## 6 结论

* **溯源链闭合**：底本 SHA-256 → `pages.jsonl` → 扫描页 ↔ 印刷页 → `en/` 页锚 → `layout.jsonl` 结构记录，六环可复算、可追溯。
* **页图直读已补齐**：p.1–6 与 p.7–11 均由 OCR2 独立完成逐页直读；p.7–11 另有第二轮独立复核；OCR1 通道故障已如实留痕，不冒充完成。
* **发现 9 条异文候选**（另 8 项核对一致、1 项系统性说明），全部移交 D 组，未静默改写 `en/`。
* 台账与 `en` 现状机检：`check transcription` `ok`、`check repo` `ok`（2026-12-23 实测）。
