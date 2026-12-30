# 001-K3 见证本入库与 `text_layer` 补登报告

* 日期：2026-12-24
* 任务：K3 —— 把 K2 已产出的 A 轨页级见证本正式入库 `baseline/witnesses/textlayer/`，建 `registry.json`，并补登两份登记册的 `text_layer` 字段。**不产新数据**：全部内容来自 K1 探测表与 K2 产物，本轮只做归档与登记。
* 口径：探测表 `results/001-k1/2026-12-23-textlayer-probe.json`（58 本，`yes` 46／`no` 12／`garbage` 0）；ADR-0150 条 2.2／2.3／2.4／3.5／7.2，ADR-0152 条 3.4（附表，卷 IV 底本 `not_used`）、条 3.5（体积）、条 3.7（`no-op` 不产副本）。
* 结论一句话：**入册 45 本（＝`text_layer=yes` 46 减卷 IV 底本 1）、39,444 页、86,622,628 字符、98,290,714 B＝93.74 MiB；排除 1 本、跳过 0 本；`sources.json` 补 8 个 `text_layer`、`alt-sources.json` 50/50 已存且与探测逐本一致（0 改动）；三项门禁退出 0。**

---

## 1 结论摘要

| 项 | 结果 |
| --- | --- |
| 探测表 58 本 | `text_layer=yes` **46**、`no` **12**、`garbage` **0**（与 K1 一致，本轮未重探） |
| 入册 | **45 本**（46 `yes` − 1 排除）；`baseline/witnesses/textlayer/<copy_id>/pages.jsonl` 逐本字节复制 |
| 排除 | **1 本**：`vol4_1934_spread`（ADR-0152 条 3.4 附表判 `not_used`，见 §3.1） |
| 跳过 | **0 本**（45 本源 `pages.jsonl` 全部存在且非空；无一处需伪造空见证） |
| 总页／字符 | **39,444 页** / **86,622,628 字符**（页均 2,196 字符） |
| 体积 | `pages.jsonl` 合计 **98,290,714 B＝93.74 MiB**（2,492 B/页＝2.43 KiB/页）；含 `registry.json` 目录共 **98,364,664 B＝93.81 MiB** |
| 页状态 | `ok` **37,708**／`empty` **1,736**／`garbage` **0**（39,444 页全账） |
| registry | `baseline/witnesses/textlayer/registry.json`，45 条＝入册数；标定 `pass` 13／`uncalibrated` 32／`excluded` 内 `not_used` 1；另按 ADR-0150 条 2.2 记 `producer`／`page_label_start`／`strip`／`textfree`（剥离副本哈希） |
| 登记册补登 | `baseline/sources.json` **+8 条** `text_layer`（8/8 卷，既有值冲突 0）；`baseline/alt-sources.json` **+0**（50 本 2026-12-22 已登记，与探测逐本一致，改值 0） |
| 门禁 | `check repo` **0**、`check junk` **0**、`check doc-size` **0**（另跑 `check sources` **0**，证明两份登记仍与 58 本 PDF 自洽） |
| `git status --porcelain baseline/` | `M baseline/sources.json`、`?? baseline/witnesses/textlayer/`（无第三项；`alt-sources.json` 无 diff，理由见 §5.2） |

---

## 2 入册清单（45 本）

### 2.1 按卷

