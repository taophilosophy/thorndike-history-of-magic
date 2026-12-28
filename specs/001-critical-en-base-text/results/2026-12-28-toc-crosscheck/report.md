# 2026-12-28 全部对校本目录 OCR 与交叉复核（001 目录任务·第二阶段）

* **日期**：2026-12-28
* **状态**：用户 2026-12-28 批准交叉复核；50 对校（237 页）与底本 `baseline/toc.json` 的结构交叉复核已并入 `crosscheck` 字段。2026-12-28 逐条按页图裁定完成：10 组候选中 8 组底本正确（对校 OCR 误读），2 组底本 OCR 误录已回写（卷三第 IV 章题与附录 4 `Arnold`→`Arnald`）。当前 `baseline/toc.json` sha256 `04ad7324609ddc9ed9d8970c4b150b5677375654dd429541790dce7422eb01e2`，204,015 B；上一阶段 5 项结构裁定仍暂缓。
* **范围**：`baseline/sources.json` 8 底本＋`baseline/alt-sources.json` 50 对校本，共 58 本有效扫描件（`_sources/clean/` 为渲染源，无文字层、无水印）。
* **统计**：58 册全部 OCR；底本 8 册前批已做（46 个目录页，见 `results/2026-12-28-toc-ocr/`）；对校本 50 册本轮完成（其中 7 册为此前 3 印次试选批次，43 册本轮新做），对校目录页共 **237** 页；合计 283 页。
* **方式**：OCR 子代理 OCR2–OCR10 直接读 1500px 宽页图（OCR1 图像通道此前不可用，未派）；本阶段只 OCR 结构条目（编/章/前言/节标题/附录/索引），分析提要（synopsis）段落不重复转写；每册原始 TSV 存 `raw/`，逐册页数/行数/哈希见 `checks.txt`。

## 1 发放数量与覆盖

| 卷 | 底本目录页（已做） | 对校本数 | 对校目录页 | 合计册数 |
| -- | -----------------: | -------: | ---------: | -------: |
| I | 4 | 9 | 34 | 10 |
| II | 2 | 13 | 27 | 14 |
| III | 11 | 4 | 44 | 5 |
| IV | 10 半页 | 4 | 40 | 5 |
| V | 10 | 4 | 40 | 5 |
| VI | 7 | 6 | 42 | 7 |
| VII | 1 | 6 | 6 | 7 |
| VIII | 1 | 4 | 4 | 5 |
| **合计** | **46** | **50** | **237** | **58** |

（58 册＝底本 8＋对校 50；目录页合计 46＋237＝283。）

## 2 结构核对结果（与 `baseline/toc.json`）

* 50 本对校 TSV 全部为 7 列、UTF-8 无 BOM、LF；共 2,855 条结构数据行，无坏行。
* 各对校本的主结构章数/附录数与底本一致（无缺章、缺附录、缺索引条目）：
  * 卷一：8 本对校为 72 章（4 页合刊目录，含 BOOK IV–V）；`vol1_1923_bedrosian` 仅 34 章（2 页目录，止于 BOOK III，无 BOOK IV–V）。
  * 卷二：13 本对校均为 38 章（35–72），含 BOOK IV/V、Foreword、章 59/61 节标题、3 索引；`vol2_1929_arlima` 另有 scan 15 额外简目叶（见下）。
  * 卷三：4 本均为 37 章＋附录 1–38。
  * 卷四：4 本均为 30 章（38–67）＋附录 39–62。
  * 卷五：4 本均为 30 章＋附录 1–3。
  * 卷六：6 本均为 18 章（31–48）＋附录 4–6；其中 4 本另列 3 条索引（见下）。
  * 卷七：6 本均为 23 章（1–23）。
  * 卷八：4 本均为 17 章（24–40）＋2 条索引。
* 逐本核对明细与差异元数据：`crosscheck.json`（每本卷、章数、附录数、索引、注数、差异列表、目录页数）。

### 2.1 对校发现的增量结构

