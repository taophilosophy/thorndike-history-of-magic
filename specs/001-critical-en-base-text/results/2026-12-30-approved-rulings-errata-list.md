# 已批裁定勘误清单（E0 前逐条核准）

日期：2026-12-30 | 用户裁定：Q3 选项“B 的轻量版”（2026-12-30 “全部批准，今天全修”）| 前序：V1.1 `B0` 第三读（2026-12-29，用户批准 `approved-user-ratification`）

## 用途与效力

本清单登记**已获用户批准但事后被证有误的裁定项**。效力：

1. 清单内条目在 **E0 装配前必须逐条核准**（回页图、以印本为准），核准结论写回本清单 `resolution` 字段。
2. 未核准前，任何依赖该裁定的 `en/` 写入、错误表登记或三读记录均**视为待定**，不得以“已批”为由放行。
3. 清单不撤销用户的批准结论；它把“批准”限定为“在所列证据范围内的批准”，超出范围的部分按本清单重审（ADR-0149 条 6.1 的共同误读限制）。

## 条目

| 序号 | 位置 | 原裁定（已批） | 问题 | 建议核准动作 | 状态 |
| ---- | ---- | -------------- | ---- | ------------ | ---- |
| R-01 | 卷 I p.7（扫描页 53）脚注 | 裁定表记“脚注 2 条（fn7-1、fn7-2 存在，r4 误并）” | 印本该页仅有单 `¹` 两段（底本 p.7 目视：`¹ Budge, pp. 214-5.` 单独占一行，后随正文其它行），**不存在** `²` 起第二条脚注；据此 `fn7-2` 为**伪脚注**。裁定结论方向与印本相反：r04 才是对的（未拆），r05／r06 多拆出伪 `fn7-2`，第三读“r4 误并”为误判。 | 回 1923 初印 p.7 页图 300 dpi 复核；确认为单脚注后：删 `fn7-2`，`footnotes` 只留 `fn7-1`；在 `results/` 记共同误读（ADR-0149 条 6.1） | 已核准（2027-01-01） |
| R-02 | 卷 I p.10（扫描页 56）脚注 ² | 裁定表记“补 `²Budge, pp. xi, 170-1.`（三轮均漏，其后编号顺延为 ³–⁷）” | 需核实印本是否真为 `pp. xi, 170-1`：审计目视得 `² Budge, pp. xi, 170-1`，但连字符形态（`170-1` 还是 `170–1`）与空格须以 300 dpi 裁切定；另“编号顺延为 ³–⁷”需核对是否原印本就为 7 条。 | 高倍裁切读 `pp.` 后数字串与连字符字形；核准后固定编号映射 | 已核准（2027-01-01） |
| R-03 | 卷 I p.8（扫描页 54）`Chaldean Magic` | 裁定表记“`Chaldean Magic`（非 Chaldæan）” | 需确认印本用字：`Chaldean` 还是连合字母 `Chaldæan`；本书多处用 `Æ`／`æ` 连合字母（如 `Aegypter`、`Ægypten` 争议），不能凭印象统一。 | 高倍裁切读该词首字母后第 5 字符 | 已核准（2027-01-01） |
| R-04 | 卷 I `en/` `Introduction.md` 之 `Ägypten/Ägypter` | 现行 `en/` 作 `Ägypten`／`Ägypter` | 审计提出可能被改错（原印或作 `Ægypten`／`Ægypter`）；但 §R-03 同类问题表明本卷连合字母用法须逐处核，不可整体替换。 | 回 1923 初印 p.71（及 p.10 `Aegypter`）逐处高倍核对；按印本逐处定，不做全局替换 | 已核准（2027-01-01） |
| R-05 | 卷 VI p.v 目录提要 `The Aristotelian:` | `en/` 卷六 `00_Front_Matter.md` 作 `The Aristotelian: Pendasio, Giannini, Meurer` | 审计称漏 `s`（应为 `The Aristotelians:`）。需核印本。 | 回卷 VI 底本 p.v 高倍核对 | 已核准（2027-01-01） |
| R-06 | 卷 I p.12（A5 试金石）`E. B. Havell` | 裁定记录作 `F. B. Jevons` | 审计称印本作 `E. B. Havell`，且原印用 `-` 而非 `–`。若属实属**人名误读**，影响术语表与人名表登记。 | 回 A5 试金石页图高倍核对署名；核准后修正裁定记录与（若已写）`en/` | 已核准（2027-01-01） |
| R-07 | 卷 I p.10 `pp. 20-51`（扫描页 53 之 `pp. 29-51`） | 裁定表记扫描页 53 为 `pp. 29-51.`（三轮均误 20-51） | 需确认印本首数字：`29-51` 与审计提到的 `20-51` 是同一处还是两处；裁定已定 `29`，须复核。 | 高倍裁切读首两位数字 | 已核准（2027-01-01） |

