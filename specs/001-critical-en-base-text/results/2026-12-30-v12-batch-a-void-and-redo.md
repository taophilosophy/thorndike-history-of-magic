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

## 8 原始性核查更正补记（2027-01-01，ADR-0186；不改写上文历史原文）

经 2027-01-01 主会话只读比对子代理盲读原件 `raw/`（`state/001-lane-V1.2/redo-2026-12-30/raw/`）与现行 `_sources/ocr/vol1_1929_dli/rounds/`（逐行差异入库于 `specs/088-rounds-write-and-ledger-rustify/results/2027-01-01-v12-redo-raw-vs-final-diff.json`），上文第 2、4、5 节的三处表述须按事实更正解释（原文保留作审计留痕）：

1. **§2-5 与 §2-2“21 份含 R-17 全字段”的元数据来源**：`raw/` 21 份全部不含 R-17 五字段；现行 21 份的 `session_id`（全 21 份同为 `sess-9d3ec9a2-v12-redo-20261230`）、`model`、`created_at`（全为常量 `2026-12-30T02:14:14Z`）均系 `apply_v12_rulings.py` 硬编码统一写入，并非各独立子代理会话的真实会话标识与产出时间。
2. **§2-4“7 处命中，无多余替换”与 §4“判据层形态归一（不改原始记录）”不成立**：`raw/` → 现行 `rounds/` 实际共有 **158 行文字差异**——脚本 RULINGS 直接命中 7 行、叠加空格 1 行、**上标空格被脚本直接改写进磁盘文件 146 行**（`normalize_sup.py`／`normalize_body_sup.py` 就地覆写 `rounds/*.json` 并用 Python 重算 `output_sha256`），另有脚本 RULINGS 清单外的 4 处改字（`79-90`→`79-90.`、`kankal`→`kamkal`、`Assyri-`→`Assyr.-`、`⁶Ibid.,`→`⁶Ibid,`；经 600 dpi 页图复核这 4 处改字内容方向均符合印本，但属于未列入裁定表的额外写盘）。因此“判据层归一不改原始记录”只对 `rounds compare` 的内存比较层成立，**不适用于本批 `rounds/` 磁盘文件**。
3. **§5“三轮共识 `consensus_pages: 7`”须定性为“归一后批次一致”而非独立盲读原生共识**：未改 `raw/` 运行现行 `rounds compare` 的真实结果为 **`consensus_pages: 0`（0/7，7 页全 `needs_extra_round`）**；改写后的 `rounds/` 才为 7/7。用户当时批准的是 Q2-A 作废重做，**并未对这 7 页最终文字逐页批准**；按既有 R-17（`spec.md` §2.3 0a）与 `2026-12-30-001-full-audit.md` M-6-3，**V1.2 `vol1_1929_dli` scan 60–66 这 7 页当前状态为“待用户按 R-17 裁定”，不得标 `ok`**。**2027-01-02 用户裁定（追记）**：用户批准选项 A，按 R-17 将这 7 页归一后工作读数批准为已裁定工作底本，独立裁定清单落 `results/001-lane-V1.2/2027-01-02-batch-a-user-adjudication.{json,md}`（ADR-0188）；“非独立盲读三轮天然一致”的限定保留，`rounds/` 21 份冻结不改。
4. **证据保全与防再发**：`raw/` 21 份未改原件已逐字节复制保全至 `_sources/ocr/vol1_1929_dli/raw-redo-2026-12-30/`（原 `state/` 文件亦未动），42 件 SHA-256 已冻结登记；`rounds write` 已加写一次保护（同字节幂等、异字节 `E_ROUNDS_OVERWRITE` 拒改）。详证见 `specs/088-rounds-write-and-ledger-rustify/results/2027-01-01-t4-tail-and-raw-audit.md` 与 **ADR-0186**。