1. **卷一 2 页／4 页目录差异**：`vol1_1923_bedrosian` 的 CONTENTS 只有 2 页（pp. v–vi，卷一本体 BOOK I–III 34 章＋3 索引）；其余 8 本卷一对校本为 4 页（pp. v–viii，另含 BOOK IV–V 第 35–72 章与 3 索引）。与底本 `vol1_1923_umich` 4 页一致（`bedrosian` 属少两页的装订/印本形态，不是缺页错误；需在台账按印本形态记录）。
2. **卷二 `vol2_1929_arlima` 的额外简目叶**：其 scan 15 / 印刷页无页码，为单页 `BOOK IV. THE TWELFTH CENTURY` 简目（Chapter 35–50 的另一排印形式，无页码、句末有句点、用同上符号 `"` 代替重复 Chapter；文字与 scan 11 有异，如 38 加 “in Spain”、42 加 “; or, Astrology in England in the Second Half of the Twelfth Century”、40 作 “St.”）。已照录，16 条额外章目单列；未计入主结构比较。
3. **卷六后印本索引条目增加**：`vol6_1941_ignca38123`、`vol6_1941_zl-effb2b4e`、`vol6_1941_zl-f53c1ccb`、`vol6_1941_zl-fda0694d` 四本目录末尾列 `GENERAL INDEX` 615、`INDEX OF MANUSCRIPTS` 762、`INDEX OF INCIPITS` 765 三条；底本 `vol6_arlima` 与 `vol6_1941_osu-32435027039791`、`vol6_1941_zl-3b0ba1ff` 无此三行。属后印次目录增补候选，待裁定是否入 `baseline/toc.json` 的卷末未列/后印索引记录。
4. **卷四 1960 第三印（`vol4_1960_dli`）**：附录 53、58、59、61 的编号后无句点（“53 Raphael…”），已按编号解析，属排印形态差异，不是缺条。

### 2.2 候选文字／页码差异（20 处，待页图裁定）

> 以下均为“底本 toc.json ↔ 某对校本 TSV”的候选差异；可能为不同印次异文，也可能为 OCR 误读，未擅自改 `baseline/toc.json`。请按页图复核后裁定。

| 卷/条目 | 底本 `toc.json` | 对校本读数 | 对校本（label） |
| ------- | --------------- | ---------- | -------------- |
| I 第 7 章题 | `Apuleius of Madaura` | `Apuleius of Madura` | vol1_1923_northeastern, vol1_1923_umich-39015004052919, vol1_1923_umich-39015019194565 |
| I 第 8 章题 | `Apolonius` | `Appollonius` | v1_1929_dli, v1_1929_zl, v1_1947_zl, vol1_1923_bedrosian |
| II 第 68 章题 | `ARNALD OF VILLANOVA` | `ARNOLD OF VILLANOVA` | vol1_1923_bwb-c0abp560, vol1_1923_princeton |
| III 第 4 章题 | `Arnold of Villanova` | `Arnald of Villanova` | v3_1966_zl, vol3_1934_zl-804aec2b, vol3_1960_ignca38120 |
| III 附录 4 | `Arnold of Villanova` | `Arnald of Villanova` | vol3_1934_zl-804aec2b, vol3_1960_ignca38120 |
| III 附录 37 | `Bumbeles` | `Bumbleles` | v3_1966_zl |
| IV 附录 48 | `Georgio Anselmi` | `Giorgio Anselmi` | vol4_1934_zl-6770f786 |
| V 第 14 章页码 | `275` | `275-` | vol5_1959_dli |
| VI 第 37 章题 | `LIBAVIUS` | `LIBIAVIUS` | vol6_1941_ignca38123, vol6_1941_osu-32435027039791 |
| VI 第 47 章题 | `SANCHEZ` / `LUCILIO` | `SAN-CHEZ` / `LUCILLIO` | vol6_1941_zl-f53c1ccb |

全部 20 条原始差异（含逐条上下文）见 `crosscheck.json` 的 `differences`。需特别留意卷三第 4 章、附录 4 与卷六两处的多数对校读数与底本不一致，可能是底本 OCR 误录或印次异文。

