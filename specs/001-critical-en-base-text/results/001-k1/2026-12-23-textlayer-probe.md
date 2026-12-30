# 001-K1　58 本扫描 PDF 文本层探测报告

* 日期：2026-12-23
* 范围：`baseline/sources.json` 8 本底本 + `baseline/alt-sources.json` 50 本对校 = 58 本
* 性质：**只读探测**。未生成任何 PDF 副本，未改动 `_sources/`、`baseline/`、`zh/`、`sep-core/`、`rules/`，未执行任何 git / cargo / 联网操作。
* 机器可读结果：`specs/001-critical-en-base-text/results/001-k1/2026-12-23-textlayer-probe.json`（58 条）

## 1. 结论摘要

| 项目 | 结果 |
| --- | --- |
| 可打开 | 58 / 58（0 失败、0 加密、0 损坏） |
| 文本层判定 | **yes 46 / no 12 / garbage 0 / error 0** |
| 8 本底本 | **6 本自带文本层**（vol1 UMich、vol3 OSU、vol4 spread、vol5 OSU、vol7 OSU、vol8 OSU）；**2 本无**（vol2 DLI、vol6 arlima） |
| 50 本对校 | 40 yes / 10 no；与 `alt-sources.json` 登记**逐本一致，0 处翻转**；登记页数与实测 50/50 一致 |
| 但 | 底本文字层**不完整**：6 本有字底本共 4 421 页，其中 715 页（16.2%）无 OCR 文字；4 本登记 yes 的对校本页覆盖仅 72.5%–82.0% |
| Producer 与文本层 | 完全可分：`libtiff/tiff2pdf`、`Adobe Acrobat 9.0 Image Conversion`、`macOS Quartz` 三类共 12 本**全部无字**；`PDFKit`、`Internet Archive PDF`、`Google Books`、`LuraDocument`、`ABBYY` 共 46 本**全部有字** |
| 耗时 | 探测主体四段合计 **155.4 s**（21.5 + 22.4 + 73.8 + 37.7） |

一句话：底本并非全无文本层——卷 1/3/4/5/7/8 都能直接抽字，但抽出来的文字缺页（章节首图版、插图页、索引区尤甚），只有卷 4 的 ABBYY 层接近完整（99.5%）且是**对开混排**；卷 2、卷 6 必须另找 OCR 或改用对校本。

## 2. 探测口径

1. **打开方式**：`pymupdf.open(path)` 只读，不 `save`、不 `copy`、不改元数据。
2. **文本层判定**：每本抽 11 页（PDF 第 1、2 页 + 7 个分位点 0.06/0.2/0.35/0.5/0.65/0.8/0.94 + 倒数 2 页，去重后 11 页）取 `page.get_text()`。
   * 非空白字符合计 `=0` → `no`；
   * `>0` 且英文可读 → `yes`（本次 46 本 yes 的文字质量：ASCII 字母占比 0.616–0.780，停用词 181–377 个/千词，均为正常英文 OCR）；
   * 私用区（U+E000–F8FF）、替换字符（U+FFFD）占多数 → `garbage`（**本次 0 例**，全部 58 本抽样页私用区/替换字符计数为 0）。
3. **有字页覆盖**：另抽 24 页（PDF 第 1、2 页 + 5 组各 4 连续页 + 末 2 页）统计"有字页"（≥100 非空白字符）比例，专门用来暴露逐页 OCR 缺口（只抽分位点会漏掉"隔页缺字"）。**8 本底本与 4 本可疑对校另做全文逐页扫描**，取精确覆盖率。
4. **`page_label_start`**（0-based，与 PyMuPDF page-label 的 `startpage` 同义）= 承载**印页 1** 的 PDF 页序号；折算成日常说法：1-based 页码 = 该值 + 1（例：46 → PDF 第 47 页＝印页 1）。
   * 先取 PDF 内建 page label 规则（`style=D` 时 `startpage-(firstpagenum-1)`）；
   * 无标签者用正文页首/末行独立数字与 PDF 页码的偏移众数（≥3/8 页一致才采用）；
   * 对开扫描（一页两印页）与无文字层者留空。
   * 唯一例外：卷 7 底本 OCR 只 2/8 页一致（偏移 16），另用对校本 `vol7_1958_zl-31471eed` 的 page label（start=18、first=3 → 16）与"第 640 页首行 624"两重旁证后才采用 16，置信度低于其余 4 本。
