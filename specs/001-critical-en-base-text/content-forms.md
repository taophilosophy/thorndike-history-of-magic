# 001 内容形态适配细则（rev 9，D-19）

* 性质：`ren-wu-shu-001.md` §1.1 的展开与操作细则（原 §1.1–1.9 细则整体移入本文件）；对应 `spec.md` §2.3 第 8–14 条与 R-20–R-26。
* 效力：本文件是任务书 §1.1 的附件，与 §1.1 同等效力；与 `rules/00-book-project.md` 冲突时，以任务书与覆盖层为准。
* 状态：rev 9（2026-12-23）；L1 据此建 JSON Schema 与 `content check`；本文件不执行任务。

## 1 内容形态通则：分类、台账与状态

1. **四原则**：① 印本保真先于现代可读性；② 结构先于文字，先登记区域再转写；③ 不得静默带过、静默改写或静默替代；④ 台账可机检、裁定可追溯。
2. **分类码**（每页 `content_types` 取本表码；一页可多码）：

| 码 | 名称 | 判据 | 主要处置 |
| -- | ---- | ---- | -------- |
| `text` | 纯文字 | 无表、图、式、符号群 | 常规转写 |
| `table` | 表格 | 有行列关系、格线或空白列位 | §2 |
| `figure` | 图像／图版 | 插图、版画、照片、书影、地图、图表、图示、占星盘、符印、折页图 | §3 |
| `formula` | 数学公式 | 运算符、关系符、分数、根式、上下标、度量算式 | §4 |
| `chemical` | 化学式／反应式 | 元素符号、分子式、反应箭头；结构式归 `figure` | §5 |
| `symbol_run` | 符号串 | 行星符、黄道符、相位符、炼金符、缩写符、计量符等成组出现 | §6 |
| `music` | 乐谱 | 五线谱、纽姆谱或其它记谱 | 按 `figure`，只录题注 |
| `decoration` | 装饰 | 花饰、版头、尾饰、首字母、出版社标记 | 不入正文，仅 `layout` |
| `non_original` | 非原书 | 藏书票、馆藏章、条码、水印、铅笔注、贴签 | 不入正文，记遮挡 |
| `other` | 未分类 | 不能归入以上 | 停页请示，不得标 `ok` |

**`layout.jsonl` 增项**（逐页）：

| 字段 | 类型 | 说明 |
| ---- | ---- | ---- |
| `content_types` | array | 本页内容形态码；纯文字页为空数组 |
| `content_status` | enum | `ok`／`pending`／`unclear`／`unrepresentable`／`not_applicable` |
| `content_regions` | array | 每区含 `region_id`（`c<scan_page>-<nn>`）、`type`、`subtype`、`bbox_px`、`rotation`、`reading_order`、`caption_ref`、`content_ref`、`asset_ref`、`status`、`notes` |

**`content.jsonl` 通用字段**（逐副本中间产物与逐卷最终台账同构）：

| 字段 | 说明 |
| ---- | ---- |
| `content_id` | `v<卷>-p<印刷页>-c<nn>`；无印刷页用 `s<scan>` |
| `type`／`subtype` | 取 §1 第 2 条与各节子型 |
| `region_id` | 对应 `layout.jsonl` 的 `content_regions` |
| `render_mode` | `markdown_grid`／`markdown_grid_flat`／`image_link`／`inline_text`／`fixed_width`／`none` |
| `status` | `ok`／`pending`／`unclear`／`unrepresentable`／`missing`／`not_applicable` |
| `languages`／`scripts` | BCP 47／ISO 15924 |
| `model` | 类型模型对象（`table_model`／`formula_model`／`chemical_model`／`figure_model`／`symbol_model`） |
| `evidence` | 页图位置、轮次、裁定或待裁编号 |
| `notes` | 结构、例外与缺口说明 |

**`characters.jsonl` 字段**（逐卷每个码位一条；同一码位的不同字形变体另条）：