### 2.3 逐条按页图裁定（2026-12-28，用户批准后执行）

按页图独立复核（OCR3／OCR4／OCR5；底本页图＋对应对校页图逐张目读原字；读法见 `baseline/toc.json` 的 `crosscheck.adjudication`）：

| # | 卷/条目 | 底本读数 | 页图裁定 | 处置 |
| -- | ------- | -------- | -------- | ---- |
| 1 | I 第 8 章 | `Apollonius` | 底本与 4 对校均 `Apollonius`（单 p）；对校 OCR `Appollonius` 为误读 | 底本正确，不改 |
| 2 | III 第 IV 章 | `Arnold` | 底本与 3 对校图均 `Arnald`；底本系 OCR 误录 | **回写 `Arnald`** |
| 3 | III 附录 37 | `Bumbeles` | 底本与 1966 对校均 `Bumbeles`；对校 OCR `Bumbleles` 为误读 | 底本正确，不改 |
| 4 | II 第 68 章（卷一合刊页 vii–viii） | `ARNALD` | 底本卷二 p.vi 与两对校均 `ARNALD`；对校 OCR `Arnold` 为误读 | 底本正确，不改 |
| 5 | I 第 7 章 | `Madaura` | 底本与 3 对校均 `MADAURA`；对校 OCR `Madura` 为漏字误读 | 底本正确，不改 |
| 6 | III 附录 4 | `Arnold` | 底本与 2 对校图均 `Arnald`；底本系 OCR 误录 | **回写 `Arnald`** |
| 7 | IV 附录 48 | `Georgio` | 底本与 1966 对校均 `Georgio`；对校 OCR `Giorgio` 为误读 | 底本正确，不改 |
| 8 | V 第 14 章页码 | `275` | 底本 `275`；1959 对校 275 后短横为印刷杂迹/残笔，不并入页码 | 底本正确，不改 |
| 9 | VI 第 37 章 | `LIBAVIUS` | 底本与 2 对校均 `LIBAVIUS`；对校 OCR `LIBIAVIUS` 为多 I 误读 | 底本正确，不改 |
| 10 | VI 第 47 章 | `SANCHEZ`／`LUCILIO` | 底本与 f53 对校均 `SAN-` / `CHEZ`（行断词连字符）与 `LUCILIO`（单 L）；对校 OCR `SAN-CHEZ`／`LUCILLIO` 为误读 | 底本正确，不改 |

结果：**2 处底本回写**（卷三第 IV 章题、卷三附录 4 的 `Arnold`→`Arnald`），**8 处底本正确**，无新增版本异文；10 组均已标 `adjudication` 与 `adjudication_evidence`。卷三第 IV 章题回写后，`synopsis` 等不含该词的字段未动。

## 3 与此前 5 项待裁定的关系

* 本阶段只做“所有册 PDF 目录 OCR + 交叉复核”，未改 `baseline/toc.json`、`en/`、`zh/`、`ru/`、工具或规则。
* 上一阶段的 5 项待裁定（卷一 vii–viii 归卷归属、卷三/四/六未列索引、68 附录是否各独立 `.md`、卷八索引落位、卷一第 11 章误印 `II.`）仍待用户确认；本阶段新增两项需裁定：**卷二 arlima 额外简目叶如何登记**、**卷六 4 本后印索引是否补入台账**，以及上述候选差异的裁定。

## 4 产物与回退

* 原始 TSV：`specs/001-critical-en-base-text/results/2026-12-28-toc-crosscheck/raw/`（50 件；另底本 9 件在 `results/2026-12-28-toc-ocr/raw/`）。
* 校验：`checks.txt`（逐本页数、数据行数、SHA-256）；`crosscheck.json`（逐本结构摘要与差异）。
* 页图缓存：`state/toc-alt/pages/`；渲染脚本：`script/render_toc_all.py`、`script/crosscheck_toc.py`（均本地草稿，不入库）。
* 回退：删除 `specs/001-critical-en-base-text/results/2026-12-28-toc-crosscheck/` 与 `state/toc-alt/` 即可撤回本阶段；未触碰既有正文与工具。
