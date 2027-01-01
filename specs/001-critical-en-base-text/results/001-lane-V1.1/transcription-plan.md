# 001 lane V1.1 转录执行口径：范围、分工、产出与边界

* 日期：2026-12-29；适用：001 B 组 lane `V1.1`（卷 I 前 5 本，主责 lane）
* 依据：`spec.md` §1.4、§2、§3；`plan.md` §9；ADR-0147（写域）、ADR-0150（渲染源）、ADR-0153（OCR 必产 Markdown）、ADR-0158（`_sources/clean/` 唯一活动渲染正本）、ADR-0159（OCR 子代理口径与配额）、ADR-0160（目录结构）；D-24（2026-12-30 撤销 D-20：L1 重开、L2–L4 恢复随 B／E／F；原 D-20“L1 收口”已失效）、D-22（页边段落小标题）；`results/001-lane-V1.1/kickoff.md`
* 路径校正：kickoff 卡所记 `_sources/critical/ocr/<copy_id>/` 随 ADR-0158 已不存；本卡按现行规则统一读作渲染源 `_sources/clean/<copy_id>.pdf`、转写落点 `_sources/ocr/<copy_id>/`

## 0 方向声明（`rules/08-intent-first.md` §1）

| 字段 | 内容 |
| ---- | ---- |
| 意图复述 | 用户指派本会话负责 001 任务 V1.1 lane 的转录：批准并协调只做 OCR 转录的子代理，明确转录范围、分工方式与产出要求，确保子代理只执行 OCR 相关任务，并汇总其 OCR 结果。 |
| 目标 | 按 rev 5 口径（结构分析先行、每页 ≥3 轮独立直读、多语种标注、ALTO 4.4／TEI P5／JSONL 证据层）推进 V1.1 五副本逐页转写；本批先完成旧 11 页（印刷页 1–11）重做，验证子代理链路与轮次共识流程。 |
| 非目标 | 不写 `en/`、`zh/`、`ru/`；不写 `baseline/transcription/vol1/` 既成台账（共识或裁定前不追加）；不做 C／D／E 组比较、裁定、装配；不改 `rules/`、`thorndike-core/`、`sep-core/`、两份 sources 登记；不 OCR 其他副本；不翻译。 |
| 验收判据 | ① 每个派发任务只含单页单轮 OCR，产出 JSON 通过 `thorndike rounds check` 0 error；② `rounds compare` 对每页给出确定性记录；③ 差异页触发自动加轮并留痕；④ 批次调用数、用途、日期记入 `batch-log.md`；⑤ 子代理零写仓库文件（仅写 `state/001-lane-V1.1/staging/` 下指定结果文件）；⑥ 机检全绿不等于页面 `ok`，未共识或未裁定前不标 `ok`。 |
| 作废条件 | 任一子代理读取文本层／其他轮次／既有转写；子代理参与比较或裁定；使用本地 OCR／LLM；渲染源非 `_sources/clean/`；轮次记录被改写而非追加；违反零信任（R-01–R-04）。 |
| 约束与代价 | 每页 ≥3 轮，差异即加轮，成本由 OCR 配额承担（不设上限，按周记台账）；主会话承担汇总、比较、第三读与落盘；单树并行，写盘单点。 |
| 规范基线 | BCP 47（RFC 5646／4647）、ISO 639:2023、ISO 15924:2022、Unicode UAX #15／#9／#29、ISO/IEC 21778:2017（JSONL）、ISO 8601-1:2019、ALTO XML 4.4、TEI P5 v4.12.0；本批为转写记录，无新增标准偏离。 |

## 1 转录范围

* lane `V1.1` 承接卷 I 前 5 本（底本置首，其余按 `baseline/alt-sources.json` 登记序）：