| 字段 | 说明 |
| ---- | ---- |
| `char_id` | `v<卷>-u<XXXX>`；字形变体加 `-v<nn>` |
| `codepoint` | `U+XXXX`；组合序列用数组 |
| `name` | Unicode 官方名称 |
| `block` | Unicode 区块 |
| `category` | `letter`／`symbol`／`ligature`／`abbreviation`／`mark`／`numeral`／`punctuation`／`space`／`other` |
| `glyph_variant` | 字形变体说明（可选） |
| `occurrences` | 计数与代表位置（页／段／`content_id`） |
| `encoded` | 是否已编码 |
| `tei_id` | `<g>`／`<charDecl>` id；未编码时必填 |
| `translit`／`expansion` | 辅助转写／缩写展开（不得替代原文） |
| `status` | `ok`／`unclear`／`unencoded` |

**资产 manifest**（`en/assets/<volume>/manifest.json`）：每图一条，含 `asset_id`、`file`、`sha256`、`bytes`、`pixel_width`／`pixel_height`、`crop_box_px`、`source_scan_page`／`source_copy_id`、`rotation`、`color`／`color_profile`、`caption_printed_page`／`caption_position`、`foldout`／`segments`、`rights`（`pd-cn`／`withheld`／`other`）、`status`（`ok`／`withheld`／`missing`）。

**状态分记**：`pages.jsonl.status` 只述文字辨读；`layout.content_status` 述内容形态完成度。含内容形态的页面须两者均 `ok` 方可进入 E；`content_status=pending` 不得以页级 `ok` 掩盖。`content_status=unclear` 入 D 组与 `baseline/errata/`；`unrepresentable` 入 §9 升级清单，不按文字异文处理；两者均不得静默带过。

**未分类与缺口**：出现本表不能覆盖的内容形态，记 `other`＋描述，页面 `content_status=pending`，停页请示；不得先按最相近类型处理再改。

## 2 表格（R-21）

1. **分级**：`T0` 简单矩形、单行单元格；`T1` 跨行／跨列或多层表头；`T2` 跨页；`T3` 旋转、极宽、多行单元格或格线极弱；`T4` 非表（目录、索引、列表、无行列关系的平行栏）。分级只用于处置强度，不改变“一律 Markdown 表”的呈现规则。
2. **结构正本**：TEI P5 §15.1 `<table>`／`<row>`／`<cell>`；`table_model` 记 `rows`、`cols`、`header_rows`、`header_levels`、`cells[]`（`r`、`c`、`rowspan`、`colspan`、`text`、`cell_kind`、`cell_lines`）、`rules`、`caption`、`notes`、`page_break`。
3. **呈现**：`en/` 一律 Markdown 表，`render_mode` 取 `markdown_grid`（T0）或 `markdown_grid_flat`（T1／T3）；不得改用 HTML 表、定宽块或图片来代替可转写的表。
4. **表头**：有单行印刷表头→用该行作 Markdown 表头，`header_rows=1`；无表头→空表头行（`|  |  |`）＋分隔行，`header_rows=0`，**不得把首行数据提升为表头**；多层表头→空表头行＋全部印刷表头行作正文行，`header_rows=n`、`header_levels` 记层级；空表头行只为语法需要，不计入 `table_model.rows`。
5. **跨行跨列**：内容置于左上单元格；被跨单元格留空；`rowspan`／`colspan` 只入 `table_model`；不得重复内容、不得用符号占位、不得拆成多表。
6. **单元格文本**：保留原拼写、标点、数字、单位与大小写；`|` 转义为 `\|`；单元格内折行合并为一个空格，原折行存 `cell_lines`；T0／T1／T3 的 `en/` 单元格均为单行文本。单元格内含列表、图版或非文本块时，不得硬塞；单行公式按 §4 第 9 条处理，多行公式按 `other`／挂起处理，并在 `notes` 说明。
7. **空格与缺格**：空白、破折号、缺格、斜线格按原样分别记 `cell_kind`（`blank`／`dash`／`missing`／`diagonal`）；不得以 `—`、`N/A`、`0` 或空格互代。
8. **跨页**：保持**单张** Markdown 表；页锚 `<!-- p.N -->` 内联在跨页单元格词界（页首行落首格、页末落末格），`page_break` 记 `row`／`col`／`char_offset`；不得拆表、重复表头、加“续表”文字或把页锚移到表外。表格外的页界仍按 `rules/00-book-project.md` §2.4。
9. **表题与表注**：表题（`Table I`／`TABLE 1`）按原位置作普通段落，不加标题层级、不改编号；表注紧随表后，保留原标记与顺序，不并入脚注；原书排作脚注者按脚注处理。跨页表的印刷“continued”字样照录，不另造。
10. **旋转、极宽与并排**：按阅读方向转写；`rotation` 记 90／180／270；极宽表用全部列，不加行内换行；并排两表按阅读顺序分别登记、分别成表，`adjacent_to` 记邻接；不得把并排表合成一张虚构表。
11. **嵌套与表内图**：表内再嵌表、表内插图、表内结构式不得压平或改写；按 `other`／`figure` 处理并停页请示；可辨的文字仍可入 `notes`，不得冒充表单元格。
12. **非表**：目录、索引、列表、无行列关系的平行栏用 `toc`／`index`／`list`／`text`，保留顺序与页参；不得为“看起来像表”而强作 Markdown 表。
13. **守恒**：`table_model` 的行数、列数、单元格数与 `en/` Markdown 表的行／列／单元格数须可复算；任何补行、补列、重复表头、空表头误用均计门禁错误。

