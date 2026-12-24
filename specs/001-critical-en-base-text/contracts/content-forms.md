# 内容形态机读契约（content.jsonl／characters.jsonl／manifest，001-L1）

* 状态：生效（2026-12-24，001-L1；用户 2026-12-23 D-19 授权执行）
* 上位：`specs/001-critical-en-base-text/spec.md` §2.3 第 8–14 条、任务书 §1.1 与 `content-forms.md` §1–§9
* 工具：`thorndike content check`（`thorndike-core/src/content.rs`，纯 Rust，禁 `unsafe`，只读）
* 交换机读契约：`content.schema.json`、`characters.schema.json`、`assets-manifest.schema.json`（JSON Schema 2020-12，同目录）
* 边界：本契约只固定机器记录与校验；不承担辨字、裁定、图像解释；不写入 `en/`、`zh/`、台账或资产

## 1 文件与落点

| 文件 | 落点（相对 `--root`） | 说明 |
| ---- | --------------------- | ---- |
| 页级台账 | `baseline/transcription/vol<N>/pages.jsonl` | 既有字段不变；本契约只读 |
| 版式台账 | `baseline/transcription/vol<N>/layout.jsonl` | 增 `content_types`／`content_status`／`content_regions` |
| 内容台账 | `baseline/transcription/vol<N>/content.jsonl` | 一行一个内容对象（表格、图版、公式、化学式、符号串、乐谱） |
| 字符台账 | `baseline/transcription/vol<N>/characters.jsonl` | 一行一个码位（同一码位的字形变体另条） |
| 资产台账 | `en/assets/<Volume_Folder>/manifest.json` | 只登记实际裁切图；`withheld` 可无文件 |
| 裁切图 | `en/assets/<Volume_Folder>/<file>` | PNG；路径相对该目录，不得越出 |

卷文件夹名固定为 `spec.md` §1.1 的八卷名；`Volume_Folder` 与 `en/` 章文件所在目录同名。工具夹具根可指向 `specs/001-critical-en-base-text/results/l1-trial/fixture-root/`，路径规则不变；夹具不等于真实页试金石。

## 2 JSONL 约定

* UTF-8、无 BOM、LF、NFC；一行一个 JSON 对象；文件尾单个换行；空行忽略。
* 每行必须匹配对应 Schema；工具另加强制 §3–§6 的跨字段规则（JSON Schema 无法表达的引用、计数与守恒）。
* 排序不强制；工具按 `(volume, scan_page, content_id)` 稳定读取，输出计数确定。
* 未知字段一律报 `E_CONTENT_FIELD`；新增字段须先改本契约与 Schema。

## 3 `layout.jsonl` 增项

每页在原字段之外必须含：

| 字段 | 类型 | 必填 | 取值／说明 |
| ---- | ---- | ---- | ---------- |
| `content_types` | array<string> | 是 | `table`／`figure`／`formula`／`chemical`／`symbol_run`／`music`；无内容形态页为空数组 |
| `content_status` | string | 是 | `ok`／`pending`／`unclear`／`unrepresentable`／`not_applicable` |
| `content_regions` | array<object> | 是 | 每个内容区域一条；无内容形态页为空数组 |

`content_regions[]` 字段：

| 字段 | 类型 | 必填 | 说明 |
| ---- | ---- | ---- | ---- |
| `region_id` | string | 是 | `c<scan_page>-<两位以上序号>`，页内唯一 |
| `type` | string | 是 | 取 §3 的六类之一 |
| `subtype` | string | 是 | 见 `content-forms.md` 各节；可为空串 |
| `bbox_px` | array<integer> | 是 | `[x0,y0,x1,y1]`，页图像素，`x0<x1`、`y0<y1`、非负 |
| `rotation` | integer | 是 | `0`／`90`／`180`／`270` |
| `reading_order` | integer | 是 | 页内从 0 起，唯一且连续 |
| `caption_ref` | string | 否 | 图注段落／内容 id；无则空串 |
| `content_ref` | string | 否 | 对应 `content.jsonl` 的 `content_id` |
| `asset_ref` | string | 否 | 对应 manifest 的 `asset_id` |
| `status` | string | 是 | `ok`／`pending`／`unclear`／`unrepresentable`／`not_applicable` |
| `notes` | string | 否 | 结构、遮挡、例外说明 |

`text`、`decoration`、`non_original` 不入 `content_types`；纯文字页三者均为空／`not_applicable`。一页可多区域、多类型。