5. **`chars_sampled`**：上述 11 页抽样的非空白字符合计。**`image_px_width`**：抽样页内嵌图像的最大宽度（非全页最大值，故可能大于 `alt-sources.json` 登记值）。
6. **交叉复核**：`pdftotext`（poppler，`/ucrt64/bin/pdftotext`）独立读取 5 页，结论与 PyMuPDF 完全一致（见 §6）。

### 页标签起点自校验（与印刷页数反算）

| 副本 | `page_label_start` | 页内所见 | 反算 | 一致性 |
| --- | ---: | --- | --- | --- |
| `vol1_1923_umich` | 46 | 第 133 页首行 `87` | 133−87=46；47+835−1=881（PDF 886 页） | 与 baseline 记录"扫描页 47＝印页 1、881＝印页 835"完全吻合 |
| `vol3_1934_osu` | 32 | 第 770 页首行 `738` | 770−738=32；33+827−1=859（PDF 870 页） | 自洽 |
| `vol5_1941_osu` | 28 | 第 700 页首行 `672` | 700−672=28；29+695−1=723（PDF 728 页） | 自洽 |
| `vol7_1958_osu` | 16 | 第 640 页首行 `624` | 640−624=16；17+695−1=711（PDF 720 页） | 自洽 |
| `vol8_1958_osu` | 12 | 第 412 页首行 `400` | 412−400=12；13+808−1=820（PDF 824 页） | 自洽 |
| `vol4_1934_spread` | 空 | 对开页含两个序号（p99 见 `180`） | 偏移随左右半页变化（−81 至 −317） | 改用 baseline 的对开公式 s→2s−18/17 |

## 3. 逐本结果（按卷）

> 覆盖列：底本与 4 本全文扫描的对校为**全文逐页**；其余为**24 页抽样**，仅代表抽样所见，不能排除中途隔页缺字。

#### 卷 1

| 副本 | PDF 页 | 文本层 | 抽样字数 | 有字页覆盖 | Producer | 页标签起点 | 备注 |
| --- | ---: | --- | ---: | --- | --- | ---: | --- |
| `vol1_1923_umich` | 886 | yes | 12000 | 738/886=83.3% | PDFKit | 46 | **底本**、缺字 148 页 |
| `vol1_1923_bedrosian` | 868 | yes | 16625 | 抽样 96% | Google Books | 35 | 登记一致 |
| `vol1_1923_bwb-c0abp560` | 888 | yes | 14338 | 抽样 83% | IA PDF | 46 | 登记一致 |
| `vol1_1923_northeastern` | 888 | yes | 13667 | 抽样 88% | IA PDF | 48 | 登记一致 |
| `vol1_1923_princeton` | 886 | yes | 13820 | 抽样 83% | IA PDF | 46 | 登记一致 |
| `vol1_1923_umich-39015004052919` | 882 | yes | 5542 | 697/882=79.0% | PDFKit | 44 | 登记一致、缺字 185 页 |
| `vol1_1923_umich-39015019194565` | 894 | yes | 6048 | 733/894=82.0% | PDFKit | 54 | 登记一致、缺字 161 页 |
| `vol1_1923_zl-71cc84ad` | 888 | yes | 13627 | 抽样 83% | IA PDF | 48 | 登记一致 |
| `vol1_1929_dli` | 894 | no | 0 | —（全空） | libtiff/tiff2pdf | — | 纯图像、登记一致 |
| `vol1_1929_zl-a67d0506` | 888 | yes | 14549 | 抽样 88% | IA PDF | 46 | 登记一致 |

#### 卷 2