| 卷 | 入册本 | 底本 | 对校 | 页 | 字符 | 字节 | MiB | 含 `calibration=pass` |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| I | 9 | 1 | 8 | 7,968 | 16,474,463 | 18,822,044 | 17.95 | 2 |
| II | 12 | 0 | 12 | 12,644 | 27,688,594 | 31,494,631 | 30.04 | 1 |
| III | 4 | 1 | 3 | 3,468 | 7,760,118 | 8,796,074 | 8.39 | 2 |
| IV | 2 | 0 | 2 | 1,592 | 3,644,522 | 4,123,027 | 3.93 | 1 |
| V | 3 | 1 | 2 | 2,186 | 4,705,285 | 5,338,821 | 5.09 | 2 |
| VI | 5 | 0 | 5 | 3,970 | 9,098,688 | 10,249,549 | 9.77 | 1 |
| VII | 6 | 1 | 5 | 4,320 | 9,729,073 | 10,985,010 | 10.48 | 2 |
| VIII | 4 | 1 | 3 | 3,296 | 7,521,885 | 8,481,558 | 8.09 | 2 |
| **合计** | **45** | **5** | **40** | **39,444** | **86,622,628** | **98,290,714** | **93.74** | **13** |

底本只有 5 本入册的依据：卷 II 底本 `vol2_1923_dli` 与卷 VI 底本 `vol6_arlima` 探测为 `text_layer=no`（1,054＋796 页全空），按 ADR-0150 条 3.6／条 2.4 不产 `pages.jsonl`（`strip=no-op`）；卷 IV 底本 `vol4_1934_spread` 为 §3.1 的 `not_used`。故卷 II／VI／IV 的底本席位在册内为 0。

### 2.2 逐本