## 3 图像与其他媒体（R-22）

1. **子型**：`plate`（整页图版）、`illustration`（文内插图）、`map`、`chart`、`diagram`、`horoscope`（占星盘）、`sigil`（符印）、`facsimile`（书影）、`portrait`、`title_page`、`foldout`（折页）、`color_plate`、`halftone`、`line_block`、`engraving`、`woodcut`、`music`、`mixed`。
2. **只裁原图**：从页图原像素裁切，禁重绘、生成式补绘、去网、上采样、插值放大、透视矫正、静默调色；允许 0／90／180／270 旋转（只记元数据，不旋转像素）；必要色彩管理（如转 sRGB）须在 manifest 记原色彩与转换理由。
3. **裁切框**：整数像素 `[x0,y0,x1,y1]`，落在页图尺寸内；只含图像区，不含页边与图注（图注印在图版内者除外）；折页分段可留少量重叠，`segments` 与 `segment_overlap_px` 记明。
4. **文件**：PNG 无损；原生像素密度；不复用 JPEG 重编码；文件入 `en/assets/<volume>/`，命名 `v<卷>-p<印刷页>-f<nn>.png`（无印刷页用 `s<scan>`；折页分段加 `a`／`b`）；一图一文件，多部件图可多文件并在 `figure_model.parts` 关联。
5. **manifest**：按 §1 第 6 条；另记 `source_render_dpi`、`caption_text`、`labels`（图内可辨文字，仅检索用）、`technique`、`rights_note`。`figure_model` 记 `parts`、`labels`、`technique`、`orientation`、`foldout`、`caption_relation`。
6. **`en/` 呈现**：在原位置写 `![](../assets/<volume>/<file>)`（相对于章文件的 `en/assets/<volume>/`），空 alt，不写描述性文字；图注按印本位置紧随图前或图后，原样转录；不得把图注改写成说明、不得补“plate”类字样。
7. **图注与跨页**：图注印在对面页或隔页者，留在原印刷页并记 `caption_printed_page`、`caption_position`；不跨页搬移；图版本身跨页者按印本分成两图或两段，不拼接。
8. **图内文字**：图内标签、刻度、地名、化学元素符号只记 `labels` 供检索，不写入正文；图内若有独立印刷图注，按图注转录；不得把图内文字冒充正文。
9. **色彩与网纹**：彩色图版记 `color` 与色彩管理；黑白网纹图不得去网、锐化或二值化；线稿与版画保持原像素。
10. **装饰与非原书**：花饰、版头、尾饰、出版社标记、藏书票、馆藏章、条码、水印、贴签、护页纸（tissue guard）、铅笔注、透印、装订遮挡不入正文；`layout` 记位置与遮挡；装饰首字母若属于正文词，按正文转写该词，装饰本身仍只记 `layout`。
11. **权利**：依 `RIGHTS.md`（作者作品在中国境内公有领域）；扫描来源的使用条款另记；权利人异议或体积失控时转 `withheld`，撤图留图注并在 manifest 记原因，不得以重绘图替代。
12. **其他媒体**：本书无音频、视频；若遇微缩胶片框、光盘、网页存档等，按 `other` 停页请示；不得自行定义新类型。

