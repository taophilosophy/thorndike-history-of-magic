# 001 lane V1.2 转录执行口径：范围、分工、产出与边界

* 日期：2026-12-29；适用：001 B 组 lane `V1.2`（卷 I 后 5 本对校，副责 lane）
* 依据：`spec.md` §1.4、§2、§3；`plan.md` §9；ADR-0147（写域与副责边界）、ADR-0150（唯一渲染源）、ADR-0153（OCR 必产 Markdown，含 2026-12-29 修订注）、ADR-0158（`_sources/clean/`）、ADR-0159（OCR 子代理口径与配额）、ADR-0160（目录结构）；D-16／ADR-0145（1929 订正二印为默认正确文本来源）、D-24（2026-12-30 撤销 D-20：L1 重开、L2–L4 恢复随 B／E／F；原 D-20“L1 收口”已失效）、D-22（页边段落小标题）；`results/001-lane-V1.2/kickoff.md`
* 路径校正：kickoff 卡所记 `_sources/critical/ocr/<copy_id>/` 随 ADR-0158 已不存；本文件统一读作渲染源 `_sources/clean/<copy_id>.pdf`、转写落点 `_sources/ocr/<copy_id>/`
* 用户裁定：2026-12-29 分两批问答批准下列八项（Q1–Q4、Q5–Q8），本文件为批准结果的条文落地；问答原文见 `execution-log.md` 2026-12-29 条

## 0 方向声明（`rules/08-intent-first.md` §1）

| 字段 | 内容 |
| ---- | ---- |
| 意图复述 | 用户指派本会话负责 001 任务 lane `V1.2` 的转录：批准并协调只做 OCR 转录的子代理，明确转录范围、分工方式与产出要求，确保子代理只执行 OCR 相关任务、不涉及其他处理，并汇总其 OCR 结果。 |
| 目标 | 按 rev 5 口径（结构分析先行、每页 ≥3 轮独立直读、多语种标注、ALTO 4.4／TEI P5／JSONL 证据层）完成卷 I 后 5 本对校副本的逐页转写，B 段完成即移交 V1.1。 |
| 非目标 | 不写 `en/`、`zh/`、`ru/`；不写 `baseline/transcription/vol1/` 根下既有台账（11 行）与 `baseline/witnesses/vol1/`；不开 C／D／E 组；不做 1929 两本逐页读法对照（用户 Q8 裁定）；不改 `rules/`、`thorndike-core/`、`sep-core/`、两份 sources 登记、`errata` 分片；不翻译。 |
| 验收判据 | ① 每任务只含单页单轮 OCR，产物通过 `thorndike rounds check` 0 error；② `rounds compare` 每页确定性输出；③ 差异页触发自动加轮并留痕；④ 调用数与用途记入 `batch-log.md`；⑤ 子代理零写仓库文件（只写 `state/001-lane-V1.2/staging/` 指定文件）；⑥ 机检全绿不等于页面 `ok`，未共识或未裁定前不标 `ok`。 |
| 作废条件 | 任一子代理读取文本层／其他轮次／既有转写；子代理参与比较、裁定或写 Markdown；使用本地 OCR／LLM；渲染源非 `_sources/clean/`；轮次记录被改写而非追加（R-01–R-04、ADR-0159-2）。 |
| 约束与代价 | 每页 ≥3 轮，差异即加轮；低清与无文本层副本默认 4 轮起；成本由 OCR 配额承担（不设上限，按周记台账）。主会话承担渲染、切片、汇总、比较、Markdown 生成、第三读与落盘。 |
| 规范基线 | BCP 47（RFC 5646／4647）、ISO 639:2023、ISO 15924:2022、Unicode UAX #15／#9／#29、ISO/IEC 21778:2017（JSONL）、ISO 8601-1:2019、ALTO XML 4.4、TEI P5 v4.12.0；本批为转写记录，无新增标准偏离。 |

## 1 转录范围（用户 Q1：1929 两本先行）

* lane `V1.2` 承接卷 I **后 5 本对校**（无底本），共 **4,446 PDF 页**（页读 ×3＝13,338）：

