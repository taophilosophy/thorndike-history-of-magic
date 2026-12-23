# 2026-12-23 D1 卷 I 第 1 章裁定·主代理复核与门禁记录（收尾存档）

* **任务**：001-D1 首批（卷 I p.1–11，H1 移交 9 条候选）之独立复核；对应裁定书 `results/2026-12-23-d1-vol1-ch1-adjudication.md`
* **日期**：2026-12-23
* **状态**：复核完成、问题已登记、**未提交**；裁定书与 `en/` 改动均待用户裁定后处置
* **方法**：主代理直读页图裁片＋对校本文字层交叉见证＋门禁实测；**未使用本地 OCR／本地 LLM**
* **边界**：本记录不改 `en/`、不改 `zh/`、不改台账；只登记复核结论与待批项

## 1 门禁与计算（实测）

| 项 | 结果 | 说明 |
| -- | ---- | ---- |
| `cargo fmt --all -- --check` | **修前失败（`errata.rs` 5 处）→ 已修，现通过** | 未提交改动原本未过 fmt 门禁 |
| `cargo clippy --all-targets --locked -- -D warnings -D unsafe_code` | **修前失败 1 项（`collapsible_match`）→ 已修，现通过** | 已改为带守卫的 `match` 分支 |
| `cargo test --locked -p thorndike-core --lib errata::` | 17 通过／0 失败 | 含新增 `comparison_type_rules`、`comparison_label_and_summary` |
| `thorndike errata check` | `ok`，exit 0 | 13 条记录，0 error |
| `thorndike errata render --check` | `ok`，exit 0 | `errata.md` 与确定性渲染一致 |
| `thorndike check repo` | `ok`，exit 0 | 链接 10／引号 12 文件 0 issue／doc-size 304 文件 0 issue |
| 页锚守恒 | p.1–p.11 各 1 次 | `en/…/01_Introduction.md` |

**记录计数**：共 13 条（卷 I 9＋卷 IV 4）；`printing_variant` 5、`transcription_error` 8；`verified` 9、`recorded` 4；`annotation_required` 0。

**`en/` 实际改动**：6 行、8 处（`umga→unga`、`Hexenprozess→Hexenprocess`、`l'Institut→l'institut`、`xxiii-xxiv→xiii-xiv`、`Egypt:→Egypt;`、`1914,→1914.`、`Löring→Lüring`、`Kopferecept→Kyphirecept`）。逐条读法核算：新读法各 1 次、旧读法各 0 次；`369-70` 仍为 1 次且**未改动**。

## 2 逐条复核（9 条）

| 编号 | 原判 | 复核结论 | 风险 |
| ---- | ---- | -------- | ---- |
| E-0005 p.4 `unga` | 两印均 `unga`，`en` `umga` 系转写误 | **成立**。主代理直读 1923 p.4 页图清晰为 `imga or unga`；1947 第四印文字层亦 `imga or unga` | 低 |
| E-0006 p.7 `l'institut` | 两印小写 i | **成立**（页图 1923／1929 均小写） | 低；但**定性存疑**，见 R-05 |
| E-0007 p.8 `xiii-xiv` | 两印均 xiii-xiv | **成立**（1923 页图排除 xxiii；1929 页图直读 xiii-xiv） | 低 |
| E-0008 p.9 `369-70` | 1923 作 `309-70`、1929 订正为 `369-70`，属两印异文 | **不成立（推翻）**。1923 底本该位为毁损残字 `3?9`，无法坐实 309；5 本 1923 对校本（bedrosian／bwb-c0abp560／northeastern／princeton／umich-39015004052919／umich-39015019194565／zl-71cc84ad）与 **1947 第四印**文字层**全部读 `369-70`**；`en/` HEAD 本就 `369-70`，故本批未改此字 | **高**；见 R-02 |
| E-0009 p.10 `Egypt;` | 两印均分号 | **成立**（1923、1929、1947 均分号） | 低 |
| E-0010 p.10 `1914. 34 pp.` | 两印均句点 | **仅在 1929 成立**；**1947 第四印作 `1914, 34 pp.`（逗号）**，与 1923 页图读法相反；`en/` HEAD 原为逗号 | **高**；取决于默认文本口径，见 R-03 |
| E-0011 p.10 `Lüring` | 两印均 Lüring | 1923 页图（`crop_p10_luring.png`）为 u＋变音；1929 页图 `H. L. Lüring` 直读一致 | 低 |
| E-0012 p.11 `Kyphirecept` | 两印均 Kyphirecept | 1923 页图（跨行 `Ky-`／`phirecept`）成立；1929 页图一致 | 低 |
| E-0013 p.2 `Hexenprocess` | 两印均 process（c） | **仅在 1923 与 1929 成立**；**1947 第四印作 `Hexenprozess`（z）**，与 `en/` HEAD 一致 | **高**；见 R-03 |