| 卷 | `copy_id` | 角色 | 页 | 字符 | `ok`/`empty`/`garbage` | 标定 | 字节 |
| --- | --- | --- | ---: | ---: | --- | --- | ---: |
| I | `vol1_1923_umich` | base | 886 | 1,655,089 | 740/146/0 | pass | 1,911,304 |
| I | `vol1_1923_bedrosian` | alt | 868 | 1,944,122 | 868/0/0 | uncalibrated | 2,199,471 |
| I | `vol1_1923_bwb-c0abp560` | alt | 888 | 1,937,777 | 877/11/0 | pass | 2,203,349 |
| I | `vol1_1923_northeastern` | alt | 888 | 1,935,392 | 872/16/0 | uncalibrated | 2,191,911 |
| I | `vol1_1923_princeton` | alt | 886 | 1,942,980 | 877/9/0 | uncalibrated | 2,214,785 |
| I | `vol1_1923_umich-39015004052919` | alt | 882 | 1,554,709 | 701/181/0 | uncalibrated | 1,808,353 |
| I | `vol1_1923_umich-39015019194565` | alt | 894 | 1,626,334 | 747/147/0 | uncalibrated | 1,883,244 |
| I | `vol1_1923_zl-71cc84ad` | alt | 888 | 1,940,100 | 883/5/0 | uncalibrated | 2,206,061 |
| I | `vol1_1929_zl-a67d0506` | alt | 888 | 1,937,960 | 877/11/0 | uncalibrated | 2,203,566 |
| II | `vol2_1923_bedrosian` | alt | 1,044 | 2,352,670 | 1042/2/0 | uncalibrated | 2,655,199 |
| II | `vol2_1923_bwb-c0abp563` | alt | 1,052 | 2,341,113 | 1048/4/0 | uncalibrated | 2,660,558 |
| II | `vol2_1923_bwb-s0bfn076` | alt | 1,052 | 2,338,962 | 1047/5/0 | uncalibrated | 2,658,912 |
| II | `vol2_1923_bwb-y0eby618` | alt | 1,054 | 2,337,108 | 1049/5/0 | uncalibrated | 2,657,028 |
| II | `vol2_1923_ia-historyofmagicex0002unse` | alt | 1,056 | 2,343,299 | 1047/9/0 | uncalibrated | 2,672,217 |
| II | `vol2_1923_northeastern` | alt | 1,054 | 2,342,449 | 1043/11/0 | uncalibrated | 2,648,299 |
| II | `vol2_1923_princeton` | alt | 1,054 | 2,347,593 | 1046/8/0 | uncalibrated | 2,669,207 |
| II | `vol2_1923_umich-39015019175507` | alt | 1,056 | 1,925,214 | 855/201/0 | uncalibrated | 2,227,487 |
| II | `vol2_1923_zl-41d3531f` | alt | 1,056 | 2,338,658 | 1046/10/0 | uncalibrated | 2,667,243 |
| II | `vol2_1923_zl-8630a075` | alt | 1,056 | 2,338,127 | 1048/8/0 | pass | 2,660,545 |
| II | `vol2_1923_zl-c28b08ae` | alt | 1,056 | 2,341,275 | 1049/7/0 | uncalibrated | 2,670,751 |
| II | `vol2_1923_zl-f79b2d45` | alt | 1,054 | 2,342,126 | 1042/12/0 | uncalibrated | 2,647,185 |
| III | `vol3_1934_osu` | base | 870 | 1,665,281 | 707/163/0 | pass | 1,911,660 |
| III | `vol3_1934_zl-28b2561b` | alt | 864 | 2,037,231 | 855/9/0 | uncalibrated | 2,298,560 |
| III | `vol3_1934_zl-5c157f2b` | alt | 864 | 2,041,669 | 858/6/0 | uncalibrated | 2,304,335 |
| III | `vol3_1934_zl-804aec2b` | alt | 870 | 2,015,937 | 854/16/0 | pass | 2,281,519 |
| IV | `vol4_1934_zl-64265af4` | alt | 796 | 1,821,955 | 783/13/0 | pass | 2,061,049 |
| IV | `vol4_1934_zl-6770f786` | alt | 796 | 1,822,567 | 787/9/0 | uncalibrated | 2,061,978 |
| V | `vol5_1941_osu` | base | 728 | 1,470,788 | 647/81/0 | pass | 1,674,715 |
| V | `vol5_1941_zl-0e7c0126` | alt | 728 | 1,617,061 | 722/6/0 | pass | 1,831,459 |
| V | `vol5_1941_zl-2fe8da3e` | alt | 730 | 1,617,436 | 723/7/0 | uncalibrated | 1,832,647 |
| VI | `vol6_1941_osu-32435027039791` | alt | 796 | 1,413,510 | 584/212/0 | uncalibrated | 1,635,530 |
| VI | `vol6_1941_zl-3b0ba1ff` | alt | 798 | 1,921,367 | 788/10/0 | uncalibrated | 2,154,602 |
| VI | `vol6_1941_zl-effb2b4e` | alt | 792 | 1,922,311 | 788/4/0 | uncalibrated | 2,153,653 |
| VI | `vol6_1941_zl-f53c1ccb` | alt | 790 | 1,921,218 | 784/6/0 | pass | 2,152,635 |
| VI | `vol6_1941_zl-fda0694d` | alt | 794 | 1,920,282 | 785/9/0 | uncalibrated | 2,153,129 |
| VII | `vol7_1958_osu` | base | 720 | 1,480,890 | 633/87/0 | pass | 1,681,995 |
| VII | `vol7_1958_zl-31471eed` | alt | 720 | 1,654,274 | 708/12/0 | uncalibrated | 1,862,883 |
| VII | `vol7_1958_zl-4839cbdb` | alt | 720 | 1,650,204 | 709/11/0 | pass | 1,860,579 |
| VII | `vol7_1958_zl-59e7c4ca` | alt | 720 | 1,645,688 | 709/11/0 | uncalibrated | 1,857,156 |
| VII | `vol7_1958_zl-74cf406c` | alt | 720 | 1,648,714 | 706/14/0 | uncalibrated | 1,859,455 |
| VII | `vol7_1958_zl-b6d05d67` | alt | 720 | 1,649,303 | 707/13/0 | uncalibrated | 1,862,942 |
| VIII | `vol8_1958_osu` | base | 824 | 1,497,651 | 612/212/0 | pass | 1,728,602 |
| VIII | `vol8_1958_zl-50e12d2c` | alt | 824 | 2,010,562 | 821/3/0 | uncalibrated | 2,252,174 |
| VIII | `vol8_1958_zl-611995c7` | alt | 824 | 2,005,214 | 818/6/0 | pass | 2,251,117 |
| VIII | `vol8_1958_zl-b3ff962c` | alt | 824 | 2,008,458 | 816/8/0 | uncalibrated | 2,249,665 |