| 副本 | PDF 页 | 文本层 | 抽样字数 | 有字页覆盖 | Producer | 页标签起点 | 备注 |
| --- | ---: | --- | ---: | --- | --- | ---: | --- |
| `vol2_1923_dli` | 1054 | no | 0 | —（全空） | libtiff/tiff2pdf | — | **底本**、纯图像 |
| `vol2_1923_bedrosian` | 1044 | yes | 11964 | 抽样 92% | Google Books | 5 | 登记一致 |
| `vol2_1923_bwb-c0abp563` | 1052 | yes | 12633 | 抽样 83% | IA PDF | 12 | 登记一致 |
| `vol2_1923_bwb-s0bfn076` | 1052 | yes | 12605 | 抽样 83% | IA PDF | 12 | 登记一致 |
| `vol2_1923_bwb-y0eby618` | 1054 | yes | 12984 | 抽样 88% | IA PDF | 14 | 登记一致 |
| `vol2_1923_ia-historyofmagicex0002unse` | 1056 | yes | 14383 | 抽样 96% | IA PDF | 14 | 登记一致 |
| `vol2_1923_northeastern` | 1054 | yes | 12767 | 抽样 88% | IA PDF | 14 | 登记一致 |
| `vol2_1923_princeton` | 1054 | yes | 12661 | 抽样 83% | LuraDocument 2.68 | 14 | 登记一致 |
| `vol2_1923_umich-39015019175507` | 1056 | yes | 9816 | 849/1056=80.4% | PDFKit | 16 | 登记一致、缺字 207 页 |
| `vol2_1923_zl-41d3531f` | 1056 | yes | 12931 | 抽样 83% | IA PDF | 14 | 登记一致 |
| `vol2_1923_zl-8630a075` | 1056 | yes | 12935 | 抽样 83% | IA PDF | 14 | 登记一致 |
| `vol2_1923_zl-c28b08ae` | 1056 | yes | 13086 | 抽样 83% | IA PDF | 14 | 登记一致 |
| `vol2_1923_zl-f79b2d45` | 1054 | yes | 12766 | 抽样 88% | LuraDocument 2.28 | 14 | 登记一致 |
| `vol2_1929_arlima` | 1054 | no | 0 | —（全空） | macOS Quartz | — | 纯图像、登记一致 |

#### 卷 3

| 副本 | PDF 页 | 文本层 | 抽样字数 | 有字页覆盖 | Producer | 页标签起点 | 备注 |
| --- | ---: | --- | ---: | --- | --- | ---: | --- |
| `vol3_1934_osu` | 870 | yes | 15390 | 698/870=80.2% | PDFKit | 32 | **底本**、缺字 172 页 |
| `vol3_1934_zl-28b2561b` | 864 | yes | 15130 | 抽样 83% | IA PDF | 30 | 登记一致 |
| `vol3_1934_zl-5c157f2b` | 864 | yes | 15109 | 抽样 83% | IA PDF | 30 | 登记一致 |
| `vol3_1934_zl-804aec2b` | 870 | yes | 14984 | 抽样 83% | LuraDocument 2.68 | 32 | 登记一致 |
| `vol3_1960_ignca38120` | 860 | no | 0 | —（全空） | Acrobat 9 ImgConv | — | 纯图像、登记一致 |

#### 卷 4

| 副本 | PDF 页 | 文本层 | 抽样字数 | 有字页覆盖 | Producer | 页标签起点 | 备注 |
| --- | ---: | --- | ---: | --- | --- | ---: | --- |
| `vol4_1934_spread` | 393 | yes | 33849 | 391/393=99.5% | ABBYY FR 8.0 | — | **底本**、对开 2 印页/页、标签不可推定 |
| `vol4_1934_ignca38121` | 794 | no | 0 | —（全空） | Acrobat 9 ImgConv | — | 纯图像、登记一致 |
| `vol4_1934_zl-64265af4` | 796 | yes | 13555 | 抽样 83% | IA PDF | 22 | 登记一致 |
| `vol4_1934_zl-6770f786` | 796 | yes | 13682 | 抽样 88% | IA PDF | 22 | 登记一致 |
| `vol4_1960_dli` | 794 | no | 0 | —（全空） | libtiff/tiff2pdf | — | 纯图像、登记一致 |