| 序 | `copy_id` | 角色 | PDF 页数 | 渲染源 |
| -: | ---- | ---- | ---: | ---- |
| 1 | `vol1_1923_umich` | 底本（base） | 886 | `_sources/clean/vol1_1923_umich.pdf`（wmfree） |
| 2 | `vol1_1923_bedrosian` | 对校 | 868 | `_sources/clean/vol1_1923_bedrosian.pdf`（wmfree） |
| 3 | `vol1_1923_bwb-c0abp560` | 对校 | 888 | `_sources/clean/vol1_1923_bwb-c0abp560.pdf`（textfree） |
| 4 | `vol1_1923_northeastern` | 对校 | 888 | `_sources/clean/vol1_1923_northeastern.pdf`（textfree） |
| 5 | `vol1_1923_princeton` | 对校 | 886 | `_sources/clean/vol1_1923_princeton.pdf`（textfree） |
| 合计 | 5 本 | — | **4,416** | 页读 4,416 × 3＝**13,248**（名义 13,293 为均分口径） |

* **批次 B0（本批）**：`vol1_1923_umich` 扫描页 47–57＝印刷页 1–11（旧 000 试点 11 页，按 2026-12-23 裁定在本 lane 以 rev 5 口径重做），11 页 × 3 轮＝33 个单轮任务；三轮后 `rounds compare` 无共识，依 R-17 自动追加第 4 轮 11 个任务，合计 **44 次子代理调用、44 个单轮记录**。
* 后续批次（待滚动）：按每批 10–15 页 × 3 轮切片，先底本后对校，五副本全量覆盖、不得跳页或抽样；每本每页状态最终落 `ok`／`unclear`／`missing`／`blank`。
* 本批不做：其余 4 副本、V1.2 五副本、C／D／E 组、`en/` 装配、旧 11 页以外页面。

## 2 分工方式

### 2.1 主会话（协调者，本会话）

1. 立卡与口径维护（本文件、`batch-log.md`）。
2. 机械渲染页图：PyMuPDF，自 `_sources/clean/<copy_id>.pdf` 按 1500 px 宽、8 位灰度、无 alpha 输出 PNG 至 `state/001-lane-V1.1/pages/<copy_id>/scan_XXXX.png`，记录尺寸、字节、SHA-256（`state/001-lane-V1.1/render-manifest.json`）；不读文本层。
3. 切片派发：显式计数子代理任务（页码 × 轮次），按波次并发；每任务仅一页一轮。
4. 汇总落盘：校验 JSON 与不变量，补 `image_sha256`、`session_id`、`model`、`recorded_at`，写入 `_sources/ocr/<copy_id>/rounds/rNN/scan_XXXX.json`。
5. 轮次比较：`thorndike rounds check`、`rounds compare` 生成 `rounds-compare.jsonl`；差异页触发加轮。
6. 第三读与逐条裁定：对加轮后仍存的差异，回页图（必要时裁图放大）核定；未决项升级用户；裁定前不写 `en/`、不标 `ok`、不追加 `baseline/transcription/vol1/`。
7. 批次日志与证据：`batch-log.md`、`2026-12-29-batch-B0-aggregate.json`。

### 2.2 OCR 子代理（仅单轮独立直读）

* **职责**：只做单页单轮 OCR：读指定页图 → 版式结构分析（`layout`）＋全页转写（`blocks`／`text`）＋内容形态登记字段。
* **边界（写入每次派发提示，逐条硬性）**：
  * 只许 `ViewImage` 读指定页图、`Write` 写指定结果文件（`state/001-lane-V1.1/staging/<copy_id>/rNN/scan_XXXX.json`，非仓库跟踪文件）；不得写仓库任何文件。
  * 禁止读取其他文件（其他页图、其他轮次、`en/`、`baseline/`、`_sources/`、任何文本层或既有转写）；禁止运行命令、联网、本地 OCR／LLM。
  * 不做轮次比较、不做异文裁定、不做加轮决策、不做段落对齐、不做 Markdown 装配——这些均属主会话。
  * 不可辨写 `[unclear]`、存疑写 `[?]`，不猜补；照录原书，不纠错、不现代化。