## 4 `content.jsonl` 记录

### 4.1 通用字段

| 字段 | 类型 | 必填 | 说明 |
| ---- | ---- | ---- | ---- |
| `content_id` | string | 是 | `v<卷>-p<印刷页>-c<nn>`；无印刷页 `v<卷>-s<扫描页>-c<nn>` |
| `volume` | integer | 是 | 1–8 |
| `scan_page` | integer | 是 | 1 起 |
| `printed_page` | string | 是 | 印刷页标签，如 `12`／`xii`／`scan.5` |
| `region_id` | string | 是 | 对应 `layout.content_regions` |
| `type` | string | 是 | `table`／`figure`／`formula`／`chemical`／`symbol_run`／`music` |
| `subtype` | string | 是 | 见 `content-forms.md` |
| `render_mode` | string | 是 | `markdown_grid`／`markdown_grid_flat`／`image_link`／`inline_text`／`fixed_width`／`none` |
| `status` | string | 是 | `ok`／`pending`／`unclear`／`unrepresentable`／`missing`／`not_applicable` |
| `languages` | array<string> | 是 | BCP 47；至少 1 项，未知用 `und` |
| `scripts` | array<string> | 是 | ISO 15924 四位字母；至少 1 项 |
| `model` | object | 是 | 按 `type` 取 §4.2 之一 |
| `render_locator` | object | 条件 | 表格必填；`{file, table_index}`，`file` 为章文件相对 `en/` 的路径 |
| `evidence` | array<string> | 是 | 至少 1 条；页图、轮次、台账或报告路径 |
| `notes` | string | 否 | 缺格、例外、待裁说明 |

### 4.2 类型模型

**`table_model`**（`type=table`）：

| 字段 | 类型 | 必填 | 说明 |
| ---- | ---- | ---- | ---- |
| `rows` | integer | 是 | 印刷行数，≥1；不含空表头语法行 |
| `cols` | integer | 是 | 最大列数，≥1 |
| `header_rows` | integer | 是 | 印刷表头行数；`0` 表示无表头 |
| `header_levels` | array<integer> | 否 | 多层表头层级；无则空数组 |
| `cells` | array<object> | 是 | 每个印刷单元格一条；`{r,c,rowspan,colspan,text,cell_kind,cell_lines}` |
| `rules` | string | 否 | `grid`／`none`／`partial`；格线描述 |
| `caption` | string | 否 | 原表题，原样 |
| `notes` | array<string> | 否 | 表注、续表、印刷“continued”等 |
| `page_break` | array<object> | 否 | `{row,col,char_offset,printed_page}`；跨页页锚落点 |

`cells[]`：`r`／`c` 从 0 起；`rowspan`／`colspan` ≥1；`text` 原样（含空串）；`cell_kind` 取 `text`／`blank`／`dash`／`missing`／`diagonal`；`cell_lines` 为原折行数组（无则空）。

**`figure_model`**（`type=figure`／`music`）：

| 字段 | 类型 | 必填 | 说明 |
| ---- | ---- | ---- | ---- |
| `asset_id` | string | 条件 | `status=ok` 且非 `withheld` 时必填 |
| `parts` | array<string> | 否 | 多部件／分段资产 id |
| `labels` | array<string> | 否 | 图内可辨文字，仅检索；不写正文 |
| `technique` | string | 否 | `halftone`／`line_block`／`engraving`／`woodcut`／`photo`／`mixed` |
| `orientation` | string | 否 | `portrait`／`landscape`／`rotated` |
| `foldout` | boolean | 否 | 折页；默认 `false` |
| `caption_relation` | string | 否 | `above`／`below`／`left`／`right`／`facing`／`on_plate` |

**`formula_model`**（`type=formula`）：

| 字段 | 类型 | 必填 | 说明 |
| ---- | ---- | ---- | ---- |
| `printed_form` | string | 是 | 印本线性串；非空 |
| `lines` | array<string> | 否 | 多行原行；无则空 |
| `layout` | string | 是 | `inline`／`display`／`stacked`／`matrix`／`fraction`／`radical`／`sexagesimal`／`astronomical`／`mixed` |
| `operators` | array<string> | 否 | 原运算符字符 |
| `components` | array<string> | 否 | 分量／符号 |
| `figure_positions` | array<object> | 否 | `{text, position}`；`position` 取 `superior`／`inferior`／`baseline` |
| `tex` | string | 否 | 辅助式；只作检索／比对 |
| `auxiliary` | boolean | 否 | `tex` 非空时须为 `true` |