#### 卷 5

| 副本 | PDF 页 | 文本层 | 抽样字数 | 有字页覆盖 | Producer | 页标签起点 | 备注 |
| --- | ---: | --- | ---: | --- | --- | ---: | --- |
| `vol5_1941_osu` | 728 | yes | 9693 | 643/728=88.3% | PDFKit | 28 | **底本**、缺字 85 页 |
| `vol5_1941_ignca38122` | 726 | no | 0 | —（全空） | Acrobat 9 ImgConv | — | 纯图像、登记一致 |
| `vol5_1941_zl-0e7c0126` | 728 | yes | 13094 | 抽样 83% | IA PDF | 28 | 登记一致 |
| `vol5_1941_zl-2fe8da3e` | 730 | yes | 14051 | 抽样 92% | IA PDF | 28 | 登记一致 |
| `vol5_1959_dli` | 726 | no | 0 | —（全空） | libtiff/tiff2pdf | — | 纯图像、登记一致 |

#### 卷 6

| 副本 | PDF 页 | 文本层 | 抽样字数 | 有字页覆盖 | Producer | 页标签起点 | 备注 |
| --- | ---: | --- | ---: | --- | --- | ---: | --- |
| `vol6_arlima` | 796 | no | 0 | —（全空） | macOS Quartz | — | **底本**、纯图像 |
| `vol6_1941_ignca38123` | 788 | no | 0 | —（全空） | Acrobat 9 ImgConv | — | 纯图像、登记一致 |
| `vol6_1941_osu-32435027039791` | 796 | yes | 8614 | 577/796=72.5% | PDFKit | 24 | 登记一致、缺字 219 页 |
| `vol6_1941_zl-3b0ba1ff` | 798 | yes | 13712 | 抽样 92% | IA PDF | 26 | 登记一致 |
| `vol6_1941_zl-effb2b4e` | 792 | yes | 14523 | 抽样 88% | IA PDF | 22 | 登记一致 |
| `vol6_1941_zl-f53c1ccb` | 790 | yes | 14492 | 抽样 83% | IA PDF | 22 | 登记一致 |
| `vol6_1941_zl-fda0694d` | 794 | yes | 13573 | 抽样 83% | IA PDF | 22 | 登记一致 |

#### 卷 7

| 副本 | PDF 页 | 文本层 | 抽样字数 | 有字页覆盖 | Producer | 页标签起点 | 备注 |
| --- | ---: | --- | ---: | --- | --- | ---: | --- |
| `vol7_1958_osu` | 720 | yes | 13915 | 628/720=87.2% | PDFKit | 16 | **底本**、缺字 92 页 |
| `vol7_1958_ignca38124` | 714 | no | 0 | —（全空） | Acrobat 9 ImgConv | — | 纯图像、登记一致 |
| `vol7_1958_zl-31471eed` | 720 | yes | 13641 | 抽样 88% | LuraDocument 2.68 | 16 | 登记一致 |
| `vol7_1958_zl-4839cbdb` | 720 | yes | 13536 | 抽样 83% | IA PDF | 16 | 登记一致 |
| `vol7_1958_zl-59e7c4ca` | 720 | yes | 13502 | 抽样 83% | IA PDF | 16 | 登记一致 |
| `vol7_1958_zl-74cf406c` | 720 | yes | 13783 | 抽样 92% | IA PDF | 16 | 登记一致 |
| `vol7_1958_zl-b6d05d67` | 720 | yes | 13556 | 抽样 83% | IA PDF | 16 | 登记一致 |

#### 卷 8

