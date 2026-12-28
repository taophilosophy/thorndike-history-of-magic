# 084-W 终验报告：深色重叠页处置与 2026-12-28 复验

**日期**：2026-12-28｜**范围**：13 本清洗副本（烘焙 11 本／9,506 页＋对象 2 本／1,912 页）｜**规格**：`specs/084-watermark-clean/`（AC-02…AC-08）
**取代**：`2026-12-27-baked-object-acceptance.md`（写于字标深色墨与深色重叠页修复之前，逐本页数与 `non_cleanable` 已过时，仅作历史记录）。

## 1 更正两项缺陷

### 1.1 水印字标深色墨与放大变体（承 `2026-12-28-logo-ink-fix.md`）

* “Google”字标是黑色油墨（观测值域 9..255；标准字标墨色 min=49，放大变体 446×152、墨色 min=9，108 页），原单油墨 151 模型把字标误判为黑底内容而保留为纯黑。
* 修复：改用**字标区**（水平 0.25–0.45×页宽、距底 ≤220 px）阈值 **9**（`v≥9→255`、`v<9→0`），区外仍用 151 判据；`verify` 增字标区深色残留硬判据。11 本烘焙类已于 2026-12-28 全量重洗。

### 1.2 深色重叠页复核（推翻“17 页重度内容页”估计）

`verify_final2` 的 35 页 `bad_dark` 逐页回查：只有 **7 页**的水印/字标笔面与深色内容真实重叠；其余 28 页底带深色为**页底黑色扫描边**或底部灰度边缘，与水印笔面无重叠，清洗后内容完整、无白色字形残痕。此前“17 页重度内容页”的估计不成立，以本报告为准。

* **判据**（`wm.rs` `logo_dark_overlap`）：字标区内深色掩码（像素 `<9`，且深色像素 ≥50）作半径 20 px 方形闭运算；闭运算填补区内非二值像素数 `>0` 即水印压在深色内容上，不可无损分离。
* **用户裁定（2026-12-28）**：7 页全部按 `spec.md` FR-04 标 `non_cleanable`（保留源页原样、不硬清）。
* 涉事 5 本已重洗；其余 6 本烘焙类与 2 本对象类副本未动。重洗后台账命中页与独立复核值逐页逐像素数一致：

| 本 | 页 | 重叠像素 | 处置 |
| -- | -- | -- | -- |
| `vol7_1958_osu` | 26 | 7,268 | `non_cleanable` |
| `vol1_1923_umich-39015019194565` | 2 | 2,239 | `non_cleanable` |
| `vol6_arlima` | 748 | 1,050 | `non_cleanable` |
| `vol3_1934_osu` | 88 | 716 | `non_cleanable` |
| `vol7_1958_osu` | 40 | 229 | `non_cleanable` |
| `vol6_1941_osu-32435027039791` | 787 | 43 | `non_cleanable` |
| `vol6_arlima` | 750 | 18 | `non_cleanable` |

## 2 清洗终态

| 本 | 页 | 已清洗 | `non_cleanable` | 底带非二值（前→后） |
| -- | -- | -- | -- | -- |
| 卷 I `vol1_1923_umich`（底本） | 886 | 884 | 2（JPEG 2／深色 0） | 27,323,556 → **0** |
| 卷 III `vol3_1934_osu`（底本） | 870 | 866 | 4（JPEG 3／深色 1） | 27,352,475 → **0** |
| 卷 V `vol5_1941_osu`（底本） | 728 | 724 | 4（JPEG 4／深色 0） | 23,019,848 → **0** |
| 卷 VI `vol6_arlima`（底本） | 796 | 790 | 6（JPEG 4／深色 2） | 25,053,276 → **0** |
| 卷 VII `vol7_1958_osu`（底本） | 720 | 714 | 6（JPEG 4／深色 2） | 22,541,694 → **0** |
| 卷 VIII `vol8_1958_osu`（底本） | 824 | 821 | 3（JPEG 3／深色 0） | 25,931,840 → **0** |
| 卷 I `umich-39015004052919` | 882 | 878 | 4（JPEG 4／深色 0） | 28,600,227 → **0** |
| 卷 I `umich-39015019194565` | 894 | 886 | 8（JPEG 7／深色 1） | 27,408,854 → **0** |
| 卷 II `umich-39015019175507` | 1,056 | 1,048 | 8（JPEG 8／深色 0） | 32,416,029 → **0** |
| 卷 VI `osu-32435027039791` | 796 | 792 | 4（JPEG 3／深色 1） | 25,016,280 → **0** |
| 卷 II `vol2_1929_arlima` | 1,054 | 1,050 | 4（JPEG 4／深色 0） | 33,298,612 → **0** |
| 卷 I `vol1_1923_bedrosian` | 868 | 867 | 0（另 1 页无载体） | 水印 `Do` 867→0，图对象 2→0 |
| 卷 II `vol2_1923_bedrosian` | 1,044 | 1,043 | 0（另 1 页无载体） | 水印 `Do` 1043→0，图对象 2→0 |

