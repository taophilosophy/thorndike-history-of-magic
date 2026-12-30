# V1.2 批 A 作废与重做验收（补充裁定）

日期：2026-12-30 | 用户裁定：Q2 选项 A（"全部批准，今天全修"）| 前序作废依据：`spec.md` §7-4

## 1 作废理由（三条实证，均已独立复现）

| # | 事实 | 复算口径 | 触发条款 |
| --- | --- | --- | --- |
| 1 | 30 份 staging 记录**零** R-17 元数据 | `session_id`／`model`／`image_sha256`／`output_sha256`／`created_at` 各 0/30 命中 | R-17 |
| 2 | p.16→p.17 跨页续注结构被破坏 | 印本 p.16 末行 `…the mystic properties as-`、p.17 首行 `cribed to the number seven…`（`ascribed`）；旧 staging 把 p.16 记为 `footnote`、p.17 同一续接记为 `body` | R-16／ADR-0159 |
| 3 | 比较器假共识 | `compare_page` 单向差集＋`BTreeSet` 去重，三最小夹具均返回 `consensus:true` | §7-4「输出与原始证据不符」 |

第 3 条已在同日修复（ADR-0169 追加：多重集双向对称差），属工具层，不属本批数据。

## 2 重做经过

1. **渲染源**：`_sources/clean/vol1_1929_dli.pdf` 扫描页 60–66，300 dpi，`1650×2376` px，逐页记 `image_sha256`（`state/001-lane-V1.2/redo-2026-12-30/pages/manifest.json`）。
2. **三轮独立盲读**：OCR1／OCR2／OCR3 三个不同子代理，派发提示明确契约（`blocks` 用 `kind`/`lang`/`lines`、`text` 严格等于 `lines` 换行拼接、`order` 严格递增、`lines` 逐印刷行、一条脚注一个 block、跨页续注照原样）。三轮均产出 7 页，无一失败。
3. **程序化提取**：从子代理原始输出按 ` ```json ` 围栏提取 21 份记录，不经人工手抄（避免 33 行长文本手误）。
4. **施加裁定**：显式清单替换（`apply_v12_rulings.py`），7 处命中，无多余替换。
5. **判据层形态归一**（不改数据）：上标前后空白、撇号直／弯（ADR-0169 追加）。
6. **落盘**：`_sources/ocr/vol1_1929_dli/rounds/` 共 21 份（`r01`–`r03` × 7 页），含 R-17 全字段。

## 3 七项高倍裁切裁定（含两处推翻既有裁定）

| # | 位置 | 裁定（印本） | 三轮原读 | 依据 |
| --- | --- | --- | --- | --- |
| 1 | p.16 脚注³ 期刊 | `Mitteil.` | r01 `Mittheil.`／r02 `Mitteil.`／r03 `Mittell.` | `crops/p16_fn3b.png` 800 dpi |
| 2 | p.16 脚注³ 人名 | **`Ilehn`** | r01／r02 `Hehn`／r03 `Ilehn` | `crops/p16_hehn_final.png` 1000 dpi |
| 3 | p.18 脚注⁴ 页码 | `p. 296` | r01 `296`／r02 `206`／r03 `206` | `crops/p18_fn46b.png` 800 dpi |
| 4 | p.18 脚注⁶ | `Ibid, p. 158.`（无句点） | r01／r02 无句点／r03 有句点 | 同上 |
| 5 | p.20 脚注² 书名缩写 | `Assyr.-Babyl.` | r01／r03 `Assyr.-`／r02 `Assyri-` | `crops/p20_fn2b.png` 800 dpi |
| 6 | p.19 咒文 | **`kamkal`** | 三轮均 `kamkal` | `crops/p19_kankal3.png` 1600 dpi |
| 7 | p.15 正文 | `what is Semitic.`（无逗号） | r01／r02 `,Semitic`／r03 无逗号 | `crops/p15_semitic.png` 800 dpi |

**两处推翻既有裁定（重要）**：

* **第 2 项**：印本确作 `Ilehn`（大写 I + lehn，单竖线无衬线）；r01／r02 按常识改成 `Hehn` 属**违照录原则**，r03 正确。ADR-0149 条 6.1「第三读与裁断同属主代理、同模型，不能排除共同误读」在此获新证。
* **第 6 项**：印本确作 `kamkal`（斜体，第三字双拱 `m`）。**ADR-0169 中原裁 `kankal` 系整页目视误判**（当时记「1400 dpi 复核为单拱 n」属误记）；本轮 1600 dpi 裁切三轮一致且印本清晰为 `m`。此教训与 ADR-0169「整页目视不可作最终依据」同源，但说明**即便高倍裁切亦须核对字形分量**。
* **第 7 项**：`what is ,Semitic.` 的逗号是把印本墨点当逗号。ADR-0169 曾记「已裁 `,Semitic`」亦属误裁。

## 4 判据层形态归一（ADR-0169 追加，不改原始记录）

| 项 | 印本形态 | 各轮形态 | 处理 |
| --- | --- | --- | --- |
| 上标空白 | p.14 `magic.¹`（紧接）／p.15 `zation ¹`（一空格）——**印本自身不一致** | 三轮混用 | `fold_space_before_superscript`：只折叠宿主词与上标之间的空白；上标后的空格保留 |
| 撇号字形 | 印本直撇 `Ti'i` | r02 `Ti’i`（弯撇） | `fold_apostrophes`：仅折叠**两侧均为字母**的 U+2019，成对引号与中文引号不受影响 |

## 5 验收结果

| 项 | 命令 | 结果 |
| --- | --- | --- |
| 记录校验 | `thorndike --json rounds check _sources/ocr/vol1_1929_dli/rounds` | `ok:true`、`files:21`、`valid:21`、全 `status:ok` |
| 三轮共识 | `thorndike --json rounds compare …` | **`consensus_pages: 7`**（7/7 全页共识，`diff_counts` 全空） |
| `W_ROUNDS_PAGE_SIZE` | 同上 | 无警告（21 份均登记 `layout.page_size`） |
| 单元测试 | `cargo test --locked -p thorndike-core rounds::` | 26 passed（含新增上标／撇号两项） |

## 6 边界与残留

* 未改 `en/`／`zh/`／`ru/`；未改 `baseline/transcription/`（本轮只做轮次记录，C 组比较与 D 组裁定仍待执行）。
* `state/` 下重做物（`pages/`／`crops/`／`raw/`／三个 `.py`）不入库；裁切证据路径已写入记录 `ruling_evidence` 字段，供复核。
* 旧批 `_sources/ocr/vol1_1929_dli/rounds/{r01,r02,r03}/` 残留（3 份旧试金石）已删。
* `MdDraft` 的 `_rounds/vol1_1929_dli/rounds-compare.jsonl` 仍是旧输出，待本轮批次正式并入 `md-draft` 时一并重生成（ADR-0153 要求每轮 OCR 生成对应语言 Markdown）。

## 7 后续（按 `specs/088`）

本批 21 份记录由一次性脚本施加裁定，符合 Q2 的作废重做口径，但**不满足** `specs/088` 的三门（`lane-scope`／元数据强制／ALTO XSD）。`088` T-1／T-2 落地前的过渡期口径：

* 元数据由本记录 §2 手工登记并逐字校验（`rounds check` 已验）；
* 禁止再经任何脚本改写（本次脚本用后即封存于 `state/`，不入库）；
* 下一批（`V1.2` 批 B）开工前须先落 `088` T-1／T-2，否则不标 `ok`。