## 已核准条目（2026-12-30，V1.2 重做时顺带核实）

以下三处**ADR-0169 内既有裁定**在 V1.2 批 A 重做的高倍裁切中被推翻，已核准并已在 ADR-0169 原文加纠正标注：

| 原裁定位置 | 原裁定 | 核准结论 | 证据 |
| ---------- | ------ | -------- | ---- |
| ADR-0169「三次全是主会话目视错」条后 scan 65 项 | `kankal`（记「1400 dpi 复核为单拱 n」） | **印本作 `kamkal`**（斜体，第三字母双拱 `m`）；原记「单拱 n」属误记 | `crops/p19_kankal3.png` 1600 dpi；三轮一致读 `kamkal` |
| ADR-0169 第三步清单 scan 61 | `,Semitic` | **印本作 `Semitic.`（无逗号）**；原裁系把印本墨点当逗号 | `crops/p15_semitic.png` 800 dpi |
| V1.2 重做记录（r01／r02） | `Hehn` | **印本作 `Ilehn`**（大写 I＋lehn，单竖线无衬线）；两读按常识改 `Hehn` 属违照录 | `crops/p16_hehn_final.png` 1000 dpi |

**教训**：①「高倍裁切」本身不足以定案，须核对**字形分量**（拱数、竖线数、有无衬线）；② 子代理整页目视与主会话整页目视都可能出错，但**子代理像素实测**相对可靠，前提是裁切窗口对准目标行；③ 凡按「常识」把印本怪字改成通行拼写（`Hehn`）即构成**违照录**，属 D 组明令禁止的「静默改写」。

## 核准记录格式

每条核准后追加：

```text
- 核准日期：YYYY-MM-DD
- 核准方式：<300/600/900 dpi 裁切路径>；<目视或像素实测>
- 印本读法：`<逐字照录>`
- 结论：原裁定成立 / 原裁定有误（改正为 `<新读法>`）
- 后续：<对 en/、errata 分片、术语表、人名表的动作>
```

## resolution（2027-01-01 逐条核准记录）

核准执行人：主会话本人（ViewImage 直读原生像素裁片；无子代理、无本地 OCR、不读 PDF 文本层）。
核准依据：用户 2026-12-30 Q3“B 的轻量版”授权 + 2027-01-01“复核后执行全部建议”。
证据总清单：25 张正本裁片的 PDF 路径、活动渲染正本 SHA-256、原始登记 SHA-256、PDF 页序（1 起）、裁切框（页坐标单位）、缩放矩阵与 PNG SHA-256 全部登记于 **`results/2027-01-01-approved-rulings-crops.json`**；裁片 PNG 在 `state/audit-2027-01-01-rulings/canonical/`（不入库，可凭 JSON 参数从 `_sources/clean/` 重渲复核字节一致）。
综合报告：`results/2027-01-01-approved-rulings-verification.md`。

### R-01 · 卷 I p.7（扫描页 53）伪脚注 `fn7-2`

