# 001-K2 disputed 页分类回写与另案销案（2026-12-28）

* **任务**：K2 收口余项——① `disputed` 账无正文页／索引页分类回写；② `unclear` 页复核销案；③ 2 处另案（`vol3_1934_zl-5c157f2b` p0802、`vol4_1934_zl-6770f786` p0283）。
* **输入与依据**：`state/disputed-pages.json`（259 页，38 副本）、`baseline/witnesses/textlayer/<copy_id>/pages.jsonl`、`state/disputed-renders/`（259 张 150 dpi 页图）、`2026-12-25-disputed-visual-review.md`、`state/disputed-full-clean.tsv`（本地拼合）。
* **产物**：`2026-12-28-disputed-disposition.jsonl`（259 行，每页一条；字段 `copy_id`、`scan_page`、`score`、`parity_chars`、`tags`、`page_status`、`page_chars`、`disposition`、`kind`、`note`）。

## 1 分类结果（259 页）

| `disposition` | 数 | 说明 |
| ------------- | -- | ---- |
| `disputed_reviewed_no_missing` | 122 | 2026-12-25 目视复核未见 `missing_line`；低覆盖主因版面复杂／token 切分；不进 `pages.jsonl` 正文、不进 `textlayer-diff` |
| `layout_complex_index` | 71 | `INDEX OF INCIPITS`／`CONTENTS`／索引页，按版面结构单列，不按普通正文段比对 |
| `not_applicable` | 64 | 无正文页：`blank_leaf` 8、`blank_leaf_gray` 1、`blank_leaf_showthrough` 1、`cover_plate` 11、`back_cover` 3、`blank_or_noise` 19、`library_card_pocket` 6、`library_catalog_card` 5、`library_plate` 2、`library_mark_or_plate` 8 |
| `layout_special` | 2 | 2 处另案：p0802 倾斜透印附录（`appendix_tilted_showthrough`）、p0283 90° 旋转拉丁表（`rotated_latin_table`） |

合计 259 页；无 `missing_line` 核定例。

## 2 页图复核与另案销案（4 页）

* `vol3_1934_zl-5c157f2b` p0802：页图确认倾斜并反面透印；对校本 `vol3_1934_osu` 同页为 `APPENDICES` 正文（2039 字），`vol3_1934_zl-804aec2b` 同页同内容；非缺文；按附录结构单列（`layout_special`）。
* `vol4_1934_zl-6770f786` p0283：页图为 90° 旋转的拉丁对照表 `TABULA DE PROPORTIONE ORDINIS UNIVERSORUM`；对校本 `vol4_1934_zl-64265af4` 同页同为该表；按表结构单列（`layout_special`）。
* `vol4_1934_zl-6770f786` p0006：页图仅镜像透印无正文；他本 `vol4_1934_zl-64265af4` 同页 `status=empty`；记 `blank_leaf_showthrough`（`not_applicable`）。
* `vol8_1958_zl-611995c7` p0006：页图均匀灰底无正文；他本 `vol8_1958_osu`、`vol8_1958_zl-b3ff962c` 同页 `status=empty`；记 `blank_leaf_gray`（`not_applicable`）。

## 3 分类口径与限制

* `not_applicable` 由两部分：2026-12-25 报告逐名列名的无正文页 37 条（显式清单沿用报告节 3），以及按页文本馆藏标记／超低字数（`page_chars` ≤ 60）识别的同类页。
* 索引页按页文本出现 `INCIPITS`／`CONTENTS`／`INDICES`／`INDEX OF`／`GENERAL INDEX`／`BIBLIOGRAPHICAL` 判定（71 页）；不按普通正文段比对。
* 本回写只改 disputed 分类台账，不改 `pages.jsonl`、`en/`、`registry.json`；`disputed` 仍只存在于对拍账（契约「`status` 枚举」条）。
* 限制：122 页 `disputed_reviewed_no_missing` 的逐页目视结论来自 2026-12-25 报告（原始子代理逐页回报未单独入库）；本次未逐页重做目视，仅对 4 处 unclear／另案页重新看图与对校本同页文本核对；`witness check` 不校验卷覆盖完整性（契约条 45）之限制照录。
* 复算：`jq -r '.disposition' 2026-12-28-disputed-disposition.jsonl | sort | uniq -c`；259 行、字段齐备、全部为合法 JSONL。
