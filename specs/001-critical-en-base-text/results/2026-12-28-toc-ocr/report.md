# 2026-12-28 八卷目录 OCR 与目录台账草案（001 目录任务·第一阶段）

* **日期**：2026-12-28
* **状态**：目录 OCR 与 `baseline/toc.json` 草案完成，待用户审定；未改 `en/`、`zh/`、`ru/`、工具与规则。2026-12-28 晚已并入全部 50 对校交叉复核（见 `results/2026-12-28-toc-crosscheck/report.md`；`toc.json` 当前 sha256 见该报告与 `baseline/toc.json` 的 `crosscheck` 字段）；本报告内原 hash `5e4e367d…` 为并入 crosscheck 前的草案哈希。
* **用户裁定**（2026-12-27）：
  1. 不设全项目共用 summary，每语言各自一份（`en/`、`zh/`、`ru/` 各按自身状态有 SUMMARY，根 `.gitbook.yaml` 仍指 `zh/SUMMARY.md`）。
  2. 卷内二级忠实原书：卷一、二设 `Book_I…`／`Book_II…` 等编目录；卷三至卷八原书无编，章文件直接放卷目录，不造 Book。
  3. 最深只到章级 `.md`：前置页、编前言、章、附录、索引等结构条目；节标题与分析提要不拆文件，但完整入 `toc.json`。
  4. 先八卷目录 OCR 定稿，经用户审定后再改结构与工具。

## 1 输入、方法与证据

* **底本**：`baseline/sources.json` 登记的八卷初版初印底本（`_sources/vol1_1923_umich.pdf`、`vol2_1923_dli.pdf`、`vol3_1934_osu.pdf`、`vol4_1934_spread.pdf`、`vol5_1941_osu.pdf`、`vol6_arlima.pdf`、`vol7_1958_osu.pdf`、`vol8_1958_osu.pdf`）。
* **方法**：机械渲染目录页图为 1500 px 宽灰度图（`state/toc-pages/vol{1..8}/`，47 张，含卷七相邻空白页 1 张）；由 OCR 子代理（OCR2–OCR10 共 9 路）**直接读取页图**逐页转写为 7 列 TSV（`scan_page`、`side`、`page_folio`、`kind`、`indent`、`entry_page`、`text`）；未读取 PDF 文本层，未使用任何本机 OCR 引擎或低价脚本；主代理只做结构汇编、程序校验与 3 处局部页图复核。
* **原始 TSV**：`raw/vol1.tsv`、`vol2.tsv`、`vol3-part1.tsv`、`vol3-part2.tsv`、`vol4.tsv`、`vol5.tsv`、`vol6.tsv`、`vol7.tsv`、`vol8.tsv`（共 9 件，哈希见 `checks.txt`）。
* **结构化台账草案**：`baseline/toc.json`（schema `thorndike-toc/v1`，`status=draft-awaiting-user-approval`；sha256 `5e4e367d0b4265ed7ec3e0bfc84184ed64a906486294754d0c6165b1e6b338fe`，192,180 B）。
* **标准筛查**：本任务为目录页图 OCR 与结构台账汇编，不新增翻译、编码或出版规范；结构层级与编号参照 GB/T 1.1-2020（目录/条款层级）与 ISO 32000-1（仅取页图像素）；未宣称认证合规。

## 2 八卷目录页与结构统计

| 卷 | 目录 PDF 页（印刷页） | 页数 | 编 | 章 | 章号范围 | 节标题 | 提要 | 前置条目 | 编前言 | 附录 | 索引 |
| -- | -------------------- | --: | --: | --: | -------- | --: | --: | --: | --: | --: | --: |
| I | 9–12（v–viii） | 4 | 3 | 34 | 1–34 | 8 | 0 | 4 | 2 | 0 | 3 |
| II | 13–14（v–vi） | 2 | 2 | 38 | 35–72 | 9 | 0 | 0 | 1 | 0 | 3 |
| III | 17–27（xi–xxi；17 页页眉页码未现，推 xi） | 11 | 0 | 37 | 1–37 | 0 | 37 | 0 | 0 | 38 | 0 |
| IV | 对开 2R、3L–7L（v–xiv；2R 页码未现，推 v） | 10 半页 | 0 | 30 | 38–67 | 0 | 29 | 0 | 0 | 24 | 0 |
| V | 13–22（vii–xvi；13 页页码未现，推 vii） | 10 | 0 | 30 | 1–30 | 0 | 30 | 0 | 0 | 3 | 0 |
| VI | 11–17（v–xi；11 页页码未现，推 v） | 7 | 0 | 18 | 31–48 | 0 | 18 | 0 | 0 | 3 | 0 |
| VII | 13（页码未现；14 为空白页） | 1 | 0 | 23 | 1–23 | 0 | 0 | 0 | 0 | 0 | 0 |
| VIII | 9（页码未现） | 1 | 0 | 17 | 24–40 | 0 | 0 | 0 | 0 | 0 | 2 |

