# `rounds` JSON 记录契约（001-B0）

* 状态：生效（2026-12-25，随 ADR-0154 审计整改补建；此前模块文档引用但文件缺失）
* 上位：`specs/001-critical-en-base-text/spec.md` §3、任务书 R-16–R-19、ADR-0143、ADR-0154
* 工具：`thorndike rounds check|compare|alto`（`thorndike-core/src/rounds.rs`，纯 Rust，禁 `unsafe`）

## 1 文件与命名

* 每轮一文件：`rounds/<页>_r<轮>.json` 或 `round.jsonl`；JSON／JSONL 均为 UTF-8。
* `.jsonl` 每文件只允许**一条**非空记录行；多条即 `E_ROUNDS_JSON`。
* 目录输入会递归收集 `.json`／`.jsonl`；跳过符号链接；递归深度上限 64 层。

## 2 记录字段

| 字段 | 类型 | 必填 | 说明 |
| ---- | ---- | ---- | ---- |
| `volume` | number | 是 | 1–8 |
| `copy_id` | string | 是 | 副本 id，与 `baseline/sources.json`／`alt-sources.json` 口径一致 |
| `scan_page` | number | 是 | 扫描页，≥1；页序须连续 |
| `printed_page` | string | 是 | 印刷页标签 |
| `round` | number | 是 | 轮次号；同一 `(copy_id, scan_page)` 下不得重复 |
| `status` | string | 是 | `ok`／`unclear`／`missing`／`blank`／`unreadable` |
| `languages` | string[] | `ok` 时必填 | BCP 47 形状的标签，非空 |
| `scripts` | string[] | `ok` 时必填 | ISO 15924 形状的四字母代码，非空 |
| `layout` | object | `ok` 时必填 | `running_head`（left／center／right 字符串）、`columns`（1–2）、`margin_headings`（页边段落小标题）、`footnote_columns`（0–2）等 |
| `blocks` | object[] | `ok` 时必填且非空 | 见 §3 |
| `text` | string | `ok` 时必填 | 整页文本，须等于各 block `text` 以空行拼接 |

## 3 block 字段

| 字段 | 类型 | 必填 | 说明 |
| ---- | ---- | ---- | ---- |
| `order` | number | 是 | 正数且**严格递增**（同一页内不得相等） |
| `kind` | string | 是 | `heading`／`body`／`quote`／`list`／`footnote`／`margin`／`table`／`caption`／…（见 `KINDS`） |
| `lang` | string | 是 | BCP 47 形状 |
| `lines` | string[] | 是 | 非空；元素须全为字符串 |
| `text` | string | 是 | 须等于 `lines` 以换行拼接 |
| `id` | string | 否 | 可选；存在时须非空且同页唯一（B0 既有记录无此字段，故不强制） |

## 4 比较（`rounds compare`）

* 分组键：`(copy_id, scan_page)`；同一组内 `round` 重复即 `E_ROUNDS_DUP`，重复项不参与共识。
* 共识：**至少 3 个不同轮号**的 `ok` 记录，正文、标点、结构（`layout_signature`）、语言／文字集合全部一致，且无 `[unclear]`／`[?]` 标记；否则 `needs_extra_round`。
* **页边与脚注按多重集双向对称差比较**（ADR-0169 事故修复，2026-12-30）：两类块在页内位置属版式观测差，故不按流比；但**两侧各自缺失的条目与重复条数不等都必须报出**。原实现只做 `other.difference(&base)` 单向差集并用 `BTreeSet` 去重，导致「基准轮独有脚注／独有页边提要／重复脚注条数不等」三条路径全部误判共识（最小夹具三例均已作为回归单测固化）。
* `diff_counts` 保留**原始层计数**：`wording`（正文流）、`punctuation`、`margin`、`footnote` 四键各自累加原始条数，不因是否进入 `differences` 而省略；`layout` 仍含 `layout_signature` 差与 `whitespace` 计数。
* `differences` 每条含 `margin`／`footnote` 分项条数，供逐条裁定定位。
* 输出 `rounds-compare.jsonl` 按分组确定性排序；同一输入两次运行字节一致。

## 5 ALTO 4.4 导出（`rounds alto`）

* 根 `alto`（`ns-v4`，`SCHEMAVERSION=4.4`）；`Page` 必带 `ID`（`page_1`）与 `PHYSICAL_IMG_NR`（ALTO 4.4 XSD 中唯一两个 `use="required"` 的属性），并输出 `PRINTED_IMG_NR`／`LANG`／`OTHERLANGS`／`BASEDIRECTION`。
* **`Page@WIDTH/HEIGHT`**：ALTO 4.4 XSD 为 `use="optional"`，但 NDNP OCR Profile v1.20 要求必填。取严执行：记录登记 `layout.page_size`（`{width, height}` 正数）时按 `MeasurementUnit`（像素）输出；未登记时省略且不臆造，由 `rounds check` 报 `W_ROUNDS_PAGE_SIZE`。
* **几何属性**：块的 `bbox`（`[x, y, w, h]`）与行的 `line_bbox`（`[[x, y, w, h], …]`，按行下标）存在且形状合法时，输出 `HPOS`／`VPOS`／`WIDTH`／`HEIGHT`；缺失或非法（长度不为 4、非数值、负坐标、宽高非正）一律视为未登记并整体省略，不产出半截属性。ALTO 4.4 中这些属性均为 `use="optional"`，故省略仍 schema-valid。
* `TextBlock` 的 `TAGREFS` 与 `Tags/OtherTag@ID` 使用 `kind_<kind>`；`OtherTag@ID` 与 `LABEL` 均做 XML 转义。
* 文本中的 `&`、`<`、`>`、`"`、`'` 转义；XML 1.0 不允许的控制字符（除 Tab／LF／CR 外 < 0x20）在导出前剔除，保证输出可解析。
* 导出只读输入，`--out` 原子写。
* **验证证据**：导出件已用官方 `alto-4-4.xsd`（`altoxml/schema` v4）做真实 XSD 校验，`VALID`（2026-12-30）。该 XSD `import` 的 xlink schema 取自 `https://www.w3.org/1999/xlink.xsd` 并为 `xlink:simpleLink` 补语义等价别名（该 2008 版将简单链接属性组名为 `simpleAttrs`；loc.gov 的 2003 版不可达）。

## 6 退出码

| 情况 | 退出码 |
| ---- | ---- |
| 全部通过 | 0 |
| 字段／顺序／重复／文本不一致等判据违例 | 1 |
| 输入文件或目录不存在 | 2 |
| JSON 解析失败、非 UTF-8、输出写失败 | 3 |