## 4 数学公式（R-23）

1. **子型**：`inline`（行内）、`display`（单行独立）、`stacked`（叠式／多行）、`matrix`（矩阵／行列式）、`fraction`（分数）、`radical`（根式）、`sexagesimal`（度分秒）、`astronomical`（天文算式）、`mixed`。
2. **印本为准**：`formula_model` 记 `printed_form`、`lines[]`、`layout`、`operators[]`、`components[]`、`figure_positions[]`（上标／下标／基线）、`unicode_seq`、`tex`（辅助，可空）、`status`。不得以现代公式重排、补括号、补乘号、补等号或改错。
3. **行内式**：按原字符与顺序写入正文；用 Unicode 数学字符（`−`、`×`、`÷`、`±`、`∓`、`=`、`≠`、`≈`、`≤`、`≥`、`∝`、`∞`、`∑`、`∫`、`√`、`∂`、`∆`、`∠`、`⊥`、`∥`、`°`、`′`、`″`）；印本用连字符者保留连字符，不代以减号；不得加 `$` 或 TeX。
4. **独立式**：单行独立式作独立段落；多行、叠式、矩阵与需保持列位者用 `text` 语言围栏定宽块，块内保留原空格、换行与列位；页锚不得置于围栏内；页界在块间者把块拆为两段并在 `notes` 记明；确在行内者记 `page_break_inside_line` 并请示，不得把页锚塞入围栏。
5. **分数与根式**：印本为叠式分数且线性化会歧义者用定宽块；否则按 `a/b` 原序；不得补括号。根式按 `√`＋被开方数原序；跨行或根号线范围不清者用定宽块或挂起，不补括号、不猜范围。
6. **上下标**：仅当印本为真正上角／下角且 Unicode 有同形码位时映射（数字 `⁰¹²³⁴⁵⁶⁷⁸⁹`／`₀₁₂₃₄₅₆₇₈₉`，正负 `⁺⁻`／`₊₋`，字母只在 Unicode 有同形上／下标码位时用）；印本为基线全高数字者保留基线（如 `H2O` 不改为 `H₂O`）；`en/` 不用 `<sup>`／`<sub>`、不用 `^`／`_`；无同形码位者挂起并记 `figure_positions`。
7. **度分秒**：按 `12° 34′ 56″` 原序与原有空格；不得换算为十进制度，不得改分秒符号。
8. **运算符与编号**：保留原运算符字形、优先级与括号；公式编号（`(1)`、`1.`）照录，不重排、不重编；算式中的原书错误照录，另入 `baseline/errata/`，不得在正文改算。
9. **表格内公式**：单行可入单元格；多行或叠式不得压平，按 `other`／挂起处理并在 `notes` 说明。
10. **辅助 TeX**：`tex` 只作检索／比对辅助，须标 `auxiliary=true`；不得由 `tex` 反向生成 `en/` 文本，不得用 CAS 演算、化简或验算。

## 5 化学式与炼金符号（R-23）