| 副本 | PDF 页 | 文本层 | 抽样字数 | 有字页覆盖 | Producer | 页标签起点 | 备注 |
| --- | ---: | --- | ---: | --- | --- | ---: | --- |
| `vol8_1958_osu` | 824 | yes | 11202 | 608/824=73.8% | PDFKit | 12 | **底本**、缺字 216 页 |
| `vol8_1958_ignca38125` | 822 | no | 0 | —（全空） | Acrobat 9 ImgConv | — | 纯图像、登记一致 |
| `vol8_1958_zl-50e12d2c` | 824 | yes | 15962 | 抽样 88% | IA PDF | 12 | 登记一致 |
| `vol8_1958_zl-611995c7` | 824 | yes | 15657 | 抽样 88% | LuraDocument 2.68 | 12 | 登记一致 |
| `vol8_1958_zl-b3ff962c` | 824 | yes | 15777 | 抽样 83% | IA PDF | 12 | 登记一致 |

## 4. 与 `alt-sources.json` 已登记值的差异清单

1. **`text_layer` 翻转：0 处。** 登记的 10 本 `no` 全部实测 `no`（`vol1_1929_dli`、`vol2_1929_arlima`、`vol3_1960_ignca38120`、`vol4_1934_ignca38121`、`vol4_1960_dli`、`vol5_1941_ignca38122`、`vol5_1959_dli`、`vol6_1941_ignca38123`、`vol7_1958_ignca38124`、`vol8_1958_ignca38125`）；登记的 40 本 `yes` 全部实测 `yes`，抽样字数 5 542–16 625。
2. **`pages` 与实测 `pdf_pages`：50/50 一致**，无登记笔误。
3. **"yes" 名不副实之四本**（登记无错，但不宜当全文源）——全文逐页扫描后仍留大量缺字页：
   * `vol1_1923_umich-39015004052919` 697/882＝79.0%（缺 185 页，大段 162–180、549–574、636–660、762–782、818–833）
   * `vol1_1923_umich-39015019194565` 733/894＝82.0%（缺 161 页，大段 1–13、206–225、303–315、709–735、853–876）
   * `vol2_1923_umich-39015019175507` 849/1056＝80.4%（缺 207 页，大段 174–187、254–271、315–335、520–545、830–864、937–990）
   * `vol6_1941_osu-32435027039791` 577/796＝72.5%（缺 219 页，大段 294–330、391–405、605–613、769–781）
   这四本与底本 als PDFKit 重包件，缺字形态一致（详见 §5 的成因观察）。
4. **`image_px_width` 不可直接对比**：本报告记的是"抽样页图像最大宽度"，登记值多取某代表页，故常见实测偏大（如 `vol1_1923_umich-39015004052919` 登记 3105 / 实测 3426；`vol1_1923_bedrosian` 登记 3272 / 实测 3280）。**不是矛盾**，勿据此改写登记。
5. **`producer` 与文本层强相关**（本次新增的可用规律）：12 本无字者 Producer 只有三种——`libtiff / tiff2pdf - 20100615`（4）、`Adobe Acrobat 9.0 Image Conversion Plug-in`（6）、`macOS Version 10.16 Quartz PDFContext`（2）；46 本有字者 Producer 为 `PDFKit`（9）、`Internet Archive PDF *`（29）、`LuraDocument`（5）、`Google Books`（2）、`ABBYY FineReader 8.0`（1）。后续入库可先看 Producer 预判。

## 5. 8 本底本结论（逐本）

