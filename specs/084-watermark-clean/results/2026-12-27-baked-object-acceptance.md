# 084-W 烘焙类与对象类清洗验收报告

> **已被 `2026-12-28-overlap-fix-acceptance.md` 取代**：本报告写于 2026-12-28 字标深色墨与深色重叠页修复之前，逐本页数与 `non_cleanable` 计数已过时，仅作历史记录。

**日期**：2026-12-27｜**范围**：11 本烘焙类（9,506 页）＋2 本对象类（1,912 页）｜**规格**：`specs/084-watermark-clean/`（AC-02、AC-03）

## 1 清洗结果

| 本 | 载体 | 页 | 已清洗 | `non_cleanable` | 底带非二值（前→后） |
| -- | -- | -- | -- | -- | -- |
| 卷 I `vol1_1923_umich`（底本） | 烘焙 | 886 | 884 | 2 | 27,323,556 → **0** |
| 卷 III `vol3_1934_osu`（底本） | 烘焙 | 870 | 867 | 3 | 27,384,023 → **0** |
| 卷 V `vol5_1941_osu`（底本） | 烘焙 | 728 | 724 | 4 | 23,019,848 → **0** |
| 卷 VI `vol6_arlima`（底本） | 烘焙（Form） | 796 | 792 | 4 | 25,116,129 → **0** |
| 卷 VII `vol7_1958_osu`（底本） | 烘焙 | 720 | 716 | 4 | 22,604,016 → **0** |
| 卷 VIII `vol8_1958_osu`（底本） | 烘焙 | 824 | 821 | 3 | 25,931,840 → **0** |
| 卷 I `umich-39015004052919` | 烘焙 | 882 | 878 | 4 | 28,600,227 → **0** |
| 卷 I `umich-39015019194565` | 烘焙 | 894 | 887 | 7 | 27,439,555 → **0** |
| 卷 II `umich-39015019175507` | 烘焙 | 1,056 | 1,048 | 8 | 32,416,029 → **0** |
| 卷 VI `osu-32435027039791` | 烘焙 | 796 | 793 | 3 | 25,047,589 → **0** |
| 卷 II `vol2_1929_arlima` | 烘焙（Form/ICC） | 1,054 | 1,050 | 4 | 33,298,612 → **0** |
| 卷 I `vol1_1923_bedrosian` | 对象 | 868 | 867 | 0 | 水印 `Do` 867→0，图对象 2→0 |
| 卷 II `vol2_1923_bedrosian` | 对象 | 1,044 | 1,043 | 0 | 水印 `Do` 1043→0，图对象 2→0 |

* 合计：**13 本、11,418 页**，已清洗 **11,372 页**，`non_cleanable` **46 页**（全部为 JPEG／RGB 或深色布面封面、书票，按裁定不硬清）。参见 `2026-12-27-full-review.md` §3（首次报告曾误记 45 页，已更正）。
* 清洗后底带非二值像素**全部归零**。

## 2 独立复算（PyMuPDF 2.2，非本仓工具）

| 判据 | 结果 |
| -- | -- |
| 页数守恒 | 13/13 通过 |
| 已清页底带非二值 = 0 | 13/13 通过 |
| 已清页底带外逐像素零差异 | 13/13 通过（卷 I umich 全 886 页逐页核） |
| `non_cleanable` 页像素未动 | 通过（`outside_diff_px=0`，即一个像素都没改） |
| Xpdf `pdftotext -enc UTF-8 -layout` | **13/13 逐字节相同**（基准为**清洗输入** `textfree`，非原件；原因见 `2026-12-27-full-review.md` §4） |
| `thorndike check sources` | `ok`（58 本原件哈希完好，清洗全程只读） |

## 3 关键工程事实（写入 ADR-0155 与 `rules/05` 备注候选）

1. **合成方程闭式可解，无需模板配准**：`v = b*(1-α) + 151*α`（`b ∈ {0,255}`）→ `v<151 ⇒ b=0`、`v>151 ⇒ b=255`、`v=151 ⇒ 邻域投票`。正文页实测奇异点 10,341 全部由四方向最近已判定像素投票解决，失败 0。
2. **`lopdf` 的 `decompressed_content` 不应用 PNG 预测器**：PDFKit／arlima 图像带 `/DecodeParms /Predictor 15`，直接读得到残差流（非二值从 30,909 掉到 3）。须自行反演 Predictor 10–15（单通道 8 位、5 种行滤波），写回须写**未预测**样本并清空 `/DecodeParms`。
3. **资源字典继承与共享**：含水印对象常在 Pages 父节点或被多页共享；原地删项会使对象存活（实测 PyMuPDF 复算源 1,734 → 仍 867）。须写时复制为每页独立 `Resources`。
4. **arlima／Quartz 三处结构差异**：主图在 `/FmN` 内（须递归 Form）；`ColorSpace` 为间接数组 `18 0 R → [/ICCBased 19 0 R]`（须解析到 `/N 1`）；PDF 整数字段经 `as_float_f64` 统一取值。
5. **`prune_objects` 返回空列表 = 对象未真正切断**，应作实现自检项。

## 4 未清页清单（`non_cleanable`，45 页）

全部为每本的前置／后置装饰页：封面（深色布面，水印反白压在其上）、图书馆书票／标签扫描页（水印压在图案或照片上）。这些页水印与不可分离背景混合，`v=151` 的邻域投票无法区分「水印油墨」与「照片灰阶」，故按 ADR-0155 条 4 标 `non_cleanable`、**不硬清、像素完全不动**。

详见各本 `state/wm-084/baked-<id>.json` 的 `non_cleanable` 数组（逐页 `page` ＋ `reason`）。

## 5 复现命令

```bash
# 单本清洗（烘焙）
thorndike wm clean <src.pdf> --out _sources/critical/wmfree/<id>.pdf \
  --kind baked --stats state/wm-084/baked-<id>.json

# 单本清洗（对象）
thorndike wm clean <src.pdf> --out _sources/critical/wmfree/<id>.pdf \
  --kind object --stats state/wm-084/stats-<id>.json

# 复算（本仓工具，含底带外硬判据）
thorndike wm verify <src.pdf> <out.pdf> --out state/wm-084/verify-<id>.json

# 独立复算（外部引擎）
python -P state/wm-084/verify_baked.py <src.pdf> <out.pdf>
```

## 6 关联

* ADR-0155（决策与可判性四件套）；`specs/084-watermark-clean/spec.md` §4（AC-02／AC-03／AC-05／AC-06）。
* `RIGHTS.md` 扫描图像使用边界（HathiTrust 条款）。
* 清洗副本 `_sources/critical/wmfree/`（2.3 GiB，13 本），**不入库、不外发**。