* **独立性**：每任务新开独立子代理上下文；同页三轮（及追加轮）分属不同波次、不同子代理，互不可见；元数据记 `session_id` 以便追溯。
* **类型与配额**：ADR-0159 规定池为 OCR1–OCR10、默认各 2 并发共 20、可滚动。**本会话宿主未暴露 OCR1–OCR10 子代理类型（调用 OCR1 报 `Task agent OCR1 is not available`）**，按 ADR-0159-1 空转重派条款改用具备视觉输入的 `general-purpose` 子代理承担单轮直读，提示内以 OCR1–OCR10 作角色标记；每波 11 个并发（≤20），B0 共 4 波 44 次。该替代已留痕，待用户确认（见 §6）。
* **模型**：子代理继承宿主模型；记录 `model` 字段为 `deepseek-v4.1-flash (general-purpose OCR subagent)`。

## 3 产出要求

### 3.1 子代理单轮产物（JSON，单对象）

顶层字段：`volume`、`copy_id`、`scan_page`、`printed_page`、`round`、`status`、`languages`、`scripts`、`layout`、`blocks`、`text`、`content_types`、`content_status`、`content_regions`。

* `status`：`ok`／`unclear`／`missing`／`blank`／`unreadable`；`blank` 时 `blocks=[]`、`text=""`、`languages=[]`、`scripts=[]`。
* `languages`：BCP 47 列表；`scripts`：ISO 15924 四字母。
* `layout`：`running_head{left,center,right}`、`page_number`、`page_number_position`、`columns`(1–2)、`margin_headings[]`（`side`／`text`／`printed_lines`／`paragraph_anchor`）、`footnote_columns`(0–2)、`footnotes[]`（`key`＝`fn<印刷页>-<原书序号>`、`columns`）、`notes`（中文版式与扫描说明）、`content_types`／`content_status`／`content_regions`。
* `blocks[]`：`order` 从 1 严格递增；`kind` ∈ heading／body／quote／list／footnote／margin／table／caption；`lang` 合法 BCP 47；`lines` 非空字符串数组；`text`＝`lines` 以 `\n` 拼接。
* `text`＝各 block `text` 以空行（`\n\n`）拼接。
* 内容形态（2027-01-01 按 D-24 修订，废止原“普查无实例预填”口径）：每页必须经逐页结构分析判定 `content_types`／`content_regions`；仅当本页确经逐页核认无六类对象时，方记 `content_types=[]`、`content_status="not_applicable"`、`content_regions=[]`；凡疑遇或未能确认的表格／图版／公式／化学式／符号串／乐谱／旋转页，一律置 `content_status="pending"` 并记候选区域，按 `content-forms.md` §1–§9 建 `content.jsonl`／`characters.jsonl` 台账并上报主会话，不得以“卷 I 普查无实例”为由静默按普通正文带过。注：L1 放行门在任务书 R-26（“未过 L1 不得开 lane”）与 `plan.md` §2.7（“K2 全绿即开该卷 lane”）间表述不一，已上报待用户裁定统一；裁定前上述逐页判定与建账义务不豁免。

### 3.2 统一转录口径（第 4 轮起固定，后续批次沿用）

1. 页眉（running head）与页码只入 `layout.running_head`／`page_number`，**不入 `blocks`**；章题、节题、章首书名题头、提要、题词等正文性文字入 `blocks`。
2. 引号与撇号照原书弯引号：“ ” ‘ ’ 与 ’（如 Plato’s）；不得用直引号。
3. 词间一律单空格，不保留句末标点的排印宽间距；`lines` 逐条对应原书印刷行（不合并、不拆分、不重排）；行末断词连字符留在行尾。
4. 脚注块开头上标序号紧接后文，不留空格（如 ¹Lectures）；正文上标脚注号紧贴前标点（如 Hegel.¹、charms.”¹）；每条脚注单独一个 `footnote` 块，不得合并。
5. 脚注跨栏续排：同一条脚注保持一个 block，`lines` 按左栏各行→右栏各行排列。
6. 页边段落小标题：`kind="margin"`，置于其所锚段落之前；`text` 照原书短句（含句末句点，如原书有）。
7. 正文段落 `kind="body"` 一段一块；题词／引文块 `quote`；章题／节题 `heading`；列表／缩略语表 `list`。
8. 非原书元素（Google 数字化页脚、馆藏章、铅笔批注、透印遮挡）不入 `blocks`，只在 `layout.notes` 说明。

