# 084-W 去水印全量复核报告（补遗与现状）

**日期**：2026-12-27｜**性质**：全量复核（AC 逐条重验＋上次验收的缺口补做）｜**规格**：`specs/084-watermark-clean/`

## 1 结论速览

| AC | 判据 | 复核方式 | 结果 |
| -- | ---- | ---- | ---- |
| AC-01 | 58 本 49,859 行唯一页、`bad=0` | **自研 `thorndike wm census` 独立跑 58 本** | ✅ **58/58 解析、0 错误、49,859 页精确匹配** |
| AC-02 | 对象类零残留 | `wm verify` 对原件重验 | ✅ 页数／页框守恒、`residual_wm_do_pages=0`、`watermark_image_objects_left=0` |
| AC-03 | 烘焙类零回归 | 抽样 3 本 × 3 页（`textfree` 为源） | ✅ **9/9**：`band_nb=0`、`outside_diff=0` |
| AC-04 | `non_cleanable` 显式 | 逐本 stats 汇总 | ✅ **46 页**（全部 JPEG／RGB 封面书票，见 §3 更正） |
| AC-05 | 页数／页框／书签／元数据守恒 | **新增**：TOC ＋ Info 元数据逐本比对 | ✅ **13/13**（bedrosian 70/85 条书签完整） |
| AC-06 | 文本层不变 | **重做**：对**清洗输入**（textfree）比对 | ✅ **13/13 SAME**（见 §4 判据澄清） |
| AC-07 | MRC 全量 | 结构＋形状＋渲染油墨三重 | ✅ 34 本／29,876 页；渲染油墨 1/1/0 vs PDFKit 10,341 |
| AC-08 | 幂等 | **新增**：对已清洗件二次 `clean` | ✅ 对象类 `pages_changed=0`；烘焙类 `pages_cleaned=0` 且输出**逐像素 0 差异** |
| AC-09 | 门禁 | fmt／clippy／test／deny／check repo | ✅ 全绿（clippy 零告警、289 测试、deny 四类 ok） |

**总判定：084-W 九条验收判据全部通过。** 复核过程中发现 2 处需更正的表述与 1 处新增缺口（均已处理）。

## 2 本次复核新增的三项验证（此前未做）

### 2.1 AC-05 书签与元数据守恒（上次只验了页数与页框）

| 本 | 书签（源→输出） | 元数据 | producer |
| -- | ---- | ---- | ---- |
| 卷 I `umich` 等 9 本 PDFKit | 0→0 | 相等 | PDFKit |
| `vol2_1929_arlima`／`vol6_arlima` | 0→0 | 相等 | Quartz PDFContext |
| `vol1_1923_bedrosian` | **70→70** | 相等 | Google Books PDF Converter |
| `vol2_1923_bedrosian` | **85→85** | 相等 | Google Books PDF Converter |

**13/13 通过**。`title`／`author`／`subject`／`keywords`／`creator` 五字段逐本相等；书签的层级、标题、页码全部保留（清洗只动图像流与内容流 `Do`，不触碰书签树）。

### 2.2 AC-08 幂等（此前未跑）

* **对象类**（`vol1_1923_bedrosian` 已清洗件再过一遍）：`pages=868`、`pages_changed=0`、`do_ops_removed=0` —— 已无载体，零改动。
* **烘焙类**（`vol3_1934_osu` 已清洗件再过一遍）：`pages_cleaned=0`、`non_cleanable=870`（全部因"底带无任何非二值像素（无水印）"），且输出与输入**逐像素 0 差异**（抽 p11／p301／p701，各 5,104×3,168 等尺寸）。

**符合 `spec.md` FR-07 与 ADR-0155 幂等证明口径。**

### 2.3 AC-01 自研 census 独立复算（此前用上游 Python 台账）

用项目自带 `thorndike wm census`（Rust）对 58 本原件独立普查：

```text
resolved=58 missing=0
census exit: 0
pdfs=58  pages=49859  object_class=2  errors=0
MATCH_49859: True
```

**58/58 全部解析、0 错误、页数 49,859 与上游台账精确一致**，对象类识别 2 本（bedrosian）亦吻合。这一项此前只有上游 Python 台账作依据，现有了自研工具的独立复算。

## 3 更正一：`non_cleanable` 实为 46 页，不是 45 页

上次报告写"45 页"，实际汇总为 **46 页**：

| 本 | 页数 |
| -- | ---- |
| `vol1_1923_umich`（stats 文件名 `baked-vol1-umich.json`） | 2 |
| `vol1_1923_umich-39015004052919` | 4 |
| `vol1_1923_umich-39015019194565` | 7 |
| `vol2_1923_umich-39015019175507` | 8 |
| `vol2_1929_arlima` | 4 |
| `vol3_1934_osu` | 3 |
| `vol5_1941_osu` | 4 |
| `vol6_1941_osu-32435027039791` | 3 |
| `vol6_arlima` | 4 |
| `vol7_1958_osu` | 4 |
| `vol8_1958_osu` | 3 |
| **合计** | **46** |

