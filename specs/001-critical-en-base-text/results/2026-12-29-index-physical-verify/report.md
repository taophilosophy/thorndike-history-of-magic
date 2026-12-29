# 卷末索引物理存在实测（卷三、卷四、卷六）

* 日期：2026-12-29
* 依据：ADR-0162 决策 2（`unlisted_indices` 登记）；用户 2026-12-29“先核查物理书目录再讨论2”
* 方法：以 `_sources/clean/` 活动渲染正本逐页渲染页眉带（顶部 11.5%～14%），由 OCR 子代理逐条读页眉标题与页码；跨页边界再以整页图复核。**页图直读，未使用 PDF 文本层、未使用本机 OCR 引擎**（`rules/00-book-project.md` §2）。
* 图件：`state/index-ocr/`（运行态，不入库）。卷三 `v3-01…08.png`；卷四 `v4-01…08.png`（左右半页分别成条）；卷六 `v6a-01…04.png`、`v6b-01…05.png`；标题页复核 `TP_v3_*.png`、`TP_v4_*.png`、`TP_v6_*.png`。

## 1 结论：三卷各三本索引，初印本实体皆有

**卷三**（底本 `vol3_1934_osu`）

* GENERAL INDEX：标题页 PDF 807（无页码）；正文 776–810（PDF 808–842）。
* INDEX OF MANUSCRIPTS：标题页 PDF 843（无页码）；正文 812–817（PDF 844–849）。
* INDEX OF INCIPITS：标题页 PDF 850（无页码）；正文 819–827（PDF 851–859）。

**卷四**（底本 `vol4_1934_spread`，对开扫描，左右半页分别计）

* GENERAL INDEX：标题页 364R（无页码）；正文 712–753（PDF 365L–385R）。
* INDEX OF MANUSCRIPTS：标题页 386L（无页码）；正文 755–758（PDF 386R–388L）。
* INDEX OF INCIPITS：标题页与正文首页同在 389L；正文 760–767（PDF 389L–392R）。
* ERRATA AND ADDENDA：PDF 393R，无页码（详见 §2 第 4 条）。

**卷六**（底本 `vol6_arlima`）

* GENERAL INDEX：标题页 PDF 639（无页码）；正文 616–761（PDF 640–785）。
* INDEX OF MANUSCRIPTS：标题页 PDF 786（无页码）；正文 763–764（PDF 787–788）。
* INDEX OF INCIPITS：标题页 PDF 789（无页码）；正文 766（PDF 790）。

**无 BIBLIOGRAPHICAL INDEX**：三卷实体书均无此索引（上一轮登记的“卷三 BIBLIOGRAPHICAL INDEX 待确认”为误列，已撤销）。

## 2 关键结构性事实

1. **三卷的印刷 CONTENTS 均未列索引**：卷三末条止于附录 38（p.771，PDF 803）、卷四末条止于附录 62（p.703，PDF 360R）、卷六末条止于 APPENDIX 6（p.612，PDF 636）。
2. **索引各有一张独立标题页，初印本上不印页码**：卷三 PDF 807／843／850，卷四 364R／386L／389L，卷六 639／786／789；标题页只印索引名（卷六 GENERAL INDEX 标题页另有 Gratarolo 引语），页码从次页起计。
3. **后印本把标题页计入页码并列入 CONTENTS**：卷六 4 本后印（`vol6_1941_ignca38123`、`vol6_1941_zl-effb2b4e`、`vol6_1941_zl-f53c1ccb`、`vol6_1941_zl-fda0694d`）目录列 `GENERAL INDEX` 615、`INDEX OF MANUSCRIPTS` 762、`INDEX OF INCIPITS` 765，正是三张标题页在**计入页码体系**下的编号（初印本正文起页 616／763／766 各减 1）。故后印目录所列三条**不是后印新增结构**，而是初印本就存在、初印 CONTENTS 漏列、后印补列入目录并给标题页编号。
4. **卷四末另有 `ERRATA AND ADDENDA`**（PDF 393R，卷四排印不分左右页，右半即为该页整页；标题下 `VOLUME IV`，正文首条 `p. 23-24 Rather there are two texts with the title, Elucidatio testamenti…`），无页码，亦未列于卷四 CONTENTS。属卷四独有的勘误附录，与索引并列登记。
5. **卷八只有两本索引**（GENERAL INDEX 758–806／PDF 770–818，INDEX OF MANUSCRIPTS 808／PDF 820 起），其 CONTENTS 亦只列此两条（639、807）；卷八无 INDEX OF INCIPITS。此为原书实况，非漏列。
6. **卷五、卷七实体书无卷末索引**：卷五正文止于 APPENDIX 3 p.695（PDF 723），其后为空白与馆藏标记页；卷五 1959 后印本同（止于 p.695，PDF 722）。卷七正文止于 p.695（PDF 711），其后 9 页全空白。两卷的印刷 CONTENTS 亦未列索引，三者一致。

## 3 与既有台账的差异

* `unlisted_indices` 原 6 条中，卷三 `BIBLIOGRAPHICAL INDEX`（`first_printed_page=null`）应删；卷三 INDEX OF MANUSCRIPTS／INDEX OF INCIPITS 起始页由 null 补齐。
* 卷四原只登记 GENERAL INDEX（印刷 724／PDF 371）；实测**印刷 724 是正文中页**，索引正文起于 712（PDF 365L），标题页 364R。原登记须更正，并补 MISS／INCIPITS／ERRATA AND ADDENDA。
* 卷六原登记 GENERAL INDEX 755／PDF 779、MISS 764／PDF 786，均误：755 为索引正文中页，标题页 639、正文起 616／PDF 640；MISS 标题页 786、正文起 763／PDF 787。INCIPITS 初印实有（标题页 789、正文 766／PDF 790），原 `open_items` 该项可销。
* `later_printing_indices` 三条页码 615／762／765 经此实测得到机制解释：为标题页计入页码后的编号；是否升格入结构仍待用户裁定（用户已指示“先核查再讨论”）。