逐本 SHA-256（`nfc_sha256`＝归档 `pages.jsonl` 文件哈希）见 `registry.json`，本表不重复。

---

## 3 排除与跳过

### 3.1 排除 1 本：`vol4_1934_spread`（卷 IV 底本）

| 项 | 值 |
| --- | --- |
| 探测 `text_layer` | `yes`（有文本层，非空） |
| 处置 | **不入册**；registry 记 `excluded[]`，`calibration=not_used` |
| 理由 | ADR-0152 条 3.4 附表：本件为对开扫描（393 PDF 页＝786 印页），文本层为 ABBYY 逐字形定位；A 轨词界重建把字形拆成 token，L6 由 0.2163 修后升至 **0.969**，仍低于该行 0.985 门槛；字符覆盖 393/393＝1.0（内容不缺）但覆盖率不足，故**不作该卷见证**；卷 IV 见证取对校主本 `vol4_1934_zl-64265af4`（0.995294，已入册） |
| 仍存在的东西 | 页级件留在 `_sources/critical/textlayer_a/vol4_1934_spread/pages.jsonl`（393 行、2,049,197 字符、未入库）；本轮不改、不删 |
| 改判路径 | ADR-0152 条 3.4／3.4.2：L6 正式实现重算后若过门槛，再按 ADR 改判并入册（登记册 `excluded→copies` 走一次登记变更） |

### 3.2 跳过 0 本

探测表判 `yes` 的 46 本中，除 §3.1 外 45 本的 `_sources/critical/textlayer_a/<copy_id>/pages.jsonl` 全部存在、非空、可解析（行数＝探测 `pdf_pages` 45/45），**无一本需按“缺失或为空则跳过”处置**。故 `registry.json` 的 `skipped` 为空数组；未写入任何空见证。

### 3.3 无文本层 12 本（不产 `pages.jsonl`，非跳过）

`vol2_1923_dli`（底本）、`vol6_arlima`（底本）＋10 本对校（`vol1_1929_dli`、`vol2_1929_arlima`、`vol3_1960_ignca38120`、`vol4_1934_ignca38121`、`vol4_1960_dli`、`vol5_1941_ignca38122`、`vol5_1959_dli`、`vol6_1941_ignca38123`、`vol7_1958_ignca38124`、`vol8_1958_ignca38125`）。按 ADR-0150 条 2.4／条 3.6 与 ADR-0152 条 3.7（`no-op` 不产副本），K2 未产页级件，本轮亦不入册；其事实来源为 K1 探测表（`text_layer=no`，全 0 字符）。两本无文本层底本渲染用原件（ADR-0150 条 3.2）。

---

## 4 总量与体积

| 项 | 值 |
| --- | --- |
| `pages.jsonl` 文件数 | 45 |
| 总页 | 39,444（页均 2,196 字符） |
| 总字符 | 86,622,628 |
| 总字节 | 98,290,714 B＝**93.74 MiB**（98.29 MB 十进制）；2,492 B/页＝2.43 KiB/页 |
| `baseline/witnesses/textlayer/` 目录合计 | 98,364,664 B＝**93.81 MiB**（45 个 `pages.jsonl`＋`registry.json`） |
| 状态账 | `ok` 37,708、`empty` 1,736、`garbage` 0 |

**与 ADR 体积口径对照（ADR-0150 条 7.2、ADR-0152 条 3.5.2）**