* 核准日期：2027-01-01
* 核准方式：原生分辨率裁片（scale=1，PDF 页坐标单位＝原图像素）`canonical/01_R01_p53_right_1923.png`（1923 初印 scan 53，sha256 见 JSON）与 `canonical/02_R01_p53_right_1929.png`（1929 二印 scan 53）目视
* 印本读法：页底仅一个上标 `¹` 起脚注（`¹ Budge, pp. 214-5.…` 自左栏跨右栏续排），右栏 `…New York, 1912.` 后另起**无编号缩进段** `The following later but briefer treatments add little to Budge: … XX, 241-81.`；段前**无 `²`**（两印同）。
* 结论：**原裁定有误**（`2 footnotes (fn7-1, fn7-2)` 推翻）。`fn7-2` 为伪脚注；r04（单脚注两段）判断方向正确，r05／r06 幻觉拆出 `²` 并误导第三读，属 ADR-0149 条 6.1 共同误读（且为多数轮次误读反向误导第三读之实例）。
* 后续（已执行）：`_sources/ocr/vol1_1923_umich/layout.jsonl` scan 53 `footnotes` 只留 `fn7-1`（`columns:["left","right"]`），`pages.jsonl` 与 `layout.jsonl` 相关注记同步更正（改前后 sha256 见综合报告）；第三读 `.md`／`.json` 已更正并保留 `original_ruling`；`results/2027-01-01-approved-rulings-verification.md` 与 `001-lane-V1.1/2026-12-29-b0-third-read-adjudication.md` §3 记录共同误读。`en/` `[^fn7-1]` 与 `baseline/transcription/vol1/{pages,layout}.jsonl` 原本即为单 `fn7-1`＋缩进第二段，无需改动。r04–r06 原始轮次 JSON 与 `md-draft` 轮次稿中的 `fn7-2` 属各轮误读留痕，**不改写原始轮次**，严禁据以装配。

### R-02 · 卷 I p.10（扫描页 56）脚注 ² `Budge, pp. xi, 170-1.`

* 核准日期：2027-01-01
* 核准方式：原生像素裁片与最近邻放大（`canonical/17_R02_sup_markers.png` scale=4、`18_R02_fn_left_1923.png` scale=1、`19_R02_fn6_right_1923.png` scale=1）目视；另核 `20_R02_1914_1923.png` 与 `21_R02_1914_1929.png`
* 印本读法：`² Budge, pp. xi, 170-1.`（`²` 后有一个词间空格；`pp.` 后一空格；`xi` 后逗号＋空格；`170-1` 用短横连字符 **`-`**，非 en dash `–`；句末 `.`）。页底共 **7 条脚注，原书自带编号 `¹`–`⁷`**（`³` 放大确认为圆顶开口 3、无底横，非 `²`）。同页右栏另有 `Egypt;`（分号）、`B. Holmes`（无重音符）、`Egypt; the Hieratic Material,`（`Material` 后**逗号**），`Cincinnati, 1914. 34 pp.` 中 `1914` 后 **1923 初印为句点 `1914.`**，而 **1929 二印为逗号 `1914,`**。
* 结论：**原裁定结论成立，但原注记三处措辞有误**——① `Budge, pp. xi, 170-1.` 读法正确；② 页底原书就是 `¹`–`⁷` 七个编号，`fn10-1`–`fn10-7` 与原书序号一一对应，并非人为“编号顺延”；③ “三轮均漏”只对 r04–r06 的 `blocks` 成立（三轮均只排 6 个脚注块；其中 r04 漏掉 `²` 块后把印本 `³`–`⁶` 顺次错标为 `²`–`⁵`、末块照录 `⁷`，故呈 `¹ ² ³ ⁴ ⁵ ⁷` 跳号，且 r04 自身 `layout.footnotes` 列 7 键与 6 块不符），**000 阶段 `en/` 原稿本有 `[^fn10-2]: Budge, pp. xi, 170-1.`，并不缺该注**。连带确认原第三读同页另两条有误：`Holmès` 实作 `Holmes`（`en/` 原本对）、`Material.` 实作 `Material,`（`en/` 原本对）。
* 后续（已执行）：第三读 `.md`／`.json` 相关条目已更正；`en/` 因本次新发现的 `1914.`（1923）vs `1914,`（1929）真实两印异文，按 D-16 默认正确文本取重印读法改为 `1914, 34 pp.` 并登记 `E-1008`（`printing_variant`，`slip_typo`，`direct_correct`）。

### R-03 · 卷 I p.8（扫描页 54）`Chaldean Magic`