| 批次序 | `copy_id` | 印次 | PDF 页 | 静止页图宽 | 文本层 | 角色说明 |
| ---: | ---- | ---- | ---: | ---: | ---- | ---- |
| 1 | `vol1_1929_dli` | 1929 订正二印 | 894 | 3299px | **no** | D-16 默认正确文本来源之一；只能页图直读 |
| 1 | `vol1_1929_zl-a67d0506` | 1929 订正二印 | 888 | 597px | yes | D-16 默认正确文本来源之一；低清 |
| 2 | `vol1_1923_umich-39015004052919` | 1923 初印 | 882 | 3105px | yes | 对校 |
| 2 | `vol1_1923_umich-39015019194565` | 1923 初印 | 894 | 3152px | yes | 对校 |
| 3 | `vol1_1923_zl-71cc84ad` | **1947 第四印** | 888 | 569px | yes | 对校；印次与文字基准不同，放最后 |
| 合计 | 5 本 | — | **4,446** | — | 有字 4／无字 1 | 页读 4,446×3＝13,338 |

* **批内页区间**：每批 10–15 页 × 3 轮；先 1929 两本全量，再 1923 两本初印，最后 569px 的 1947 第四印。
* **不对 1929 两本做逐页读法对照**（用户 Q8）：差异候选只在本 lane 内登记为轮次比较产物，不开 C 组矩阵、不写 `errata` 分片。

### 1.1 链路试金石（用户 Q4：先 6 任务）

| 项 | 值 |
| ---- | ---- |
| 对象 | `vol1_1929_dli` scan 60（印刷页 14）＋`vol1_1929_zl-a67d0506` scan 60（印刷页 14） |
| 任务数 | 2 页 × 3 轮＝**6 个单轮任务** |
| 目的 | 验证 OCR1–OCR10 视觉输出可用、JSON 契约满足 `rounds` 校验、同一印刷页在两本 1929 上读法差异可被 `rounds compare` 捕获 |
| 通过判据 | 6/6 记录 `rounds check` 0 error；两页各有 ≥3 个 `ok` 轮次；`rounds compare` 输出确定性记录；主会话第三读能对差异给出逐条处置 |
| 失败处置 | 任一 OCR 类型空转（无视觉输出）立即记失败、换类型重派；同一页 3 轮口径漂移过大则先修口径再放量，不进入整批 |

* 试金石通过后按 §1 批次序放量，每波 ≤20 并发。

## 2 分工方式（用户 Q3：OCR1–OCR10 各 2＝20 并发）

### 2.1 主会话（协调者，本会话）

1. 立卡与口径维护（本文件、`batch-log.md`、`handoff.md`）。
2. 机械渲染页图：PyMuPDF，自 `_sources/clean/<copy_id>.pdf` 按 1500 px 宽、8 位灰度、无 alpha 输出 PNG 至 `state/001-lane-V1.2/pages/<copy_id>/scan_XXXX.png`；记尺寸、字节、SHA-256 于 `state/001-lane-V1.2/render-manifest.json`。**静止宽 <1500px 的副本（`zl-a67d0506` 597px、`zl-71cc84ad` 569px）在清单标 `upscaled_from`**，第三读与裁定一律回原件像素裁切，不以插值放大图作裁定依据。
3. 切片派发：显式计数（页 × 轮），按波次并发；每任务仅一页一轮。
4. 汇总落盘：校验 JSON 与全部不变量，补 `image_sha256`、`session_id`、`model`、`recorded_at`，写入 `_sources/ocr/<copy_id>/rounds/rNN/scan_XXXX.json`。
5. 轮次比较：`rounds check`、`rounds compare` 生成 `rounds-compare.jsonl`；差异页触发加轮。
6. **轮次 Markdown 生成**（用户 Q5）：由主会话按确定性规则从单轮 JSON 装配，落 `baseline/transcription/vol1/md-draft/en/_rounds/<copy_id>/rNN/<scan_page>.md`，首行加 `# scan N (p.X)` 以满足 MD041；过 en 剖面 markdownlint；子代理不写 Markdown。
7. 第三读与逐条裁定：对加轮后仍存的差异回页图（原件像素裁图放大）核定；未决项列清单随移交上报 V1.1，不自行开 D 组。
8. 批次日志与证据：`batch-log.md`、各批 aggregate JSON。