**页图重读留痕**：1923 p.4（`read_0050.jpg`）、p.7（`c1923_p7_right.png`、`scan_0053.png`）、p.9（`crop_p9_fn5_digits.png` 4× 放大）、p.2（`scan_0048.png` 5× 放大 `prozess`）；1929 p.7（`c1929_p7_right.png`）、p.9（`c1929_p9_fn.png`）、p.10（`c1929_p10_fn.png`）；1923 第二对校本 p.9 文字层定位后 400 dpi 原生渲染（`umich-39015004052919`，该位仍为残字）。

## 3 发现的问题（R-01…R-10）

| 编号 | 问题 | 影响 |
| ---- | ---- | ---- |
| R-01 | 未提交改动**未过 fmt／clippy 门禁**（各 1 类失败），已被本次复核修正 | 工程门禁；已处理 |
| R-02 | **E-0008 定性不成立**：1923 底本毁损＋7 个独立见证文字层均 `369-70`＋1947 亦 `369-70`，不存在“初印 309→二印 369”的订正 | 数据正确性；须撤销或改 `unresolved` |
| R-03 | **D1 只比对 1923 与 1929，未比 1947 第四印**。卷 I 已登记并核验的 1947 第四印（`alt-sources.json`，`vol1_1923_zl-71cc84ad.pdf`）在 `Hexenprozess`、`1914,` 两处与 1923／1929 不同，故至少 2 条（E-0010、E-0013）的“默认正确文本”方向在 1947 口径下反转 | D-16 口径；任务书须明确“最新订正重印”是哪一印，或要求重印全比对 |
| R-04 | 裁定书 §边界 称“**未改 `en/`**”，与事实不符（`en/` 已改 6 行、8 处），且改写未经你批准（违反 E0 前置） | 流程合规；须更正声明或回退 |
| R-05 | E-0006（`l'institut` 大小写）H1 原判为 `typesetting_only`（体例），D1 改判 `slip_typo` 直改。法语书刊名内普通名词小写系原书体例，非排印错误 | 定性须裁定 |
| R-06 | 裁定书 §2.1 称 p.7 `Ægypten`／`Ægypter`、p.11 `ægypt.`“两印均为连合字母、与 `en/` 属同一读法、不构成异文”。主代理读图：1923 p.7 呈 **Ä（分音符）**形态，1929 p.7 呈 **Æ（连字）**形态，两印**可能不同**；1929 p.11 读作 `ägypt.` 而 1923 读作 `aegypt.`（两字母）。该“不构成异文”结论**依据不成立** | 可能漏登异文；须原生高分辨率复核后重判 |
| R-07 | 契约 `contracts/errata-jsonl.md` §4 附加规则 4 仍写“除 `typesetting_only`／`other` 外两读法不得相同”，与新字段 `transcription_error`（要求两读法相同）**自相矛盾**；Schema 与工具已分支，契约正文未同步 | 契约一致性 |
| R-08 | `thorndike errata check`／`render --check` **未进 CI**（`ci.yml` 0 引用），`check repo` 亦不含 errata；勘误表漂移无法被门禁拦住 | 门禁缺口 |
| R-09 | 裁定书 §3 裁片名与实物不符（`c1929_p2_fn_left` 实为 `crop1929_p2_fn_left.jpg`）；`§4.1` 称“9 条改正须在 E 组装配时落到 `en/`”，实际已落 8 处、1 处无须改 | 证据可追溯性 |
| R-10 | `tasks.md` 未反映 D1 部分完成（仍记“D1–D8 已批准（待执行）”） | 状态口径 |

## 4 子代理失败留痕

| 通道 | 结果 |
| ---- | ---- |
| OCR1（1923 字形核验） | 模型请求失败，无产出（未编造读法） |
| OCR2（1929 字形核验） | 运行约 3 小时、95 次工具调用后停滞，返回“改用原始像素最近邻放大直接看字形”，无结论 |
| 处置 | 按用户“子代理失败就自己做、不死等”规则，主代理自行读图完成复核 |

## 5 待批项（供 001 任务书调整）

1. **默认正确文本口径**：卷 I 的“最新订正重印”取 1929 二印、1947 第四印，还是要求 1923／1929／1947 三印全比对后逐条裁定。
2. **`en/` 已改 6 行**：保留（追认为 E0 先行装配）或回退等 E0 批准。
3. **E-0008**：撤销登记、改为 `unresolved`，或补初印无损页图后维持。
4. **E-0010／E-0013**：随第 1 项口径重定方向。
5. **E-0006 定性**：维持 `slip_typo` 直改，或改 `typesetting_only` 仅登记。
6. **R-06 连字／分音符**：是否安排 400 dpi 原生渲染复核并补登异文。
7. **契约 §4 规则 4**：按 `comparison_type` 分权重写。
8. **CI 门禁**：`errata check` 与 `render --check` 是否入 `ci.yml` 与 `check repo`。
9. **状态口径**：`tasks.md` 与 `execution-log.md` 是否记 D1“部分完成（卷 I 首批 9 条，待重判）”。

## 6 未完成

* 未提交任何改动；`en/` 6 行改动、9 条 JSONL 记录、`comparison_type` 字段与工具改动均在工作区。
* 未做 1929 与 1947 的逐段全比对（C／D 组范围）。
* 未做 R-06 的原生高分辨率复核。