1. **子型**：`empirical`（经验式）、`molecular`（分子式）、`structural`（结构式，归 `figure`）、`reaction`（反应式）、`alchemical`（炼金符号串）、`recipe`（配方计量）、`abbreviation`（药衡／缩写符）、`mixed`。
2. **元素与下标**：按印本元素顺序、大小写、下标、上标、括号、结晶点（`·`／`×`）与电荷转写；不按 Hill 序重排，不补元素、不改系数，不作配平、分子量或当量计算。`chemical_model` 记 `formula_class`、`species`、`elements`、`subscripts`、`charge`、`arrow`、`conditions`、`figure_positions`。
3. **基线／上下标**：印本为基线全高数字者保留基线（`H2O` 不得写成 `H₂O`）；印本为真正下标者用 `₂` 等 Unicode 下标；电荷上标用 `⁺`／`⁻` 与上标数字；无同形码位者挂起。该判断逐处入 `formula_model.figure_positions`。
4. **反应式**：保留原箭头（`→`、`⟶`、`⇌`、`=`）、箭头上下条件与左右物种顺序；不补条件、不推催化剂、不配平、不改箭头方向。
5. **结构式**：线条、环、节点与元素标签按图版处理；`figure_model.labels` 记图内标签供检索；不得转 SMILES／InChI，不得重绘，不得把结构式压成线性式。
6. **炼金符号**：优先 Unicode Alchemical Symbols（U+1F700–U+1F77F）；同形码位不覆盖者用 TEI `<g>`／`<charDecl>`；不得以行星符（☉☽♃♄等）、黄道符或近形字母替代不同炼金符；`glyph_variant` 记字形差异（如带横、带点、套环）。
7. **缩写与药衡**：`℞`、`℔`、`℥`、`℈` 等按原字形；展开（如 `recipe`、`pound`、`ounce`、`scruple`）只入 `characters.jsonl` 的 `expansion`，不入正文。
8. **元素符号与普通缩写**：同形字符串按上下文分类（如 `Pb` 为元素铅或普通缩写）；分类入 `chemical_model`，正文不注解、不翻译。
9. **规范化禁止**：不套 IUPAC 命名、不套现代分子式写法、不把古式“盐／油／精”改写为现代物质名；重印若现代化记号，按 §7 第 4 条逐条裁定。

## 6 特殊字符与文字（R-24）

1. **登记触发**：任何非 ASCII 字符、符号、合字、缩写符、组合标记、RTL 文字、数字变体、特殊空格与控制字符，均须在 `characters.jsonl` 有记录；拉丁变音符按码位登记，不逐词登记。`symbol_model` 记 `codepoints`、`glyph_variant`、`reading`（原形，不解读）、`order`。
2. **码位为准**：`codepoint` 取实际码位，`name` 取 Unicode 官方名称；不得用“看起来像”的字母替换。希腊／拉丁／西里尔近形（Α／A、Ο／O、Μ／M、Н／H 等）须按字形、语言与上下文判定，疑义记 `[?]` 并挂起。
3. **合字与缩写符**：`ﬁ`、`ﬂ`、`ﬀ`、`ﬃ`、`ﬄ`、`Æ`、`Œ`、`ß`、`ſ`、`þ`、`ð`、`ȝ`、`ƿ` 与 `ꝑ`、`ꝓ`、`ꝯ`、`⁊` 等按原字形保留；不得展开为 `fi`／`AE`／`per`／`pro`／`con`／`et`；`ligature_type` 记“单字模合字／双字模拼合”，供 D 组比较。
4. **变音符与组合标记**：保留原形；不删、不改、不拆；拉丁与希腊用 NFC 预组合（若印本为单字模）；希伯来点、阿拉伯元音符、叙利亚点等保留原序，NFC 只作比较键；`raw` 与 `nfc` 并存，NFKC／NFKD 禁用。
5. **RTL 文字**：按逻辑序转写，不做视觉重排；ALTO `BASEDIRECTION="rtl"`；`en/` 不插入 LRM／RLM／LRE 等控制符（确需者须记 `notes` 并逐条批准）；希伯来终形、阿拉伯连写、叙利亚连写按印本。
6. **数字与标点**：罗马数字按字母保留（不换算）；希腊字母数字、希伯来字母数字、阿拉伯—印度数字、旧式数字、上标序数（`1st`／`2nd`）、分数（`½`／`⅓`／`Ⅳ`）、页码与年份按原样；弯引号、撇号、prime／double prime、短横／长横／连字符、省略号、章节号、段落号、`§`、`¶`、`†`、`‡`、`☞` 按原字形，不统一为 ASCII。
7. **空格**：正文用普通空格；仅在表格列位、公式对齐、字距标题等排版有意义处保留特殊空格并在 `layout`／`content` 记 `space_kind`；零宽空格、零宽连字、词连接符、方向控制符不得入 `en/`。
8. **未编码与禁用码位**：Unicode 未编码者用 TEI `<g>`／`<charDecl>`，`en/` 未决前挂起；PUA、代理对、非字符、控制字符、U+FFFD 一律不得入正文；近似码位不得替代。
9. **卷末清点**：每卷 `characters.jsonl` 计非 ASCII 码位数、字形变体数、未编码数与挂起数；与 `content.jsonl`、`layout.content_regions` 对账；未解释差异 0。