* ADR-0150 条 7.2 预算“8 卷约 115–120 MiB”。本轮实测密度 2.43 KiB/页，按 8 卷 49,859 页外推 **118.5 MiB（124.2 MB）**，落在预算带内（+约 1%），**无需改表**；ADR-0152 条 3.5.2 已声明见证本体量不修订，本条实测与之相容。
* 本册 45 本 93.74 MiB 与 K2 实测 31 本 68.7 MiB 同量级（2.35→2.43 KiB/页，差 3.4%，因入册含字符密度更高的对校）。
* 剥离副本（`_sources/critical/textfree/`，49 件 5.747 GiB）不入库；本册只存 `pages.jsonl` 明文，不含 PDF。49 件＝本册 45＋`vol4_1934_spread` 1（§3.1，未入册但副本在）＋第一波 3 本“语义空操作副本”（`vol1_1929_dli`、`vol2_1929_arlima`、`vol6_1941_ignca38123`，`text_ops_removed=0`），与 ADR-0152 条 3.5.1 的 49 本口径对得上；本册 45 件的副本哈希已登记（§6）。

---

## 5 两份登记册的字段增改

### 5.1 `baseline/sources.json`（8 底本）：**+8 条 `text_layer`**

| 卷 | `copy_id` | `text_layer` |
| --- | --- | --- |
| 1 | `vol1_1923_umich` | `yes` |
| 2 | `vol2_1923_dli` | `no` |
| 3 | `vol3_1934_osu` | `yes` |
| 4 | `vol4_1934_spread` | `yes` |
| 5 | `vol5_1941_osu` | `yes` |
| 6 | `vol6_arlima` | `no` |
| 7 | `vol7_1958_osu` | `yes` |
| 8 | `vol8_1958_osu` | `yes` |

* 位置：各卷 `verification` 对象末尾追加（既有键序不动，`sha256_verified`／`page_count_verified`／`status`／`notes` 原值原序）。
* 写法：`json.dump(indent=2, ensure_ascii=False)`＋LF＋尾随换行；写入前先证明“不改任何字段”时能**逐字节重建**原文件（实测为真），故 diff 只含 8 个新增行（+8 `text_layer`，每处多一个前一行逗号，`git diff --stat` 16 insertions／8 deletions）。
* 既有值冲突 0；ADR-0150 条 2.3 的“卷 II／VI 底本记 `no`”已满足。
* 注：卷 4 的 `text_layer=yes` 是**原件事实**，与 §3.1 的“不作见证（`not_used`）”是两件事——前者记文本层有无，后者记是否用作该卷见证；两者分列，不合并。

### 5.2 `baseline/alt-sources.json`（50 对校）：**+0**

* 50 本**已全部具备 `text_layer` 字段**（2026-12-22 转装 `_sources/alt/manifest.json` 时登记：`yes` 40／`no` 10）。
* 与探测表逐本比对：**50/50 一致，改值 0，缺字段 0**。按任务口径“已存在且一致则不动”，故本文件**本轮回写零改动**，`git status` 无 `M`。
* 与验收预期的差异（应记明）：预期“两份登记的 `M`”只出现一份。非漏做，是 `alt-sources.json` 无需改；若要保留 provenance，可统一加 `text_layer_source: "probe-2026-12-23"`（50 条，本轮未加，因任务只在不一致时才要求记该字段）。探测来源已在 `registry.json` 顶层 `text_layer_source` 落账。

---

## 6 `registry.json` 结构与标定