**`chemical_model`**（`type=chemical`）：

| 字段 | 类型 | 必填 | 说明 |
| ---- | ---- | ---- | ---- |
| `printed_form` | string | 是 | 印本原样；非空 |
| `formula_class` | string | 是 | `empirical`／`molecular`／`reaction`／`alchemical`／`recipe`／`abbreviation`／`mixed` |
| `species` | array<string> | 否 | 反应物／产物分组，原序 |
| `elements` | array<string> | 否 | 元素符号，原序、原大小写 |
| `subscripts` | array<string> | 否 | 下标字符或 `baseline` 标记 |
| `charge` | string | 否 | 原电荷写法 |
| `arrow` | string | 否 | 原箭头字符 |
| `conditions` | array<string> | 否 | 箭头上下／左右条件，原序 |
| `figure_positions` | array<object> | 否 | 同 `formula_model` |

**`symbol_model`**（`type=symbol_run`）：

| 字段 | 类型 | 必填 | 说明 |
| ---- | ---- | ---- | ---- |
| `codepoints` | array<string> | 是 | 每个符号 `U+XXXX`；至少 1 项 |
| `glyph_variant` | string | 否 | 字形变体说明 |
| `reading` | string | 是 | 原形串；不解读、不展开 |
| `order` | array<integer> | 否 | 阅读顺序；无则按数组序 |

## 5 `characters.jsonl` 记录

| 字段 | 类型 | 必填 | 说明 |
| ---- | ---- | ---- | ---- |
| `char_id` | string | 是 | `v<卷>-u<XXXX>`；字形变体加 `-v<nn>` |
| `codepoint` | string 或 array<string> | 是 | `U+XXXX`；组合序列用数组 |
| `name` | string | 是 | Unicode 官方名称；非空 |
| `block` | string | 是 | Unicode 区块名；非空 |
| `category` | string | 是 | `letter`／`symbol`／`ligature`／`abbreviation`／`mark`／`numeral`／`punctuation`／`space`／`other` |
| `glyph_variant` | string | 否 | 字形变体说明 |
| `occurrences` | object | 是 | `{count, refs}`；`count`≥1，`refs`≥1 条 |
| `encoded` | boolean | 是 | 是否已编码 |
| `tei_id` | string | 条件 | `encoded=false` 时必填；对应 `<g>`／`<charDecl>` id |
| `translit` | string | 否 | 辅助转写 |
| `expansion` | string | 否 | 缩写展开；辅助 |
| `status` | string | 是 | `ok`／`unclear`／`unencoded` |
| `notes` | string | 否 | — |

码位合法性：标量值 0–10FFFF；禁代理区 `D800–DFFF`、非字符 `FDD0–FDEF` 与 `FFFE`／`FFFF` 结尾、私用区 `E000–F8FF`／`F0000–FFFFD`／`100000–10FFFD`、控制字符 `00–1F`／`7F–9F`、`U+FFFD`。

## 6 `assets-manifest.json`

根对象：`{schema, volume, assets[]}`；`schema` 为 `"content-forms/assets-manifest/1"`，`volume` 为 1–8。`assets[]` 字段：

| 字段 | 类型 | 必填 | 说明 |
| ---- | ---- | ---- | ---- |
| `asset_id` | string | 是 | `v<卷>-p<页>-f<nn>`；折页分段加 `a`／`b` |
| `file` | string | 条件 | 相对 `en/assets/<Volume_Folder>/`；`status=withheld` 可空 |
| `sha256` | string | 条件 | 64 位小写十六进制；`status=ok` 必填 |
| `bytes` | integer | 条件 | `status=ok` 必填且 >0 |
| `pixel_width` | integer | 是 | >0 |
| `pixel_height` | integer | 是 | >0 |
| `crop_box_px` | array<integer> | 是 | `[x0,y0,x1,y1]`，`x0<x1`、`y0<y1` |
| `source_page_px` | array<integer> | 是 | `[w,h]`；裁切框须落在其中 |
| `source_scan_page` | integer | 是 | 1 起 |
| `source_copy_id` | string | 是 | 登记 `copy_id` |
| `rotation` | integer | 是 | `0`／`90`／`180`／`270` |
| `color` | string | 是 | `monochrome`／`grayscale`／`color` |
| `color_profile` | string | 否 | 如 `sRGB`；转换须说明 |
| `caption_printed_page` | string | 否 | 图注所在印刷页 |
| `caption_position` | string | 否 | `above`／`below`／`left`／`right`／`facing`／`on_plate` |
| `caption_text` | string | 否 | 原图注 |
| `labels` | array<string> | 否 | 图内可辨文字 |
| `technique` | string | 否 | 同 `figure_model` |
| `foldout` | boolean | 否 | 默认 `false` |
| `segments` | array<string> | 否 | 折页分段 id |
| `rights` | string | 是 | `pd-cn`／`withheld`／`other` |
| `rights_note` | string | 否 | 来源条款或异议说明 |
| `status` | string | 是 | `ok`／`withheld`／`missing` |