### 2.2 OCR 子代理（仅单轮独立直读；用户 Q3／Q6）

* **类型**：OCR1–OCR10（ADR-0159-1 池），**默认各 2 并发共 20**；每波显式计数；停滞 ≥15 分钟立即 `TaskStop`，由剩余页重新切片重启。已知不支持图像输入的 OCR 类型空转视为失败，换有视觉输入的类型重派。
* **职责**：单页单轮 OCR——读指定页图 → 版式结构分析（`layout`）＋全页转写（`blocks`／`text`）＋内容形态登记字段。
* **边界（逐条写入每次派发提示，硬性）**：
  * 只许读**指定单页 PNG**、只许写**指定单个 JSON 文件**（`state/001-lane-V1.2/staging/<copy_id>/rNN/scan_XXXX.json`）；不得写仓库任何文件。
  * 禁读任何其他文件（其他页图、其他轮次、`en/`、`baseline/`、`_sources/` 其他 PDF、见证本、既有转写）；禁命令、禁联网、禁本地 OCR／LLM。
  * 不做轮次比较、不做异文裁定、不做加轮决策、不做段落对齐、**不写 Markdown**——均属主会话。
  * 不可辨写 `[unclear]`、存疑写 `[?]`，不猜补；照录原书，不纠错、不现代化。
* **独立性**：每任务新开独立上下文；同页各轮分属不同波次、不同子代理，互不可见；元数据记 `session_id`。
* **模型**：按各 OCR 类型定义（`sensenova-6.9-flash` 系），记录到 `model` 字段。

## 3 产出要求（用户 Q6：照 V1.1 口径＋契约硬校验）

### 3.1 子代理单轮产物（JSON 单对象）

顶层字段：`volume`、`copy_id`、`scan_page`、`printed_page`、`round`、`status`、`languages`、`scripts`、`layout`、`blocks`、`text`、`content_types`、`content_status`、`content_regions`。

* `status`：`ok`／`unclear`／`missing`／`blank`／`unreadable`；`blank` 时 `blocks=[]`、`text=""`、`languages=[]`、`scripts=[]`。
* `layout` 必填：`running_head{left,center,right}`、`page_number`、`page_number_position`、`columns`(1–2)、`margin_headings[]`（`side`／`text`／`printed_lines`／`paragraph_anchor`）、`footnote_columns`(0–2)、`footnotes[]`（`key`＝`fn<印刷页>-<原书序号>`、`columns`）、`notes`（中文版式与扫描说明）。
* `blocks[]`：`order` 自 1 严格递增；`kind` ∈ heading／body／quote／list／footnote／margin／table／caption；`lang` 合法 BCP 47；`lines` 非空字符串数组；`text`＝`lines` 以 `\n` 拼接。
* 整页 `text`＝各 block `text` 以空行（`\n\n`）拼接。
* 内容形态（2027-01-01 按 D-24 修订，废止原“普查无实例预填”口径）：每页必须经逐页结构分析判定 `content_types`／`content_regions`；仅当本页确经逐页核认无六类对象时，方记 `content_types=[]`、`content_status="not_applicable"`、`content_regions=[]`；凡疑遇或未能确认的表格／图版／公式／化学式／符号串／乐谱／旋转页，一律置 `content_status="pending"` 并记候选区域，按 `content-forms.md` §1–§9 建 `content.jsonl`／`characters.jsonl` 台账并上报主会话，不得以“卷 I 普查无实例”为由静默按普通正文带过。注：L1 放行门在任务书 R-26（“未过 L1 不得开 lane”）与 `plan.md` §2.7（“K2 全绿即开该卷 lane”）间表述不一，已上报待用户裁定统一；裁定前上述逐页判定与建账义务不豁免。

### 3.2 统一转录口径（沿用 V1.1 已批八条，本 lane 固定）