* 路径：`baseline/witnesses/textlayer/registry.json`（schema `thorndike-textlayer-registry/v1`；顶层 `schema`／`task`／`generated_at`／`generator`／`witness_root`／`text_layer_source`／`field_notes`／`counts`／`copies`／`excluded`／`skipped`）。
* `copies` 45 条，逐条字段：`copy_id`、`volume`、`role`、`source_file`、`source_sha256`（取自 `sources.json` 的 `witness.sha256` 或 `alt-sources.json` 的 `copies[].sha256`，本轮不重算 PDF）、`text_layer`、`producer`、`page_label_start`／`page_label_source`、`pages`、`chars`、`status_counts`、`nfc_sha256`（**`pages.jsonl` 文件本身**的 SHA-256，UTF-8 无 BOM）、`bytes`、`strip`、`textfree`（`path`／`sha256`／`pdf_pages`／`bytes`／`sha256_source`）、`calibration`、`calibration_basis`、`evidence`、`archive_path`。
* ADR-0150 条 2.2 的九项至此齐备：源哈希（`source_sha256`）、副本哈希（`textfree.sha256`）、页数（`pages`／`textfree.pdf_pages`）、`text_layer` 状态、`strip` 状态（全 `ok`）、producer、工具版本与版钉（`evidence.tool`）、标定状态（`calibration`）、页标签偏移（`page_label_start`）。词级覆盖率按 ADR-0150 条 4.5 只对主见证本记入 `calibration_basis`（其余副本按条 4.5 不参与卷级判据，不单列）。
* `field_notes` 明示 `nfc_sha256` 为**文件哈希**而非单页文本哈希（逐页 `text` 的 `nfc_sha256` 仍在每行记录内），避免与契约条 15 的同名字段混淆；`textfree.sha256_source` 记该哈希取自 K2 登记（本轮另做一次性全量核对，见 §8）。
* `counts`：探测 58（`yes` 46／`no` 12／`garbage` 0）、入册 45、排除 1、跳过 0、页 39,444、字符 86,622,628、字节 98,290,714、`by_volume` 8 行（本／校、页、字符、字节、`pass` 数）。
* `producer` 分布（45 本）：PDFKit 9、Internet Archive PDF（1.2.2／1.4.12／1.4.13／1.4.16／1.4.18／1.4.22／1.4.24／1.4.25）共 28、LuraDocument（v2.28／v2.68）共 5、Google Books PDF Converter 2、IA `archive-pdf-tools` 0.0.1 1——与 ADR-0152 条 3.4 的族差归因口径一致（族标签取自探测表，本轮未重判）。
* `text_layer_source: "probe-2026-12-23"`；`evidence` 逐条记 K2 工具版钉（第一波 `thorndike witness 0.1.0 (release e3abef1a)`／第二波 `release 2dd31c7a`）、K2 registry 与两波报告路径、探测表路径，以及源 `pages.jsonl` 路径。

### 6.1 标定分布：`pass` 13／`uncalibrated` 32／（`excluded` 内 `not_used` 1）

`pass` 13 条＝ADR-0152 条 3.4 附表 13 个数值行；实测值不自算，直接取两波 `parity/summary.json`（`margin`＝实测−门槛，四舍五入 6 位）：

| 卷（行） | `copy_id` | 门槛 | 实测（L6 代理） | 裕度 | 字段 |
| --- | --- | ---: | ---: | ---: | --- |
| VI | `vol6_1941_zl-f53c1ccb` | 0.990 | 0.995128 | +0.005128 | `median_cov_lex_b_over_a_text`（wave1） |
| I（对校） | `vol1_1923_bwb-c0abp560` | 0.985 | 0.989796 | +0.004796 | 同上（wave1） |
| I（底本） | `vol1_1923_umich` | 0.985 | 0.990533 | +0.005533 | 同上（wave1） |
| II | `vol2_1923_zl-8630a075` | 0.985 | 0.988109 | +0.003109 | 同上（wave1） |
| III（底本） | `vol3_1934_osu` | 0.985 | 0.991957 | +0.006957 | `median_cov_l6_b_over_a_text`（wave2） |
| III（对校） | `vol3_1934_zl-804aec2b` | 0.990 | 0.997110 | +0.007110 | 同上（wave2） |
| IV（对校） | `vol4_1934_zl-64265af4` | 0.990 | 0.995294 | +0.005294 | 同上（wave2） |
| V（底本） | `vol5_1941_osu` | 0.985 | 0.991914 | +0.006914 | 同上（wave2） |
| V（对校） | `vol5_1941_zl-0e7c0126` | 0.990 | 0.997518 | +0.007518 | 同上（wave2） |
| VII（底本） | `vol7_1958_osu` | 0.980 | 0.989305 | +0.009305 | 同上（wave2） |
| VII（对校） | `vol7_1958_zl-4839cbdb` | 0.990 | 1.000000 | +0.010000 | 同上（wave2） |
| VIII（底本） | `vol8_1958_osu` | 0.980 | 0.989950 | +0.009950 | 同上（wave2） |
| VIII（对校） | `vol8_1958_zl-611995c7` | 0.990 | 1.000000 | +0.010000 | 同上（wave2） |