## 7 其他特别内容（R-25）

1. **类别与处置**：

| 类别 | 例子 | 处置 |
| ---- | ---- | ---- |
| 折页 | 折页表、折页图、折页地图 | 分段裁切／分表；`foldout=true`、`segments`、阅读顺序；不拼接、不缩略 |
| 图表 | 占星盘、星位图、黄道图 | 按 `figure`；图内文字入 `labels`；不重绘、不转数据表 |
| 幻方／数阵 | 数字方阵、字母方阵 | 有行列关系者按 `table`；纯图形者按 `figure`；不得算和、不得补数 |
| 符印／护符 | 印章、符印、魔法阵、字符环 | 按 `figure`；可辨文字入 `labels`；不得“解释”符号含义 |
| 地图 | 地图、地形图、航线图 | 按 `figure`；`map` 子型；地名入 `labels`；不矢量化 |
| 谱系表 | 家谱、传承表、时间表 | 有行列关系按 `table`；树状图按 `figure` |
| 手稿 sigla | `A`／`B` 等见证本缩写、带上标 | 按 `symbol_run`；上标有 Unicode 同形码位则用，否则 `<g>`／挂起；不展开为全名 |
| 纸盘旋盘（volvelle） | 可旋转纸盘、星盘、计算盘 | 按 `figure`；只录题注与 `labels`；不拆装、不模拟旋转 |
| 平行栏 | 多栏对照、多语并置 | 保留栏序与阅读顺序；`layout` 记栏界；不按单栏重排 |
| 行间注 | 行间译文、行间 gloss | 按原行序转写；`kind=quote`／`caption`；不并入正文句 |
| 乐谱 | 五线谱、纽姆谱 | 按 `figure`；只录题注与 `labels`；不转记谱 |
| 书影 | 手稿页、书名页、版画书影 | 按 `figure`；不得把书影内文字当正文转写 |
| 广告／书目 | 出版社广告、书单、目录页 | 按 `advert`／`index` 转写；是否入 `en/` 由 E 组按用户裁定 |
| 勘误插页 | errata slip、贴页、cancel | 记 `copy_specific`；不并入正文，除非用户逐条批准 |
| 手写批注／印章 | 铅笔注、藏书票、馆藏章、条码 | `non_original`；不入正文，记遮挡 |
| 遮挡／透印 | 装订遮挡、透印、污损、裁切 | `scan_artifact`；只记状况，不据此改字 |

**未分类**：不属于上表者记 `other`＋描述，页面 `content_status=pending`，停页请示；不得先按相近类别处理再改。

**“不可辨”与“不可排印”分离**：文字看不清记 `[unclear]`／`[?]` 并挂起；文字看得清但纯文本不能保真（复杂表、谱表、符印、未编码字）记 `unrepresentable` 并挂起。两者不得混同，不得以“排不出来”删改。

**重印现代化**：重印／再版把合字展开、把古式符号改为现代符号、把旧式公式改写者，逐条比较语义；只有不改变语义的纯排印差异记 `typesetting_only`，改变语义者按 `substantive` 裁定并出注；不得整体套用现代写法。