| 卷 | 底本 | PDF 页 | 文本层 | 有字页 | 缺字页 | `page_label_start` | 判读 |
| --- | --- | ---: | --- | ---: | ---: | ---: | --- |
| I | `vol1_1923_umich` | 886 | **yes** | 738（83.3%） | 148 | 46 | 有 OCR 层，但缺字集中在章节首页与插图页；可直接抽字，缺页须补 OCR |
| II | `vol2_1923_dli` | 1054 | **no** | 0 | 1054 | — | 纯图像（`libtiff/tiff2pdf`），必须 OCR 或改用对校 |
| III | `vol3_1934_osu` | 870 | **yes** | 698（80.2%） | 172 | 32 | 有 OCR 层；索引区（PDF 769–869）呈"隔页缺字"，索引核对不可依赖文字层 |
| IV | `vol4_1934_spread` | 393 | **yes** | 391（99.5%） | 2 | —（对开） | ABBYY OCR，覆盖率最高；但 1 PDF 页＝2 印页、文字按整页混排，抽文须按左右半栏切分 |
| V | `vol5_1941_osu` | 728 | **yes** | 643（88.3%） | 85 | 28 | 有 OCR 层；大段缺口 229–250、581–585、716–722 |
| VI | `vol6_arlima` | 796 | **no** | 0 | 796 | — | 纯图像（`macOS Quartz` 重包，疑经 PDF 重制丢层），必须 OCR 或改用对校 |
| VII | `vol7_1958_osu` | 720 | **yes** | 628（87.2%） | 92 | 16 | 有 OCR 层；缺口 3–8、24–37、210–221、712–719，索引区同样隔页缺字 |
| VIII | `vol8_1958_osu` | 824 | **yes** | 608（73.8%） | 216 | 12 | 有 OCR 层，但缺字最多（86–105、202–217、301–318、693–711 等）；索引区隔页缺字 |

**明确回答"8 本底本里哪几本自带文本层"**：**6 本**——`vol1_1923_umich`、`vol3_1934_osu`、`vol4_1934_spread`、`vol5_1941_osu`、`vol7_1958_osu`、`vol8_1958_osu`；**无文本层 2 本**——`vol2_1923_dli`、`vol6_arlima`。6 本有字底本合计 4 421 页，其中 715 页（16.2%）无字。

### 底本缺字段（仅列 ≥5 页连续段）

* `vol1_1923_umich`：71–91、138–148、222–236、292–299、337–341、375–380、417–422、504–512、568–585、684–700、775–781、882–886（另有多处 1–4 页零散缺口，合计 148 页）
* `vol3_1934_osu`：91–109、177–187、238–243、352–357、408–413、489–509、558–563、604–609、864–869（索引区 769–869 为隔页单页缺字）
* `vol4_1934_spread`：无 ≥5 页段（仅第 317、363 页无字，为图版）
* `vol5_1941_osu`：229–250、581–585、716–722（索引区 595–713 多隔页单页缺字）
* `vol7_1958_osu`：3–8、24–37、210–221、712–719（索引区 603–701 多隔页单页缺字）
* `vol8_1958_osu`：86–105、202–217、272–276、301–318、369–374、413–418、465–469、508–512、562–566、617–623、693–711（索引区 585–795 多隔页单页缺字）

### 成因观察（供 K1 后续参考，非结论）

* 缺字页**都仍有整页扫描图**（抽查 `vol3` p800、`vol7` p650 有字；`vol1` p80、`vol5` p240、`vol8` p210/p700 无字但 `imgs=1`），所以缺字是 **OCR 文字层缺口**，不是空白页。
* 5 本 `PDFKit` 底本 CreationDate 均为 2026-12-18/19（本机重包件的元数据），文字层是从上游 HathiTrust PDF 继承下来的；`vol2` DLI（`libtiff/tiff2pdf`）、`vol6` arlima（`macOS Quartz`）为纯图像。
* 索引区"隔页缺字"（单数 PDF 页空、偶数页有字）在卷 3/5/7/8 均出现，量与索引页数相当；正文区的整段缺口多落在章节首页（图版/花体字）或整页插图处——OCR 引擎对这类版面的失败模式一致。

## 6. 交叉复核与失败清单

**失败 / 无法打开 / 加密 / 需口令：无（0 本）。** 58 个 `file` 路径全部存在且可读（含 `_sources/alt/volN/` 下的 50 本）。

`pdftotext`（poppler）独立复核 5 页，与 PyMuPDF 判定一一吻合：

```
pdftotext -f 80  -l 80  -q _sources/vol1_1923_umich.pdf -                  → 空（缺口真实）
pdftotext -f 210 -l 210 -q _sources/vol8_1958_osu.pdf -                    → 空（缺口真实）
pdftotext -f 2   -l 2   -q _sources/vol2_1923_dli.pdf -                    → 空（纯图像）
pdftotext -f 20  -l 20  -q _sources/vol4_1934_spread.pdf -                 → 4831 字节（有字）
pdftotext -f 313 -l 313 -q _sources/alt/vol1/vol1_1923_umich-39015019194565.pdf - → 空（隔页缺口真实）
```