合计：目录页 46 页（另有卷七相邻空白 1 页未入目录页）；编 5、章 227、节标题 17、分析提要 114、前置条目 4、编前言 3、附录 68、索引 8。

### 2.1 各卷层级要点

* **卷一**：前置条目 `PREFACE`（ix）、`ABBREVIATIONS`（xiii）、`DESIGNATION OF MANUSCRIPTS`（xv）、`LIST OF WORKS FREQUENTLY CITED...`（xvii）；`I. INTRODUCTION`（1，卷级单独章，在 BOOK I 之前）；`BOOK I. THE ROMAN EMPIRE`（Foreword 39；章 2–12，含章 2 节 I–V、章 4 节 I–III）；`BOOK II. EARLY CHRISTIAN THOUGHT`（Foreword 337；章 13–23）；`BOOK III. THE EARLY MIDDLE AGES`（章 24–34）；`Indices:`：General 783、Bibliographical 811、Manuscripts 831。
* **卷二**：`BOOK IV. THE TWELFTH CENTURY`（章 35–50）；`BOOK V. THE THIRTEENTH CENTURY`（Foreword 305；章 51–72，含章 59 节 I–V、章 61 节 I–IV）；`INDICES:`：General 985、Bibliographical 1007、Manuscripts 1027。
* **卷三**：章 I–XXXVII（1–37）；每章带分析提要；`APPENDICES` 条目 1–38（p. 647–771）。
* **卷四**：章 XXXVIII–LXVII（38–67）；除 LXVII Conclusion 外 29 章带分析提要；`APPENDICES` 条目 39–62（p. 619–703；接续卷三编号）。
* **卷五**：章 I–XXX（1–30），各带分析提要；`APPENDICES` 条目 1–3（p. 671–679）。
* **卷六**：章 XXXI–XLVIII（31–48），各带分析提要；`APPENDICES` 条目 4–6（p. 595–603；接续卷五编号）。
* **卷七**：章 1–23（无分析提要，无编、无附录与索引条目）。
* **卷八**：章 24–40（1–17 无分析提要）；两条索引条目 `GENERAL INDEX`（639）、`INDEX OF MANUSCRIPTS`（807），原书无 `INDICES:` 分组标题。

### 2.2 校验结果

* 9 件原始 TSV 均为 UTF-8 无 BOM、LF，全部数据行 7 列，无坏列；`raw/` 副本哈希见 `checks.txt`。
* 章号逐卷连续无缺：1–34、35–72、1–37、38–67、1–30、31–48、1–23、24–40。
* 附录编号连续：1–38、39–62、1–3、4–6。
* 跨页提要续段共 27 处（以 `[continuation]` 行计：卷三 7、卷四 8、卷五 7、卷六 5）已合并为章 `synopsis` 字段；合并后无 `[continues]`／`[continuation]` 残留；页内折行连字符已按原文合并，页间断词按 `im-` + `portance` → `importance`、`Lichtenber-` + `ger` → `Lichtenberger` 处理（卷三 XXVI 章分册处上一页未标 `[continues]`，已按 `[continuation]` 并入）。

## 3 发现、异常与局部复核