**书末索引／书目／附录**：仍全量转写与对照；是否作为 `en/` 交付章节按 `spec.md` §3.4 待用户裁定；页锚与台账不因是否入正文而丢失。

## 8 装配、机检与计数

1. **`en/` 允许的形态**：原书文字；`<!-- p.N -->`／`<!-- p.xii -->`／`<!-- scan.N -->`（含表格单元格内页锚）；`[^fn…]` 标记与定义；加粗段落小标题；Markdown 表（空表头、扁平跨度）；`text` 语言围栏定宽块（仅公式）；`![](../assets/<volume>/<file>)` 图版链接；原图注。除此之外不得插入 HTML、TeX、PUA／控制字符或编辑性标记。
2. **页锚**：表格内页锚随单元格词界内联；公式定宽块页锚置于块间，不置围栏内；图版页锚置于图线前或图注前；其余按 `rules/00-book-project.md` §2.4 与 `spec.md` §1.3。
3. **L1 工具校验**：`content check`（命令名以契约为准）至少校验——`layout.content_types` 与 `content_regions` 覆盖；`content.jsonl` 类型必填字段与 `render_mode` 合法；表格行／列／单元格数与 Markdown 表守恒；`characters.jsonl` 码位合法且无 PUA／控制／代理／非字符；资产文件存在（`withheld` 除外）、哈希／字节／裁切框与 manifest 一致、裁切框不越页图、无上采样标记；`en/` 无禁止标签与禁止码位；页锚集合与 `page_break` 一致。
4. **F 组复算**：内容页覆盖率 100%；`other` 为 0 或经批准；表格单元格守恒；图版 manifest 哈希 0 差；未解释符号 0；未编码项均有 `<g>`／`<charDecl>` 或挂起记录；公式／化学式 `printed_form` 100%；`en/` 禁止形态 0。
5. **L 组分工**：L1 契约／Schema／工具／试金石；L2 随 B lane 逐页登记与转写；L3 随 E 装配与资产入库；L4 随 F 复算。L2–L4 不另开批次，但每卷须在 C 前完成 L2 内容登记，在 E9 前完成 L3，在 F5 前完成 L4。
6. **工具纪律**：L1 工具以 Rust 落 `thorndike-core/`，禁 `unsafe`，不新增 Python，不改 `sep-core/`；只做机械校验与投影，不承担辨字、裁定或图像解释。

## 9 试金石与升级

1. **≥4 页试金石**：L1 须选 ≥4 个真实书页，覆盖 ① T1／T3 表格，② 图版／折页或地图，③ 公式或化学式，④ 符号密集页（行星符／炼金符／缩写符／RTL）；每页按 R-17 完成 ≥3 个独立 `ok` 轮次与结构分析。四类不全时扩样至齐全；经普查确认某类不存在者记 `not_applicable` 并附证据，经用户批准后 L1 可按其余类别通过。
2. **试金石产物**：`results/l1-trial/` 下放页图裁片索引、`content.jsonl`、`characters.jsonl`、`manifest.json`、`en/` 预览片段与 `content check` 输出；不写 `en/`、`zh/`、`baseline/transcription/`。
3. **通过判据**：实际存在的类别样本均能按本细则转写与呈现；`content check` 0 error；预览 markdownlint 0 issue；表格单元格、图版哈希、符号码位三类守恒可复算；同一输入两次校验字节一致。
4. **失败即停**：样本不过即停，修契约／工具／细则后重跑；不得带病开 lane，不得以“后续再补”放行。
5. **升级清单**：未编码字、无同形上下标、复杂表嵌套、图版权利、图内文字是否入正文、书末广告／索引是否入 `en/`、重印现代化是否实质性——逐项列候选与证据交用户裁定；未裁前不得写正本。
6. **不替代全量**：试金石只证明规则与工具可行，不替代 B／C／D／E／F 的全量执行与独立复算。