* **烘焙 11 本**：9,506 页 ＝ **9,453 页清洗 ＋ 53 页 `non_cleanable`**（46 页 JPEG／RGB 封面书票＋7 页深色重叠，均不硬清、原样保留）。
* **对象 2 本**：1,912 页 ＝ 1,910 页清洗 ＋ 2 页无载体宣传页。
* **零载体 45 本**：38,441 页登记 `no_watermark`。
* **总计**：49,859 页（9,453＋1,910＋53＋2＋38,441）与普查一致。

## 3 终验矩阵

| 判据 | 结果 | 证据 |
| -- | -- | -- |
| Rust `wm verify`（含底带外零差异／底带非二值 0／字标区判定／不可清洗页主图未动） | **13/13 ok**（烘焙 11 本 `non_cleanable_pages_skipped` 合计 7） | `state/wm-084/verify-<id>.json` |
| PyMuPDF 独立复算：底带外逐像素 0 差异；源 0／255 零改动；清洗后底带非二值 0；字标区输出黑色像素数＝源区内 `<9` 像素数；`non_cleanable` 页与对象页主图像素完全未动 | **13/13 ok** | `state/wm-084/verify-final3.json` |
| Xpdf 4.06 `pdftotext -enc UTF-8 -layout` 与清洗输入逐字节相同 | **13/13 SAME** | `state/wm-084/final-evidence.json` |
| 守恒：页数／页框／TOC／Info 元数据 | **13/13 一致** | 同上 |
| 幂等：二次 `wm clean` 零页改动且输出与输入逐字节相同 | **13/13 ok** | `state/wm-084/idem-final/summary.json` |
| `thorndike check sources`（58 本原件哈希完好、清洗全程只读） | `ok` | `state/wm-084/check-sources.json` |
| `wm` 单测（含深色重叠三例） | 25 项通过 | `cargo test --locked -p thorndike-core wm::` |

## 4 未清页清单（`non_cleanable` 53 页）

* 46 页 JPEG／DCT 封面书票（各本前置／后置装饰页，非 Flate 8 位单通道，按裁定不引入 JPEG 解码依赖）。
* 7 页水印压深色内容（§1.2 表）。
* 另 2 页对象类无载体宣传页（无 `/Wm`，原样保留）。

详见 `state/wm-084/baked-<id>.json` 的 `non_cleanable` 数组（逐页 `page`＋`reason`）。

## 5 复现命令

```bash
# 烘焙类清洗（新判据）
thorndike wm clean <src.pdf> --out _sources/critical/wmfree/<id>.pdf \
  --kind baked --stats state/wm-084/baked-<id>.json

# 本仓复算（含字标区与不可清洗页核验）
thorndike wm verify <src.pdf> _sources/critical/wmfree/<id>.pdf --out state/wm-084/verify-<id>.json

# 独立复算（PyMuPDF）与收口证据（Xpdf／守恒／幂等）
python state/wm-084/verify_final3.py
python state/wm-084/final_evidence.py
python state/wm-084/idem_final.py
```

## 6 关联

* ADR-0155（2026-12-28 三项修订：字标深色墨→字标区阈值 9→深色重叠闭运算判据）；`spec.md` FR-03／FR-04／AC-03。
* `2026-12-28-logo-ink-fix.md`（缺陷发现与第一轮修复）；`2026-12-27-full-review.md`（普查与 MRC 结论）。
* `RIGHTS.md` 扫描图像使用边界；清洗副本 `_sources/critical/wmfree/`（2.3 GiB，**不入库、不外发**）。