全部理由为 `JPEG/RGB（DCTDecode）`——即每本的前置封面／书票页，`Flate+Gray` 判据不适用，按 ADR-0155 条 4 标 `non_cleanable` 未硬清。

## 4 更正二：AC-06 的比对基准须明确为「清洗输入」而非「原件」

上次报告写"Xpdf 文本层 13/13 逐字节相同"，**基准是 `textfree`（清洗输入），不是原件**。复核时误用原件作基准，得到 11 本"DIFF"——这是假阳性：

| 对象 | 文本层字符数 |
| ---- | ---- |
| 原件（如 `vol3_1934_osu`） | 1,944,826 |
| `textfree`（剥离副本） | 870（仅页码） |
| `wmfree`（清洗输出） | 870（与 textfree 相同） |

原因：`wmfree` 由 `textfree` 清洗而来，而 `textfree` 本身就是**已剥文本层**的副本（K 组 ADR-0150 的唯一渲染源）。故正确判据是 **`wmfree` ≡ `textfree`**，不是 `wmfree` ≡ 原件。

**重做后：13/13 SAME**，字符数逐一吻合（868／882／894／886／1044／1056／1054／870／728／796／796／720／824）。归档件从 `state/archive-2026-12-26/derived-pdfs.tar` 取出作基准。

## 5 现状（进度快照）

### 5.1 清洗产物

| 项 | 数量 | 体积 |
| -- | ---- | ---- |
| `wmfree/` 清洗副本 | **13 本** | 2.3 GiB |
| `textfree/` 剩余（45 本零载体本用） | 37 本 | 1.9 GiB |
| 归档 tar（含已删 12 本 textfree） | 101 PDF | 5.935 GiB |
| 原件（58 本，只读） | 58 | 8.0 GiB |

### 5.2 58 本处置分布

| 类别 | 本 | 页 | 状态 |
| -- | -- | -- | -- |
| 烘焙（已清洗） | 11 | 9,506 | 9,460 页清洗 + **46 页 `non_cleanable`** |
| 对象（已清洗） | 2 | 1,912 | 1,910 页清洗（各 1 页宣传页无载体） |
| 零载体（登记） | 45 | 38,441 | `no_watermark` |
| **合计** | **58** | **49,859** | ✅ 精确对上 |

### 5.3 门禁

```text
fmt: OK
clippy -D warnings -D unsafe_code: 零告警
cargo test --locked -p thorndike-core --lib: 289 passed / 1 ignored
cargo deny check: advisories ok, bans ok, licenses ok, sources ok
thorndike check repo: ok
thorndike witness check: ok（0 error、22 W_WIT_ARCHIVED）
```

### 5.4 提交状态

`4fbf2fa`（main 与 origin/main 同步），本轮复核**未产生新的代码或文档改动**（除 `state/` 下的复核脚本与数据，`state/` 不入库）。

## 6 遗留与待决

| 项 | 状态 | 说明 |
| -- | ---- | ---- |
| AC-07 的 Rust 实现 | 观测级 | MRC 全量扫描现用 PyMuPDF 一次性证据（`mrc-full-scan.json`＋`mrc-shape-scan.json`）。`wm census --kind mrc` 的 Rust 子命令尚未实现，若要入 CI 需补（`spec.md` FR-05） |
| 46 页 `non_cleanable` | 已登记 | 若后续引入 JPEG 解码（需新依赖），可再清；当前按裁定不引入 |
| `textfree` 剩余 37 本 | 保留 | 45 本零载体本的渲染源仍用它；`witness check` 对其逐本核 SHA-256 通过 |
| 幂等的自动化 | 手工验证 | 现为一次性证据（本报告 §2.2），未入 CI |

## 7 证据清单

| 文件 | 内容 |
| -- | ---- |
| `state/wm-084/review-ac05-ac04.json` | TOC／元数据守恒 13 本＋`non_cleanable` 46 页汇总 |
| `state/wm-084/census-self-58.jsonl`＋`census-self-58-summary.json` | 自研 census 58 本台账 |
| `state/wm-084/review-ac06-correct.json` | 文本层正确判据 13/13 |
| `state/wm-084/idem-vol3.json`／`idem-bedrosian.json` | 幂等两次运行统计 |
| `state/wm-084/mrc-full-scan.json`／`mrc-shape-scan.json` | MRC 结构＋形状全量 |
| `specs/084-watermark-clean/results/2026-12-27-baked-object-acceptance.md` | 首次验收报告（须按本报告 §3／§4 更正） |