* 13/13 值与本报告 §6.1 门槛对照后 `margin>0`；与 ADR-0152 附表逐项一致（6 位小数抄录），无改表需求。
* `pass` 语义＝“该行以 L6 代理值判绿”（ADR-0152 条 3.4.2／条 3.6.3），`calibration_basis.value_status` 已显式写“L6 代理”。
* `uncalibrated` 32 条＝非附表主见证本；`calibration_note` 记“本卷已定档（主见证本 X），本副本按 ADR-0150 条 4.5 只记观测、不作放行判据”。卷 II 与卷 VI 的主见证本为对校（`vol2_1923_zl-8630a075`、`vol6_1941_zl-f53c1ccb`），因其底本无文本层，符合 ADR-0150 条 1.5／条 1.6 的多本交叉口径；这两卷的 `calibration_note` 亦按此写。

---

## 7 门禁输出

| 命令 | 退出码 | 输出 |
| --- | ---: | --- |
| `./target/release/thorndike.exe check repo` | **0** | `ok` |
| `./target/release/thorndike.exe check junk` | **0** | `ok` |
| `./target/release/thorndike.exe check doc-size` | **0** | `ok` |
| `./target/release/thorndike.exe check sources`（附加，不在验收项内） | **0** | `ok`（58 本登记与磁盘 PDF 哈希逐本相符，含 50 条对校 `text_layer` 枚举校验） |

`git status --porcelain baseline/`：

```
 M baseline/sources.json
?? baseline/witnesses/textlayer/
```

（无第三项。`alt-sources.json` 零改动，见 §5.2。）

---

## 8 自检（本轮实跑）

| 检查 | 结果 |
| --- | --- |
| 行数＝探测 `pdf_pages` | 45/45 相等（如 886／870／728／720／824／1,056…），无一处缺口 |
| 归档 SHA＝源 SHA | 45/45 相等（复制后逐本复核，不等即中止） |
| 归档 SHA＝K2 registry 声明的 `pages.path` | 45/45 相等（wave1 26＋wave2 19），证明入库件即 K2 判据件、无夹带 |
| 扁平 `<copy_id>.jsonl` 对照（wave1 有该文件者） | 26/26 同哈希（wave2 无扁平件，仅 `<copy_id>/pages.jsonl`） |
| 行可解析／状态枚举 | 0 坏行、`garbage` 0；无状态越界 |
| `\r`／BOM | 0 页含 CR；无 BOM |
| 目录互查 | 磁盘 45 个目录＝registry 45 条 `copy_id`，每个目录仅 `pages.jsonl` 一个文件 |
| 字节合计 | 45 文件合计＝`counts.bytes`＝98,290,714 |
| 剥离副本核对（一次性） | 45/45 `_sources/critical/textfree/<copy_id>.pdf` 存在，字节数与 K2 登记 45/45 一致，SHA-256 **45/45 与 K2 registry 相符**（读取 5.747 GiB 中本册对应的 45 件，15.7 s） |
| 二次运行 | `registry.json` SHA-256 重跑前后一致（`e4bab166…`）；两脚本二次运行均零改动（幂等；补登脚本第二次输出“新增 0 条”） |

---

## 9 复现