## 7. 耗时

| 阶段 | 内容 | 用时 |
| --- | --- | ---: |
| pass 1 | 58 本元数据 + 11 页抽样 + 私用区/替换字符计数 | 21.5 s |
| pass 2 | 58 本 24 页覆盖抽样 | 22.4 s |
| pass 3 | 8 本底本全文逐页扫描（共 6 271 页）+ 页标签反推 | 73.8 s |
| pass 4 | 页标签解析 + 文字质量 + 4 本对校全文扫描（3 628 页） | 37.7 s |
| **合计** | 只读探测主体 | **155.4 s** |

（本机 Windows 11 / Python 3.15.3 / PyMuPDF 2.2 (MuPDF 1.28.6)，单线程，SSD；不含命令起草与两次 shell 引号失败的排错时间。）

## 8. 对 K1 的可用性提示

1. **可直接抽文本（需接受缺页）**：卷 1（83.3%）、卷 3（80.2%）、卷 5（88.3%）、卷 7（87.2%）、卷 8（73.8%）。抽出后必须按缺字页清单打洞，不能当作连续全文。
2. **卷 4 可用但需切栏**：393 对开页＝786 印页，文字按整页混排；`page_label_start` 不适用，套 baseline 的对开公式（左半＝2s−18，右半＝2s−17）。
3. **卷 2、卷 6 底本不可抽字**：优先用对校 `vol2_1923_bedrosian`（抽样 96%，Google Books OCR）与 `vol6_1941_zl-3b0ba1ff`（抽样 92%，IA PDF），或对底本做 OCR 补齐。
4. **索引/附录核对**：底本卷 3/5/7/8 索引区有系统性隔页缺字，索引类核对应改用 IA 对校本（如 `vol3_1934_zl-804aec2b`、`vol7_1958_zl-31471eed`）。
5. **页标签起点可直接复用**：`page_label_start` 46/32/28/16/12 已用"正文页码 + 印刷页数反算"双重校验（§2），可作为 K1 页码换算的输入；卷 4 与卷 2/6 留空。

## 9. 附：探测命令（可复现）

> 说明：本机 bash（Git Bash）对超长 heredoc 会被工具层截断（实测 1.5 KB 以上报 `unexpected EOF`），故实际以 PowerShell here-string 传入 python 标准输入：`@' ... '@ | python -`（先设 `$OutputEncoding = [System.Text.UTF8Encoding]::new($false)` 避免 BOM）。与 bash 下 `python - <<'PY' ... PY` 等价，输入字节完全相同。以下为实际执行的代码。

**A. 主探测（元数据 + 11 页抽样，pass 1）**

```python
import pymupdf, json, os, re, time, statistics
ROOT=r"C:\Users\ykla\Documents\GitHub\thorndike-history-of-magic"; os.chdir(ROOT)
BAD=re.compile("[\ue000-\uf8ff\ufffd]")
B=json.load(open("baseline/sources.json",encoding="utf-8"))
A=json.load(open("baseline/alt-sources.json",encoding="utf-8"))
items=[]
for v in B["volumes"]:
    w=v["witness"]; items.append(dict(volume=v["volume"],role="base",file=w["file"],copy_id=os.path.splitext(os.path.basename(w["file"]))[0],reg=None,reg_pages=w.get("pdf_pages"),reg_px=None))
for c in A["copies"]:
    f="_sources/"+c["file"]; items.append(dict(volume=c["volume"],role="alt",file=f,copy_id=os.path.splitext(os.path.basename(f))[0],reg=c.get("text_layer"),reg_pages=c.get("pages"),reg_px=c.get("image_px_width")))
out=[]
for it in items:
    p=it["file"]; rec=dict(it)
    d=pymupdf.open(p); n=d.page_count; md=d.metadata or {}
    rec["producer"]=(md.get("producer") or "").strip(); rec["creator"]=(md.get("creator") or "").strip()
    fr=[0,1]+[min(n-1,max(0,int(n*f))) for f in (0.06,0.2,0.35,0.5,0.65,0.8,0.94)]+[n-2,n-1]
    pages=sorted({x for x in fr if 0<=x<n}); per=[]; widest=0; land=0; imgp=0
    for pi in pages:
        pg=d[pi]; tx=pg.get_text(); ns=len("".join(tx.split())); bad=len(BAD.findall(tx))
        imgs=pg.get_images(full=True)
        if imgs:
            imgp+=1; w=max(im[2] for im in imgs); h=max(im[3] for im in imgs); widest=max(widest,w)
            if w/h>1.15: land+=1
        per.append([pi,ns,bad])
    rec.update(pdf_pages=n,per_page=per,image_px_width=widest or None,chars_sampled=sum(x[1] for x in per),
               bad_chars=sum(x[2] for x in per),landscape_share=round(land/max(1,imgp),2),n_pages_sampled=len(per))
    try: rec["page_labels"]=d.get_page_labels()
    except Exception: rec["page_labels"]=None
    out.append(rec)
```