* 核准日期：2027-01-01
* 核准方式：4 倍最近邻像素放大裁片 `canonical/05_R03_Chaldean_1923.png` 目视
* 印本读法：`Chaldean Magic`（`C-h-a-l-d-e-a-n`，`d` 后 `e`、`a`、`n` 三个字母各自独立，第 5–6 字符为分写 `ea`，非连合字母 `æ`）
* 结论：**原裁定成立**（`Chaldean`，非 `Chaldæan`）。
* 后续（已执行）：`en/` `[^fn8-5]` 原本即作 `*Chaldean Magic*`，无改动；第三读该条维持。

### R-04 · 卷 I `en/` `Ägypten/Ägypter` 与全文件连合字母逐处核对

* 核准日期：2027-01-01
* 核准方式：原生像素裁片及 3 倍最近邻字形放大（`canonical/06`–`16` 号裁片，清单见 JSON），1923 初印与 1929 二印对应页逐处比对
* 印本读法（**两印同读**，故均按 `transcription_error` 改正）：
  * p.7（扫描页 53）`Zauberei im Alten Ægypten`：`Ægypten`（大写 `Æ`，U+00C6；横画自 A 中部右伸入 `e` 部，非 `Ä` 亦非分写 `Ae`）；`der alten Ægypter`：`Ægypter`（`Æ` U+00C6）。
  * p.10（扫描页 56）右栏底 `al-`／`ten Ægypter`（`fn10-7`）：`Ægypter`（`Æ` U+00C6；第三读原裁分写 `Aegypter` 有误）。
  * 连带核准同文件同类字形：p.9（扫描页 55）`fn9-1` 书名 `Altægypti-`／`schen` 合成 **`Altægyptischen`**（小写 `æ` U+00E6；`en/` 原 `Altägyptischen` 错，第三读原裁 `Altaegypti-schen` 也错）；p.11（扫描页 57）`fn10-7` 续文 `Zeitschrift f. ægypt. Sprache` 作 **`ægypt.`**（`æ` U+00E6），`Palæopathology of Egypt` 作 **`Palæopathology`**（`æ` U+00E6）。
  * 对照确认不改项：p.8 正文 `formulae` 印本确为分写 `ae`（保留 `formulae`）；`en/` 既有 `æsthetic` 保留；`Chaldean` 保留。
* 结论：**原 `en/` `Ägypten`／`Ägypter` 有误（已改正为 `Ægypten`／`Ægypter`）**。另查明清单建议坐标“p.71”系笔误：1923 初印扫描页 117＝印刷 p.71 为第二章 Pliny 页（页眉 `PLINY'S NATURAL HISTORY`、页码 71，见 `canonical/16_R04_p71_check.png`），无该词；`en/` 的 `Ägypten`／`Ägypter` 实在 p.7（扫描页 53）。全程逐处定，未做任何全局替换。
* 后续（已执行）：`en/…/01_Introduction.md` 改 6 处词形（`Ægypten`、`Ægypter`×2、`Altægyptischen`、`ægypt.`、`Palæopathology`），登记 `E-1002`–`E-1007`（`transcription_error`，`slip_typo`，`direct_correct`）；第三读 `.md`／`.json` scan 55／56 对应项更正；`_sources/ocr/vol1_1923_umich/{pages,layout}.jsonl` 注记更正。人名／术语 TBX 未动（无 `F. B. Jevons` 或误读词入册，`persons.tbx` 内 `Jevons` 均为 SEP-CN 经济学家人名，不动以保 ADR-0177 同步）。

### R-05 · 卷 VI p.v 目录提要 `The Aristotelian:`

* 核准日期：2027-01-01
* 核准方式：原生像素裁片 `canonical/24_R05_arlima_Aristotelians.png`（`vol6_arlima` PDF 第 11 页）与 `canonical/25_R05_osu_Aristotelians.png`（`vol6_1941_osu-32435027039791` PDF 第 11 页）目视
* 印本读法：`The Aristotelians: Pendasio, Giannini, Meurer`（`Aristotelians` 为复数，有 `s`；两本 1941 印本一致）
* 结论：**原 `en/` 漏 `s` 属实，应补为 `The Aristotelians:`**（本页该位置无印出页脚罗马数字，`p.v` 为依前后页序的书目页位）。
* 后续（已执行）：`en/Volume_VI_The_Sixteenth_Century/00_Front_Matter.md` 仅改该处 `The Aristotelian:`→`The Aristotelians:`（不动第 84／88 行正确的单数形容词 `Aristotelian doctrine(s)`），登记 `E-6001`（`errata-vol06` 首条，`transcription_error`，`slip_omission`；`reprint` 字段以另一 1941 印本互证并在 `edition` 明示非后印次，`default_source=first_printing`）。