## 7 跨字段规则

1. `layout.content_types` 必须等于 `content_regions` 中 `type` 的去重集合；纯文字页为空数组。
2. `content_status=ok` 时，所有 `content_regions` 的 `status` 必须为 `ok`，且每个非装饰／非原书区域有 `content_ref`，其记录 `status=ok`；`content_status=not_applicable` 时区域为空。
3. 每条 `content.jsonl` 的 `region_id`／`type`／`subtype` 必须与对应 region 一致；`region.content_ref` 必须等于 `content_id`。
4. `table` 必须给 `render_locator`；`table_index` 指向 `en/` 文件中实际存在的表格。`rows` 与 Markdown 数据行数、`cols` 与最大列数、非空单元格文本序列必须守恒；`header_rows=0` 或 `>1` 时 Markdown 表头必须为空；`header_rows=1` 时 Markdown 表头必须等于第一印刷行。
5. `figure`／`music` 的 `asset_id` 必须存在于 manifest；`status=ok` 的资产必须文件存在、哈希与字节一致、裁切框落在 `source_page_px` 内；`pixel_width/height` 与裁切框宽高一致（`rotation=90/270` 时交换）；`withheld` 可无文件但 `rights=withheld`。
6. `formula`／`chemical` 的 `printed_form` 非空；`render_mode` 限 `inline_text`／`fixed_width`；`tex` 非空时 `auxiliary=true`。
7. `symbol_run` 的每个码位必须合法；`reading` 非空。
8. `characters.jsonl` 的码位必须合法；`encoded=false` 必须有 `tei_id`；`status=unencoded` 必须 `encoded=false`。
9. `en/` 中不得出现页锚注释以外的 HTML 标签、TeX `$…$`／`\(…\)`、PUA／控制字符／`U+FFFD`；页锚注释不算。
10. `pages.jsonl` 的 `scan_page`／`printed_page` 必须能被台账引用；内容记录与区域须落在已存在的页。

## 8 命令、输出与退出码

| 命令 | 行为 | `data` 字段 |
| ---- | ---- | ----------- |
| `thorndike content check [--volume <1-8>]` | 只读校验指定卷；未指定时校验存在 `content.jsonl` 的卷；无输入报 `E_INPUT` | `volume`、`pages`、`regions`、`content_records`、`characters`、`assets`、`tables` |
| `thorndike content check --volume 1 --root specs/001-critical-en-base-text/results/l1-trial/fixture-root` | 工具夹具根校验；路径规则同仓库；夹具不等于真实页试金石 | 同上 |

| 退出码 | 含义 |
| ------ | ---- |
| 0 | 通过（可有告警） |
| 1 | 判据违例：`E_CONTENT_JSON`（JSON 解析）、`E_CONTENT_FIELD`（字段／类型／枚举）、`E_CONTENT_REF`（引用／覆盖）、`E_CONTENT_TABLE`（表格守恒）、`E_CONTENT_CHAR`（码位）、`E_CONTENT_ASSET`（资产）、`E_CONTENT_EN`（`en/` 禁止形态）、`E_CONTENT_PAGE`（页引用） |
| 2 | 输入缺失（`E_INPUT`） |
| 3 | 数据／实现错误（`E_DATA`） |

## 9 边界与判据效力

* 本工具只做结构、枚举、引用、计数与码位校验；不判断字、不做 OCR、不解读图像、不裁定异文。
* 机检 0 error 不替代 B／C／D／E 的会话直读与 F 组独立复算；`content_status` 仍由执行者按 `content-forms.md` 判定。
* 任何 Schema／字段变更须同步本契约、三份 Schema、`content-forms.md` 与 `baseline/README.md`，并重跑 L1 试金石。
