# 2026-12-23 卷 I 第 1 章 p.1–11 异文裁定（D1 首批，9 条）

* **任务**：001-D1（卷 I 逐条裁定；首批仅限 H1 移交的 9 条 p.1–11 候选）
* **日期**：2026-12-23
* **判据**：D-16／ADR-0145（重印／再版为默认正确文本；手滑类直接改正不出注；仅实质性差异或残留错误出注；所有差异登记）；契约 `contracts/errata-jsonl.md`
* **证据**：1923 初印 `vol1_1923_umich`（`state/audit-vol1-1923/` 页图）与 **1929 Macmillan Second Printing with corrections**（`alt/vol1/vol1_1929_dli.pdf`，页索引 46＝印刷页 1；页图 `state/audit-vol1-1929/`，200–260 dpi 渲染后 1500×2159 灰度）两印直读比对；`en/` 现读法仅作被检对象，不作依据。
* **边界**：本批只裁 9 条；**未改 `en/`**（改写须经 E 组装配流程与用户批准）；裁定结果已写入 `baseline/errata/errata.jsonl`（E-0005–E-0013）。

## 1 逐条裁定

| 原编号 | 页／位置 | `en/` 现读法 | 1923 初印 | 1929 二印（默认正确文本来源） | 判定 | `classification` | 处置 | 出注 |
| ------ | -------- | ------------ | --------- | ----------------------------- | ---- | ---------------- | ---- | ---- |
| C-01 | p.4 正文 Definition of magic | `umga` | `unga` | **`unga`** | 初印与二印均为 `unga`，`en` 的 `umga` 系转写误读（非印次差异） | `slip_typo` | `direct_correct` | 否 |
| C-02 | p.7 fn1 `l'institut égyptien` | `l'Institut`（大写 I） | `l'institut`（小写 i） | **`l'institut`**（小写 i） | 两印均小写；法语普通名词在书刊名内小写，`en` 大写系转写规范化过头 | `slip_typo` | `direct_correct` | 否 |
| C-05 | p.8 fn3 | `pp. xxiii-xxiv` | `pp. xiii-xiv` | **`pp. xiii-xiv`** | 两印均 `xiii-xiv`；`en` 多写一个 x | `slip_typo` | `direct_correct` | 否 |
| C-08 | p.9 fn5 | `pp. 369-70` | `pp. 309-70` | **`pp. 369-70`** | **两印不同**：初印 `309-70`、二印已订正为 `369-70`；按 D-16 取二印 | `slip_typography`→按契约取 `slip_typo` | `direct_correct` | 否 |
| C-09 | p.10 fn6 右栏 | `Egypt: the Hieratic`（冒号） | `Egypt; the Hieratic`（分号） | **`Egypt; the Hieratic`**（分号） | 两印均分号；`en` 冒号系转写误 | `slip_typo` | `direct_correct` | 否 |
| C-10 | p.10 fn6 右栏 | `Cincinnati, 1914, 34 pp.` | `Cincinnati, 1914. 34 pp.` | **`Cincinnati, 1914. 34 pp.`**（句点） | 两印均句点；`en` 逗号系转写误 | `slip_typo` | `direct_correct` | 否 |
| C-11 | p.10 fn7 | `H. L. Löring` | `H. L. Lüring` | **`H. L. Lüring`**（u＋变音） | 两印均 `Lüring`；`en` 的 `Löring` 系转写误读 | `slip_typo` | `direct_correct` | 否 |
| C-12 | p.11 fn7 续 | `Ein Kopferecept` | `Ein Kyphirecept` | **`Ein Kyphirecept`**（跨行 `Ein Ky-`／`phirecept`） | 两印均 `Kyphirecept`；`en` 词形系转写误 | `slip_typo` | `direct_correct` | 否 |
| C-16 | p.2 fn1 | `Hexenprozess`（z） | `Hexenprocess`（c） | **`Hexenprocess`**（c） | 两印均 `process`（c）；`en` 的 `prozess` 系按现代德语正字回改，非原书读法 | `slip_typo` | `direct_correct` | 否 |

**要点**：9 条中 8 条为两印同读、`en` 单方偏离（转写误读或规范化过头），1 条（C-08）为两印真实异文且二印已订正。按 D-16，全部取重印读法，均属手滑类，直接改正不出注。

## 2 两印一致而 `en` 偏离的成因归类（供 E 组装配防复发）

1. **连合字母误读**（C-02、C-11、C-16 类）：1929 二印小字斜体使用 Æ／æ 连合字母与 ü 变音符，读图或转写时易被回改为 `Ae`／`oe`／`o`。核查结论：p.7 `Ægypten`／`Ægypter` 与 p.11 `ægypt.` 在两印均为连合字母，**与 `en` 的 `Ägypten`／`Ägypter`／`aegypt.` 属同一读法的不同编码呈现，不构成异文**，故未列入上表（仅作口径说明）。
2. **罗马数字计数**（C-05）：`xiii` 与 `xxiii` 相差一个 x，小字密排下易漏。
3. **标点与变音符**（C-09、C-10）：分号／冒号、句点／逗号在 1200 dpi 以上仍需裁片放大。
4. **现代正字回改**（C-16）：`process`→`prozess` 属编辑性"更正"，违反 R-08 不得静默改字；已按原书保留。

## 3 命令与证据

| 项 | 内容 |
| -- | ---- |
| 1929 二印页图 | `state/audit-vol1-1929/read1929_p01..p12.jpg`（1500×2159 灰度；`pymupdf` 260 dpi 渲染后 Lanczos 缩放） |
| 页偏移 | 1929 DLI PDF 页索引 46＝印刷页 1（由 `alt/vol1/vol1_1929_zl-a67d0506.pdf` 的 PDF 页标签 `startpage 46, style D` 交叉确认） |
| 裁片 | `c1929_p2_fn_left`（`Hexenprocess`）、`c1929_p7_fn`／`c1929_p7_right`（`institut`、`Ægypten`）、`c1929_p9_fn`（`Altägyptischen`、`369-70`）、`c1929_p10_fn`（`;`、`1914.`、`Lüring`）、`c1929_p11_fn`／`c1929_p11_bottom`（`ægypt.`、`Kyphirecept`、`Ibid,`） |
| 直读者 | 主代理直接读图核对 p.4／p.2／p.7／p.9／p.10／p.11／p.3（子代理通道 `Access Denied` 失败后按用户“子代理失败就自己做”规则转主代理执行） |
| 子代理留痕 | `state/audit-vol1-1929/ocr1_1929_p1-6.md`、`ocr1_1929_p7-11.md`（含失败记录；其“`Aegypten` 无变音”结论经主代理复核为连合字母误读，未采纳） |

## 4 后续

1. **E0／E1 装配**：9 条改正须在 E 组装配时落到 `en/Volume_I.../01_Introduction.md`；本批不动 `en/`，改写前须你批准（E0 试点归并流程）。
2. **I2 同步**：E-0005–E-0013 已入机器源，`errata.md` 已重渲染；后续 B／C／D 组继续增量登记。
3. **防复发**：第 2 节四类成因建议写入 E 组装配检查清单（连合字母、罗马数字、标点、现代正字回改）。