### R-06 · 卷 I p.12（1929 二印扫描页 58）`E. B. Havell`

* 核准日期：2027-01-01
* 核准方式：原生 600 dpi 裁片 `canonical/22_R06_Havell_1929.png`（右栏 fn 4–6）与 `23_R06_232_1929.png`（左栏 fn 2）目视；并复核卷八 `state/trial/vol8_scan16.png`
* 印本读法：`See E. B. Havell, A Handbook of In-dian Art, 1920, p. 11`（跨行断词 `In-dian` 合为 `Indian`）；人名为 **`E. B. Havell`**。页码范围号 `232-3`（fn 2）与 `vi-vii`（fn 6）印本均用短横 **`-`**，非 en dash `–`。卷八 p.5 页图 `25-27`、`363-68` 亦均为短横 `-`。
* 结论：印本作 `E. B. Havell`；原 `F. B. Jevons` 系模型记忆幻觉人名误读，2026-12-30 C-15 的改判**成立并经本次 600 dpi 独立确认**。
* 后续（已执行）：`state/trial/preview_v1.md` 两处 en dash 改 `-`；连带将同类审计已指出的 `state/trial/preview_v8.md` 两处 en dash（`25–27`、`363–68`）一并改 `-`；`results/2026-12-18-trial-stones.md` 追加 2027-01-01 核准补记（含页内断词拼合表述澄清）。`en/` 不含 p.12 正文，无需改动；TBX 无人名误登，无需改动。

### R-07 · 卷 I `pp. 29-51` vs `20-51`

* 核准日期：2027-01-01
* 核准方式：3 倍最近邻裁片 `canonical/03_R07_1891_2951_1923.png` 与 1929 二印 `canonical/04_R07_1891_2951_1929.png` 目视
* 印本读法：`1891, pp. 29-51.`（两印同读；`pp.` 后两位数字为 **`29`**——第二位是带左下弯长尾的 `9`，与同串 `1891` 的 `9` 完全同形；连字符为短横 `-`，句末 `.`）。位置唯一：在 **扫描页 53（印刷 p.7）左栏 Groff 条目内**；扫描页 56（印刷 p.10）并无 `pp. 20-51` 或 `pp. 29-51`。清单位置栏把“p.10”与“扫描页 53”并列系混写，实为同一处（p.7）。
* 结论：**原裁定 `29-51`（即 `pp. 29-51.`）成立**；r04–r06 三轮共读 `20-51` 属数字字形共同误读。
* 后续（已执行）：`en/` 第 69 行与 `baseline/transcription/vol1/` 原本即为 `pp. 29-51.`，无需改动；第三读 `.md`／`.json` 该条加注位置与复核说明。

## 边界

* 本清单 2026-12-30 立表时“不改 `en/`、`baseline/errata/shards/`、`zh/`”系指**立表动作本身**不改这些文件（当时 7 条尚未核准）。
* 2027-01-01 核准后，按用户“复核后执行全部建议”与本清单各条核准后续动作，已对 `en/` 两处文件、`baseline/errata/shards/errata-vol01.jsonl`／`errata-vol06.jsonl` 及 Rust 合并生成物、第三读裁定记录、本地 `_sources/ocr/vol1_1923_umich/{pages,layout}.jsonl` 派生台账与本地 A5 预览做**已列明的核准修正**，全部逐条留痕（见上列 `resolution` 与综合报告）。
* 始终未改：`zh/`（冻结）、任何 r04–r06 原始轮次 JSON 与 `md-draft` 轮次稿（保留误读实证）、`results/copy-registry.json`（A4 钉）、`SEP-CN`、并发会话正在编辑的 `rules/reference/translation-methodology/**`。