### 3.3 主会话汇总产物与落点

| 产物 | 落点 | 说明 |
| ---- | ---- | ---- |
| 单轮记录 | `_sources/ocr/<copy_id>/rounds/rNN/scan_XXXX.json` | 不入 Git；44 件已落 |
| 轮次比较 | `_sources/ocr/<copy_id>/rounds-compare.jsonl` | `thorndike rounds compare` 生成，禁手改 |
| 批次日志 | `results/001-lane-V1.1/batch-log.md` | ADR-0159-3 周结算与逐批调用数 |
| 本批汇总证据 | `results/001-lane-V1.1/2026-12-29-batch-B0-aggregate.json` | 逐记录哈希、`session_id`、比较摘要 |
| 渲染清单 | `state/001-lane-V1.1/render-manifest.json` | 临时物，不入 Git |
| ALTO 4.4、轮次 Markdown 草稿、`pages.jsonl`／`layout.jsonl` 追加 | 待共识／裁定后由主会话生成 | 未完成前不标 `ok`、不追加既有台账 |

## 4 写域与禁止项

* 可写：`_sources/ocr/vol1_1923_umich/**`（gitignored）、`specs/001-critical-en-base-text/results/001-lane-V1.1/**`、`state/001-lane-V1.1/**`（scratch）。
* 共识与裁定前不写：`baseline/transcription/vol1/**`（旧 11 行既有台账不得覆盖，追加须另批）、`baseline/witnesses/vol1/**`、`en/**`、`zh/**`、`ru/**`、`rules/**`、`thorndike-core/**`、`sep-core/**`、`baseline/sources.json`、`baseline/alt-sources.json`。
* `baseline/witnesses/textlayer/**` 禁读禁写（ADR-0150 条 5.1）。
* 零信任铁律：不读 PDF 文本层、不读既有转写与见证本、不调用本地 OCR／LLM；页图只由 `_sources/clean/` 机械渲染。

## 5 验收与当前状态（批次 B0，2026-12-29）

* 子代理调用 44 次（4 波 × 11），44 个单轮记录全部 `status=ok`，`thorndike rounds check` 0 error（`files=33` → 加第 4 轮后 `files=44`、`valid=44`）。
* `rounds compare`：11 页均 `rounds_ok=4`，`consensus_pages=0`，11 页均 `needs_extra_round=true`；无 `[unclear]`／`[?]` 标记（`uncertain_markers=false`）。
* 差异分两类：
  * **口径性差异**（第 1–3 轮与第 4 轮之间）：第 1–3 轮把页眉作 `heading` 块，第 4 轮按固定口径改为只入 `layout`；另含直／弯引号、句末双空格、上标后空格等。第 4 轮单轮已符合固定口径，需在固定口径下再补足 ≥3 个一致轮次。
  * **实质性异读**（需主会话第三读或用户裁定）：各页具体字词、数字、脚注分条与栏流的读法分歧，详见 `batch-log.md` §B0.4。
* 结论：批次 B0 尚未达成共识，页面不得标 `ok`；下一步为固定口径下的追加轮次与主会话第三读裁定。

## 6 用户确认（2026-12-29 已批准）

用户 2026-12-29 指示“批准建议”，确认以下三项：

1. **子代理类型替代**：认可本会话以具备视觉输入的 `general-purpose` 子代理承担 OCR1–OCR10 单轮直读角色（按 ADR-0159-1 空转重派条款），提示内以 OCR1–OCR10 标角色。
2. **统一转录口径**：批准 §3.2 八条（页眉与页码不入 `blocks`、弯引号与撇号、单空格、`lines` 逐行、脚注格式与分块、脚注跨栏续排、页边小标题 `margin` 块、非原书元素只入 `layout.notes`）作为 V1.1 及后续 lane 固定口径。
3. **批次切片与节奏**：先按固定口径为 B0 的 11 页补足追加轮次并做第三读裁定，完成后再写台账、再滚动下一批；后续每批 10–15 页 × 3 轮、每波 ≤20 并发，先底本后对校。