1. **卷一目录为合刊范围**：卷一扫描底本卷首 CONTENTS 共 4 页（v–viii）；v–vi 为卷一 BOOK I–III（章 1–34、索引 783–831），vii–viii 续列 BOOK IV–V（章 35–72、索引 985–1027，正文属卷二）。已核对 vii–viii 与卷二自刊目录（scan 13–14，v–vi）54 条结构项（2 编、38 章、1 前言、9 节、1 索引组、3 索引）逐条全等；本台账按正文归属把 vii–viii 列入卷二对照，不计入卷一卷内结构（见“待裁定”第 1 条）。
2. **卷一第 11 章原书误印**：scan 10（印刷 vi）在章 10 与章 12 之间印作 `II. Neo-Platonism and Its Relations to Astrology and Theurgy`（页码 298）；页图放大复核确认印刷为 `II.`，非 OCR 误读。台账保留原印 `heading`，`chapter` 按序列记 11，拟登记 errata。
3. **卷三附录 14 复核改字**：scan 27（印刷 xxi）原印 `Liber iudiciorum infirmitatum: Headings`；OCR 初录 `infirmilatum`，经页图放大复核更正为 `infirmitatum`，已记入 `qa_corrections`。
4. **页码未现而推定的目录页**：卷三 scan 17（推 xi，次页为 xii）、卷四 2R（推 v，次半页为 vi）、卷五 scan 13（推 vii，次页为 viii）、卷六 scan 11（推 v，次页为 vi）；卷七 scan 13、卷八 scan 9 页眉无可见页码，未强推（`printed_page=null`）。
5. **卷七 scan 14**：仅 Google 数字化页脚、无目录内容，记为相邻空白页，不入 `toc_pages`、不入结构。
6. **卷八索引无分组标题**：两条索引前无 `INDICES:` 分组标题，拟作卷级顶层条目；卷一、二有 `Indices:`／`INDICES:` 分组标题，拟建 `Indices/` 目录。
7. **卷末未列索引（发现，未擅入结构）**：卷三、卷四卷末实测有 `GENERAL INDEX`，卷六卷末实测有 `INDEX OF MANUSCRIPTS`（卷六是否另有总索引待另核）；三卷印刷 CONTENTS 未列这些索引页。本台账严格只录印刷 CONTENTS，是否把未列卷末索引补入结构见“待裁定”第 2 条。
8. **卷四附录起止号**：印刷目录 `APPENDICES` 为 39–62（24 条），不是 39–66；卷六为 4–6（3 条）。
9. **卷七／卷八章数**：卷七 23 章（1–23），卷八 17 章（24–40），与页图逐章核对一致。
10. **其他**：卷一 scan 9 顶部有手写批注（`Physics / [unclear] / 2-17-26 / 12758 / 2vt`），属非目录内容，已在 `anomalies` 记为 `non_toc_matter`；未录入手写推测。

## 4 拟议结构与待裁定问题

按用户 2026-12-27 四项裁定，目录台账已就绪；结构重构前待确认以下 5 点：

| # | 问题 | 拟办 |
| -- | ---- | ---- |
| 1 | 卷一 vii–viii 合刊续页（BOOK IV–V）是否计入卷一结构与 `en/SUMMARY.md`？ | 按正文归属只归卷二，卷一目录页锚保留；不计入卷一卷内结构。 |
| 2 | 卷三、四、六卷末未列索引是否补入结构？ | 本台账只录印刷 CONTENTS；建议另立“卷末未列索引”补录（或作为独立任务），不在本批擅增。 |
| 3 | 68 条附录条目是否各自独立 `.md`？ | 按“最深层的目录才独立 `.md`”拟各自成文件，置于各卷 `Appendices/` 目录；如合并为单篇 `Appendices.md` 请指示。 |
| 4 | 卷八两条索引的落位？ | 原书无 `INDICES:` 分组标题，拟作卷级顶层文件；卷一、二建 `Indices/` 目录。 |
| 5 | 卷一第 11 章目录误印 `II.` 的处置？ | 台账保留原印、章号按序列 11；拟入 `baseline/errata/errata.jsonl` 登记（只改目录 heading，不改正文）。 |

## 5 下一步（待用户审定后）

1. 用户审定 `baseline/toc.json` 与上述 5 点；有改即回写台账并复跑校验。
2. 写 ADR 记录目录层级决定与 `toc.json` 单一事实源地位；修订 `rules/00-book-project.md` §3、`rules/01-repository-structure.md`、`baseline/README.md`、`rules/layout.json`（如新增路径）。
3. 由 `toc.json` 生成 `en/SUMMARY.md`、`zh/SUMMARY.md`、`ru/SUMMARY.md` 草案，迁移/建目录（`git mv`，保留历史），同步 `tasks/`、`thorndike check summary`、`fb2 render` 与测试。
4. 本批不改 `en/`、`zh/`、`ru/` 与 Rust 工具；未提交（工作树待批）。

## 6 回退

删除 `baseline/toc.json`、`specs/001-critical-en-base-text/results/2026-12-28-toc-ocr/` 及 `state/toc-*` 即可整体撤回本阶段；未触碰既有正文、规则与工具。