1. 页眉（running head）与页码只入 `layout.running_head`／`page_number`，**不入 `blocks`**；章题、节题、章首书名题头、提要、题词等正文性文字入 `blocks`。
1a. **页码不得写入 `running_head`**：页眉左端的页码数字只写 `layout.page_number` 与 `page_number_position`；`running_head.left/center/right` 只放页眉文字，页码处留空串。第 2 轮（试金石）曾把 `14` 写入 `running_head.left`，属口径漂移，**2026-12-29 裁定按本条归一**。
1b. **页眉缩写照原书**：页眉右端 `CHAP.` 是原书章号缩写的跨页连续形式，照录 `CHAP.`；不得改写为 `CHAPTER`，也不得因“看似不完整”而省略或移位。
2. 引号与撇号照原书弯引号：“ ” ‘ ’ 与 ’（如 Plato’s）；不得用直引号。
3. 词间一律单空格，不保留句末标点的排印宽间距；`lines` 逐条对应原书印刷行（不合并、不拆分、不重排）；行末断词连字符留在行尾。
4. 脚注块开头上标序号**照原书**：原印在序号后留空隙就保留一个空格（如 `¹ Budge`），原印紧接就紧接（如 `¹Lectures`）；正文上标脚注号与前标点间距同样照原书（如 `Hegel.¹`、`charms.”¹`）；每条脚注单独一个 `footnote` 块，不得合并。**2026-12-29 用户裁定修订**：本条原为“紧接后文不留空格”，经原件 3×／4×／8× 复核确认原印普遍有空格，改为照原书。
4a. **本 lane 的可判定落地（原件复核结论）**：`vol1_1929_dli` 与 `vol1_1929_zl-a67d0506` scan 60 六条脚注的序号后均有可见间隔（8× 原件像素复核，`state/001-lane-V1.2/crops/`），故本 lane 脚注序号后**保留一个空格**；若某页原印确无间隔，留 `[?]` 并在 `layout.notes` 说明，不自行取舍。此条把“照原书”落成同页内一致、可被 `rounds compare` 判定的读法。
4b. **页码范围号固定 ASCII 短横（U+002D）**：`214-5`、`79-90`、`225-8`、`222-3` 一律 U+002D，禁 en dash（U+2013）与 minus sign（U+2212）；破折号另按原字形用 U+2014。依据原件 3×／8× 复核与 2026-12-29 用户裁定。
4c. **页级 `languages` 列该页出现的全部语言**：正文、引文、书目、脚注中的外语一并计入（法文 `fr`、德文 `de`、拉丁文 `la` 等）。本页脚注含法文书名（`Annales du service des antiquités de l’Égypte`、`Une ancienne liste des décans égyptiens`）与德文书名（`Neue Jahrb.`），故页级应为 `["en","fr","de"]`；块级 `lang` 仍逐块标该块语言。依据 R-18 与 2026-12-29 用户裁定。
4e. **扫描噪声与上标位置**：正文里出现中点（·）、' 影点等非文字符号，先判为扫描伪影，**不入 `blocks`**，只在 `layout.notes` 记 `scan_artifact`；正文上标脚注号紧贴其前标点（`it.”⁵`、`Egypt,”⁶`），不因原书排印空隙而加空格。
4d. **不得漏读起首缩略**：脚注起首的人名缩写（如 `F. Boll`）须完整照录，不得因字号小或紧贴上标序号而漏掉；拿不准写 `[?]`，不得省略。
5. 脚注跨栏续排：同一条脚注保持一个 block，`lines` 按左栏各行→右栏各行排列。
6. 页边段落小标题：`kind="margin"`，置于其所锚段落之前；`text` 照原书短句（含句末句点，如原书有）。
7. 正文段落 `kind="body"` 一段一块；题词／引文块 `quote`；章题／节题 `heading`；列表／缩略语表 `list`。
8. 非原书元素（数字化页脚、馆藏章、铅笔批注、透印遮挡）不入 `blocks`，只在 `layout.notes` 说明。

### 3.3 主会话汇总产物与落点