* 入库／建册：`python specs/001-critical-en-base-text/results/001-k3/build_registry.py`（只读探测表、两份登记、K2 registry／parity summary；`pages.jsonl` 字节复制；已存在且同哈希不重写；写前逐本校验行数、哈希、CR）。
* 补登：`python specs/001-critical-en-base-text/results/001-k3/add_text_layer.py`（值取探测表；写前证明格式可逐字节重建，只追加字段；`alt-sources.json` 仅在缺字段／不一致时才写，本轮未触发）。
* 两脚本均无时间戳、无环境信息，同输入二次运行零 diff（已实测）。

---

## 10 已知边界与待办（不隐瞒）

1. **`witness check` v1 与本 registry 不兼容（需 K3 契约增补）**：`contracts/textlayer-witness.md` 条 12／18／19／20 要求顶层 `textfree_dir`／`pages_dir` 与 `copies[].source`／`textfree`／`pages` 三组对象，且 `pages.path` 的父目录必须**以 `pages_dir` 结尾**（即扁平 `pages_dir/<copy_id>.jsonl`）。本册按任务口径用嵌套 `<copy_id>/pages.jsonl`、顶层无 `textfree_dir`／`pages_dir`，`source`／`pages` 亦为扁平字段（`source_file`／`source_sha256`／`pages` 计数）而非契约的三字段对象；只有 `textfree` 一组与契约同形。故对 `baseline/witnesses/textlayer/registry.json` 跑 `witness check` 会退出 3（`E_DATA`：缺 `textfree_dir`）。ADR-0152 条 3.1.5 已把“契约增补（L6 字段、`no-op` 不产件）”派给 K3，此事应并入该次增补一并钉定（或由主会话裁定 registry 分两册：K2 判据册＋K3 归档册）。
2. **`baseline/README.md` 未列 `witnesses/textlayer/`**：`baseline/README.md` 现有条目只说 `witnesses/` 是“PG 等第二见证”，`baseline/witnesses/README.md` 亦未提文本层见证本。两文件均在本轮写域外，未改；建议补一行（属主会话写域）。
3. **`alt-sources.json` 无 `M`**：见 §5.2。若主会话要求统一 provenance，可加 `text_layer_source`，属可选。
4. **卷 IV 底本 393 页页级件未入库**：留在 `_sources/`（不入库），改判路径见 §3.1。
5. **`garbage` 全批 0 页**：与本册 `status_counts.garbage=0` 一致；但 registry 仍保留该计数位，备后续批次（本批无 `disputed`／`garbage` 需单列）。
6. **本轮未做的**：未重探 PDF、**未重算原件 PDF 哈希**（`source_sha256` 取自登记；剥离副本哈希另做过一次性全量复核，见 §8）；未跑 `witness extract`／`strip`；未改动 `_sources/`、`en/`、`zh/`、`rules/`、`thorndike-core/`（`git status` 全仓仅见 §7 两项＋本报告目录）。

---

## 11 证据件截断处置（2026-12-30，全仓审计 D-08）

* `textfree-check-vol1.json`（2026-12-24 14:27 落盘）实测**恰好 1,024 字节**，末行断在 `E_WIT_UNREGISTERED … vol4_1934_zl-64265af4.pdf`，缺闭合括号——属落盘／拷贝截断，非工具输出本身不完整（全仓 392 个 `.json` 独立解析仅此 1 个失败）。
* 处置：改名为 **`textfree-check-vol1.partial`**（去掉 `.json` 扩展名，避免任何遍历 `.json` 的审计或工具在此中断），**内容逐字节保留、不补写、不臆造尾部**；本册结论以该文件可读前缀与 registry 为准，权威证据仍为本报告与 `baseline/witnesses/textlayer/registry.json`。
* 该证据对应的输入（`_sources/critical/textfree/*.pdf` 未登记）在 ADR-0158 单层化后已不存在，重跑无法复现同一输入，故不做“补全重生成”。
* 防回归：新增 `thorndike-core/tests/json_validity.rs`，对 `git ls-files '*.json'` 全量做 `serde_json` 解析，随 `cargo test` 在 CI 实拦同类截断。