**B. 24 页覆盖抽样（pass 2，重点抓逐页缺口）**

```python
idx=[0,1]
for f in (0.08,0.28,0.48,0.68,0.88):
    s=min(n-4,max(2,int(n*f))); idx+=[s,s+1,s+2,s+3]
idx+=[n-2,n-1]
pages=sorted({x for x in idx if 0<=x<n}); cov=[]
for pi in pages:
    tx=d[pi].get_text(); ns=len("".join(tx.split())); has_img=bool(d[pi].get_images(full=True))
    cov.append(1 if ns>=100 else 0)   # ns<100 且 has_img → OCR 缺口；ns<100 且无图 → 空白页
coverage=round(sum(cov)/len(cov),2)
```

**C. 底本全文逐页扫描 + 页标签反推（pass 3）**

```python
NUM=re.compile(r"^[\(\[]?\s*(\d{1,4})\s*[\)\].]*$")
cnt=[len("".join(d[i].get_text().split())) for i in range(n)]      # 逐页非空白字符
tl=[[a,b] for a,b in _merge_ranges(cnt, th=100)]                    # 连续缺字段（1-based）
ev=[]
for pi in [int(n*f) for f in (0.15,0.25,0.35,0.45,0.55,0.65,0.75,0.85)]:
    lines=[l.strip() for l in d[pi].get_text().splitlines() if l.strip()]
    for l in lines[:2]+lines[-2:]:
        m=NUM.match(l)
        if m and 1<=int(m.group(1))<=1200: ev.append([pi+1,int(m.group(1)),pi+1-int(m.group(1))])
offs=[e[2] for e in ev]; best,agree=_mode_within_1(offs)            # ≥3/8 一致才采用
page_label_start = best                                             # 0-based：承载印页 1 的 PDF 页
```

**D. 页标签解析、文字质量、4 本对校全文扫描（pass 4）**

```python
def labels_pls(d):                       # 内建 page label：style=D 时 startpage-(firstpagenum-1)
    lb=d.get_page_labels()
    dec=[r for r in lb if r.get("style")=="D"]
    return dec[-1]["startpage"]-(dec[-1]["firstpagenum"]-1)
# 文字质量：取 11 页抽样中 >=500 字的 3 页，算 ascii_letter_ratio 与 stopword_per_1k
#   STOP = the/of/and/to/in/a/is/that/for/it/as/was/with/be/by/on/not/he/this/are/or/his/from/at/which/but/have/an/they
# 4 本对校（vol1_1923_umich-39015004052919、vol1_1923_umich-39015019194565、
#          vol2_1923_umich-39015019175507、vol6_1941_osu-32435027039791）用 C 的逐页扫描取精确覆盖率
```

**E. `pdftotext` 交叉复核**：见 §6 五条命令，逐页 `-f/-l` 单页读取，`| wc -c` 判空（1 字节＝仅换行）。