| 产物 | 落点 | 说明 |
| ---- | ---- | ---- |
| 单轮记录 | `_sources/ocr/<copy_id>/rounds/rNN/scan_XXXX.json` | 不入 Git |
| 轮次比较 | `_sources/ocr/<copy_id>/rounds-compare.jsonl` | `rounds compare` 生成，禁手改 |
| 轮次 Markdown | `baseline/transcription/vol1/md-draft/en/_rounds/<copy_id>/rNN/<scan_page>.md` | 主会话生成；首行 `# scan N (p.X)`；过 en 剖面 lint |
| 批次日志 | `results/001-lane-V1.2/batch-log.md` | ADR-0159-3 周结算与逐批调用数 |
| 批汇总证据 | `results/001-lane-V1.2/<日期>-batch-<批号>-aggregate.json` | 逐记录哈希、`session_id`、比较摘要 |
| 渲染清单 | `state/001-lane-V1.2/render-manifest.json` | 临时物，不入 Git |
| 对齐表 | `state/001-lane-V1.2/align/<copy_id>.json` | `scan_page → printed_page` 推定表，推定项标 `inferred=true` |
| ALTO 4.4、`pages.jsonl`／`layout.jsonl` 追加 | 待共识／裁定后另批 | 未完成前不标 `ok`、不追加既有台账 |
| 移交记录 | `results/001-lane-V1.2/handoff.md` | B 段完成即移交 V1.1 |

## 4 写域与禁止项（用户 Q7）

* 可写：`_sources/ocr/<本 lane 5 个 copy_id>/**`（gitignored）、`state/001-lane-V1.2/**`（gitignored 草稿区）、`results/001-lane-V1.2/**`、`baseline/transcription/vol1/md-draft/en/_rounds/<本 lane 5 个 copy_id>/**`（仅轮次 Markdown，主会话写）。
* 只读：`baseline/transcription/vol1/` 根下既有 `pages.jsonl`／`layout.jsonl`（11 行，不得覆盖或追加）、`baseline/witnesses/vol1/**`。
* 禁写：`baseline/errata/shards/errata-vol01.jsonl`（候选交 V1.1）、`en/**`、`zh/**`、`ru/**`、`rules/**`、`thorndike-core/**`、`sep-core/**`、`baseline/sources.json`、`baseline/alt-sources.json`、001 四件套、`errata.jsonl`／`errata.md`。
* `baseline/witnesses/textlayer/**` 禁读禁写（ADR-0150 条 5.1）。
* 零信任铁律：不读 PDF 文本层、不读既有转写与见证本、不调用本地 OCR／LLM；页图只由 `_sources/clean/` 机械渲染（页图渲染属允许的机械操作，R-03）。

## 5 验收

| 判据 | 命令／方法 | 门槛 |
| ---- | ---- | ---- |
| 记录字段与不变量 | `./target/release/thorndike.exe --json rounds check <rounds 目录>` | 退出 0、0 error、`valid=files` |
| 每页 ≥3 轮且共识 | `rounds compare <rounds 目录> --out <copy_id>/rounds-compare.jsonl` | 每页 `rounds_ok≥3`；无共识即加轮 |
| 覆盖 100% | 批内 `scan_page` 集合与批次切片清单逐页比对 | 无缺页、无重复轮号 |
| 差异留痕 | `batch-log.md` §批详情 + aggregate JSON | 每条差异有轮次与读法 |
| 越界 | `git status --porcelain` | 只现 `results/001-lane-V1.2/` 与 `baseline/transcription/vol1/md-draft/**`（`_sources/`、`state/` 被 gitignore） |
| Markdown lint | `cd en && markdownlint-cli2 --config .markdownlint-cli2.jsonc`（对 md-draft 用同剖面） | 0 issue；禁 `--fix` |

* 机检全绿不等于页面 `ok`：`ok` 只在 ≥3 轮共识或用户裁定后标；未共识页保持 `needs_extra_round`。
* 本 lane 不签卷级门禁、不写卷级台账、不开 C／D／E；B 段 5 本齐后移交 V1.1。

## 6 待上报事项

1. `zl-a67d0506`（597px）与 `zl-71cc84ad`（569px）为低清副本，1500px 渲染系插值放大；是否把这两本的裁定依据固定为“原件像素裁切”需在移交时向 V1.1 明示（本 lane 已按此执行）。
2. `vol1_1929_dli` 无文本层，故无见证本可交叉；D 组取默认正确文本时须以页图直读为准（承 kickoff §9 第 ④ 项）。
3. `errata check --shards`／分片目录仍未实现（ADR-0148 条 4.1），本 lane 差异候选只随移交上报。
