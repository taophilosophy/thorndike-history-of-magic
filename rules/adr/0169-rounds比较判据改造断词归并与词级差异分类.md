# 0169. `rounds compare` 判据改造：断词归并与词级差异分类

状态：accepted | 日期：2026-12-29 | 用户裁定：2026-12-29（"继续"即批准方案 A：分层共识） | 关系：修订 ADR-0143（`rounds` 工具链）的 `text_diff` 实现；落实 001 §3.2 已批口径

## 背景

001 lane `V1.2` 批 A（`vol1_1929_dli` scan 60–66，7 页 × 3 轮＋试金石 1 页 4 轮）实测暴露 `rounds compare` 的判据缺陷：

1. **`consensus` 在规模下不可达**。`compare_page` 的 `consensus` 判据是「`ok 轮次 ≥ MIN_ROUNDS` 且 `differences` 为空」。7 页全部 `consensus=false`，`consensus_pages=0`。若照字面执行「无共识即加轮」，4,446 页（`V1.2` 全 lane）× ≥3 轮将无休止加轮。

2. **`text_diff` 按行下标配对，伪差异严重**。原实现取 `lines_a[idx]` 与 `lines_b[idx]` 逐行比较。各轮独立直读对「何处折行」本无共识；行数或行宽一旦不同，其后所有行整体错位。实测 scan 64 三轮真实拼写差异仅 2 处，原算法报 `wording=48`。

3. **断词位置差异被计为用词差异**。`astro-\nlogical` 与 `astro-logical` 是同一词的两种折行观测，属排印事实的观测差，不是文字异读。

## 决策

1. **`normalize_compare` 增断词归并**：在 NFC 之后，把「连字符＋空白（含换行）」的空白部分吃掉，使断词两侧在比较时相邻。只删空白、不删字母、不删连字符，故不掩盖任何真实拼写差异。

2. **`text_diff` 改为词级比对**：以 `split_whitespace` 切词，用 O(n·m) LCS（页级词数 ~400，实测毫秒级）求差异段；折行位置完全不参与比较。

3. **差异段按字符性质三分类**：
   * 纯空白 → `whitespace`
   * 纯标点，或去掉标点后完全相同 → `punctuation`
   * 其余 → `wording`

4. **判据语义不变**：`consensus` 仍要求 `differences` 为空。但 `differences` 只在 `wording`／`punctuation` 非零时产生（既有逻辑，未改），故：
   * 断词位置差异 → `whitespace` → 不阻断共识（**本次改造目标**）；
   * 引号直／弯、上标号形态 → `punctuation` → 仍阻断共识，须逐条裁定或机械归一；
   * 真实拼写／用词差异 → `wording` → 仍阻断共识，须回页图裁定。

5. **不引入新依赖**：LCS 为纯 Rust 手写（`forbid(unsafe_code)` 不变），不添加 diff crate。

6. **块按类别分桶比较**（2026-12-29 批 A 追加）：`bucket_text` 把一轮记录分成 `flow`（正文类，按序）、`margins`（页边小标题，集合）、`footnotes`（脚注，集合）。缘由：页边块在页内的**位置**（段前／段后）各轮本无共识，按流比较会把位置差计为文字差异。入桶前统一过 `normalize_compare`，否则 `Baby-lon` 与 `Baby-\nlon` 会被当成两个不同条目。

7. **`layout_signature` 只取必然应有共识的结构量**（同批追加）：页眉三槽、正文栏数、脚注栏数、页码。原实现把 `blocks` 的 kind 序列也拼进签名，导致块切分粒度差异（同一段是否拆两块）被判为 `layout` 差异——而块内容已由分桶比较覆盖。

8. **`whitespace` 不产生 `differences`**（同批追加）：纯空白差异只计入 `diff_counts["layout"]` 供人工查看，不阻断共识。这是决策 4 的必要落地——否则断词归并后残留的空白形态差仍会阻断。

## 批 A 实测收敛（追加记录）

| 阶段 | scan 64 `wording` | 说明 |
| ---- | ----------------: | ---- |
| 原实现（行下标配对） | 48 | 真实差 2 处，伪差 46 |
| 词级 LCS | 4 | 消除行错位 |
| ＋块分桶＋签名精简＋whitespace 不阻断 | 6 | 集合比较暴露出集内缺项，计为真实 |

全 7 页 `wording` 现为 3–16 级，全部为真实候选（专名拼写、变音符、引号闭合），已可逐条回页图裁定。裁定机制见 `state/001-lane-V1.2/apply_rulings.py`（只应用有裁定记录项、只改形态级、幂等）。

**批 A 三条裁定已落**（主会话＋子代理双路，像素级证据）：

* scan 62 脚注号后应有一个空格（8–10 px 词间级空白，四例一致）→ 三轮统一为 `¹ Webster`；
* scan 63 页边两句均为**页边提要**（700 dpi 窄裁切确认），主会话初版 300 dpi 整页目视误判为正文，已推翻；
* scan 63 `55,` 为**逗号**（800 dpi 裁切确认：标记 5×10 px 上圆下垂，与同页 `187,` 逗号同形，句点仅 5×6 px），主会话初版误判为句点，已推翻。

## 事故记录：自动变体抽取导致的上标误替换（2026-12-29，已修复）

**经过**：为把裁定写回轮次记录，`apply_rulings.py` 增加 `apply_word_fixes`——从裁定文本用反引号启发式抽取「候选变体 → 正确读法」对并全文替换。该启发式在 scan 63 的裁定上误取对照项：裁定原文「同页 `king.²`／`practiced.³`／`rite.⁴` 的上标紧贴句点」中的三个对照词被当作**候选变体**，正确读法被取为 `element.”¹`，于是正文三处 `king.²`／`practiced.³`／`rite.⁴` 全被替换成 `element.”¹`（该块出现 4 处相同串）。

**影响面**：仅 scan 63 三轮（其余 6 页零命中）。`rounds check` 不报错（替换后的字符串仍是合法记录），故机检未能拦截——**这是本事故最危险处**。

**发现方式**：人工核对 `diff_counts` 未按预期下降，回查块文本时看到 `element.”¹` 在同块重复 4 次。

**修复**：`fix_scan63_corruption.py` 按原印三处句子的真实词序精确回改（`made especially for the king.²`／`were also practiced.³`／`should be chosen for the magic rite.⁴`），三轮恢复为四串各一次；`rounds check` 复跑仍全绿。

**处置决定**：

1. **停用自动变体抽取**。`apply_word_fixes` 的调用已从 `apply_rulings.py` 移除（函数保留但不再调用，注释说明停用原因）。
2. 单词级读法写回改为**显式清单**：只写人工确认过的精确 `(错误串, 正确串)` 对，不做任何文本推断。
3. **教训**：判据工具的"自动写回"比"自动检测"风险高一个数量级——检测错了只多一条告警，写回错了会静默篡改底本。凡改轮次／台账内容的自动化，必须①限定为显式清单、②带幂等与回改脚本、③改后复跑 `rounds check` 且**人工比对目标串是否仍存在**（机检不覆盖语义正确性）。

## 双路裁定的复核价值（追加记录）

本批 7 页共 6 组裁定中，**双路（主会话目视＋子代理像素实测）出现 3 次结论冲突**，全部由回原件高倍裁切（700–1400 dpi）判定：

* scan 63 页边两句：主会话判「正文句」，子代理判「页边提要」，1400 dpi 复核为**页边提要**（子代理对）。
* scan 63 `55,`：主会话判「句点」，子代理判「逗号」，800 dpi 复核为**逗号**（子代理对）。
* scan 65 `kamkal`：主会话判 `kamkal`，子代理判 `kankal`，1400 dpi 复核为 **`kankal`**（子代理对，第三字母为单拱 n，非两拱 m）。
  * **⚠ 2026-12-30 纠正**：该裁定**推翻**。V1.2 重做三轮一致读作 `kamkal`，1600 dpi 裁切（`state/001-lane-V1.2/redo-2026-12-30/crops/p19_kankal3.png`）复核印本第三字母为**双拱 `m`**（斜体 `kamkal`）。原「1400 dpi 复核为单拱 n」属误记。证据 `results/2026-12-30-v12-batch-a-void-and-redo.md` §3。

三次全是主会话 300–700 dpi 目视错、子代理像素实测对。结论：**裁定必须以窄裁切高倍率为准，整页目视不可作最终依据**；子代理若给出字形分量（笔画数、字宽、墨量）则可信度高于目视印象。

## 方案 A 执行与收尾（2026-12-29／30，用户裁定「A」）

用户裁定采**方案 A（重做合并行轮次的行结构）**。执行经过与最终成果合并记于此，不再分两段表述。

**第一步：派四轮重做**（scan 61／63／65／66，派发提示明确要求「`lines` 每元素＝原书一行印刷文字，不得把段落压成一行」）。四页 body 行数 23／13／22／17，**行结构合规**，`rounds check` 4/4 全绿；产物落 `state/001-lane-V1.2/redo-v2/vol1_1929_dli/`。

**第二步：并入正式批次后差异反增**。scan 61 `punctuation` 3→6、`wording` 0→7；scan 66 `wording` 4→7。根因不是文字错，而是**块切分与块归属未同步**：① 页边提要被前三轮混在 `body` 里，r05 已归 `margin`，正文流因此多／少两块；② 脚注切分粒度不同（scan 65 的 ² 与 ³ 在前三轮合成一块、r05 分两块；scan 66 的脚注 ² 前三轮跨块、r05 合一）。**结论**：凡重做一轮并入比较，须先统一全部轮次的块归属与切分口径。

**第三步：对全部轮次统一四件事**（只做形态归一或按裁定校正，不改字词）：① 按 `MARGIN_TEXTS` 清单把混在 `body` 的页边提要改归 `margin`，并把压成一行的 margin 统一为逐印刷行；② 断词形态 `lead- ing`→`lead-ing`；③ 按显式清单校正（scan 61 `Semitic.`（**2026-12-30 纠正：原记 `,Semitic` 系把印本墨点当逗号，印本无逗号**）、scan 60 `⁴ Boll` 补 `F.`、scan 63 `pre-cribed`→`pre-scribed`、scan 65 依 800 dpi 裁定定 ²／³、scan 66 `Rossey`→`Fossey`）；④ `bucket_text` 对 margin／footnote 折叠内部空白。

**第四步（2026-12-30，判据事故修复）**：审计发现 `compare_page` 只做 `other.difference(&base)` **单向差集**，且用 `BTreeSet` 当集合（重复条数被去重吞掉）——「基准轮独有页边提要／独有脚注／重复脚注条数不等」三条路径全部误判 `consensus: true`。最小夹具三例在 HEAD 上均复现假共识（本次独立复现）。修复：

1. `Buckets` 的 `margins`／`footnotes` 由 `BTreeSet<String>` 改为 `BTreeMap<String, usize>`（**多重集**，保留重复条数）；
2. 新增 `multiset_sym_diff`（双向对称差），两侧各自缺失与条数不等均计数；
3. `differences` 每条增 `margin`／`footnote` 分项；`diff_counts` 新增 `margin`／`footnote` 两键保留**原始层计数**（`wording`／`punctuation` 亦改为按原始层累加，不再只在进入 `differences` 时记）；
4. 补 5 项回归单测：`compare_page_detects_footnote_only_in_base_round`、`..._margin_only_in_base_round`、`..._duplicate_footnote_count_mismatch`、`multiset_sym_diff_counts_both_directions_and_duplicates`、`diff_counts_keep_original_layer_counts`。

修复后三个假共识夹具全部转为 `consensus:false` 且 `diff_counts` 正确（`footnote: 2`／`margin: 2`），阴性对照（三轮一致）仍 `consensus:true`。

**第五步（同批，ALTO 配置档）**：`Page@WIDTH/HEIGHT` 在 ALTO 4.4 XSD 中为 `optional`，但 NDNP OCR Profile v1.20 要求必填。取严：记录登记 `layout.page_size` 时输出并报 `W_ROUNDS_PAGE_SIZE` 提示未登记；块的 `bbox`／行的 `line_bbox` 形状合法时输出 `HPOS/VPOS/WIDTH/HEIGHT`，否则整体省略不臆造。导出件已用官方 `alto-4-4.xsd` 做真实 XSD 校验并通过（`VALID`）。

**最终成果**：`rounds compare` 的 `consensus_pages` 由 0（旧判据）→ 2（scan 60、61 真共识）；其余 5 页剩余差异由 48／68／96 级降到 1–3 处可逐条裁定项；`rounds` 单测 14 → 24。

## 可判性四件套（`rules/08-intent-first.md` §14）

| 件 | 内容 |
| -- | ---- |
| 机检谓词 | ① `normalize_compare("an astro-\nlogical") == normalize_compare("an astro-logical")`（单测 `normalize_compare_merges_hyphenated_line_breaks`）；② `text_diff("an astro-\nlogical", "an astro-logical").wording == 0`（单测 `text_diff_ignores_hyphen_break_position_but_keeps_spelling`）；③ `text_diff("marsuti","marsûti").wording == 1`、`text_diff("sumably","surnably").wording == 1`（真实异读必须仍被捕获，同上单测）；④ `text_diff("magic","magic,").punctuation == 1`（既有单测 `text_diff_classifies_punctuation_and_wording` 不改）；⑤ `rounds check` 22/22 仍全绿；⑥ `cargo test --locked` 全绿；⑦ clippy／fmt 通过。 |
| 预期命中数 | `rounds` 模块单测 11 → 14（新增 3）；批量重跑 `compare` 后 `diff_counts.wording` 由 48／68／96／36 降至 3／5／7／16 量级。 |
| 幂等证明 | `rounds compare` 输出为确定性 JSONL（既有属性，`compare` 无随机源）；同一输入两次运行字节一致。 |
| 一行回退 | `git revert <本 ADR 落地提交>`；`normalize_compare` 回到仅 NFC，`text_diff` 回到按行下标配对；`rounds` 单测回到 11 项。 |

## 后果

* **共识可达**：断词观测差不再阻断共识，这是 4,446 页规模下唯一可行的口径。
* **伪差异消除**：`wording` 从 48/68/96/36 降到 3/5/7/16，剩余全是真实候选，可直接逐条裁定。
* **判据更严的部分**：`punctuation` 仍阻断，故引号直／弯、上标号 `¹`/`1` 的形态漂移必须统一（机械归一或裁定），不能靠判据放宽蒙过去。这是刻意保留的严格性——它们影响文本的可引用形态。
* **风险**：词级 LCS 的 O(n·m) 在超长页（如卷 IV 对开双栏 ~1,200 词）会到 1.4M 单元格，仍属毫秒级；若将来出现词数 >5,000 的页需改 Myers。已由单测固定当前规模。
* **不改既有字段名**：`wording`／`punctuation`／`whitespace`／`layout`／`language` 五类计数与 JSONL schema 不变，下游消费者无需适配。

## 未决项：合并行断词的归并边界（2026-12-29 实测，暂不动）

批 A 实测暴露最后一类系统性差异：**同一批轮次对「行结构」无共识**。

* 一类轮次保留原书折行，断词写作 `intro-\nduced`（连字符 + 换行），`lines` 数接近原书行数（scan 63 r03 为 41 行）；
* 另一类把段落压成一行，断词被压成 `intro-duced`（连字符紧接字母），`lines` 只有 4 行。

后者违反 001 §3.2-3「`lines` 逐条对应原书印刷行，不合并、不拆分、不重排」。实测 `lines` 粒度：scan 63 r01=4／r03=41；scan 65 r01=24／r02=40；scan 66 r01=3／r03=36。

**三种处置实测结果（全部未采用，见下）**：

1. **重做行结构（方案 A）**——2026-12-29 实派四轮重做（scan 61／63／65／66，派发提示明确要求逐印刷行）。**行结构收益成立**：四页 body 行数 23／13／22／17，均逐印刷行；`rounds check` 四份全绿。**但文字正确性不升反降**：重做轮漏掉已裁定的 `Semitic.`（**2026-12-30 纠正：`Semitic.` 才是印本读法，`,Semitic` 为误裁**）、把 `kamkal` 读成 `kankal`（**2026-12-30 纠正：方向相反——`kamkal` 才是印本读法**）、并把 `pre-scribed`／`sub-stances` 读成 `pre-cribed`／`sul-stances`（均为新引入错误）。评估见 `state/001-lane-V1.2/redo-v2/assessment.json`。**结论：单轮重做不继承既有裁定，OCR 随机错误独立分布，故「重做」不能替代「多轮＋裁定」**，只能作为补充轮次参与比较。
2. **借词对清单归并（方案 B）**——实测该批共 **67 个「连字符紧接字母」词**，其中真复合词与断词无法用字符串规则区分：`Tigris-Euphrates`（真河名，错拆会破坏专名）与 `Pseudo-Callis`（实为 `Pseudo-Callisthenes` 的断词，不处理则留残迹）二者同形。曾试「两侧首字母大写即保留」的规则，会把 `Pseudo-Callis` 误判为专名。**故方案 B 在字串层面不安全**。
3. **接受为永久待决（方案 C）**——断词差异不计入共识判据。**当前实际状态**（`normalize_compare` 只归并跨行断词，合并行断词保留差异）。

**结论**：合并行断词的本质是「某一轮违反了逐印刷行的转写规范」，属**转写质量问题**，须在写回或重做环节解决，不是比较器能安全承担的。本批 40 对断词保留为待决项，用户裁定后再处置。

**2027-01-01 收口补记（用户裁定已执行，本未决项销案）**：

1. **用户裁定与批次作废**：用户已于 **2026-12-30** 裁定合并行断词采**方案 A（重做行结构）**（见 `specs/001-critical-en-base-text/execution-log.md` 2026-12-30「V1.2 批A 方案 A 执行」条）；同日又因 30 份 staging 缺 R-17 元数据、跨页续注被拆及比较器假共识触发 `spec.md` §7-4，用户裁定 **Q2-A 整批作废重做**（`results/2026-12-30-v12-batch-a-void-and-redo.md`）。上述“40 对”断词全部产生于**已作废的旧批**，随批次作废不再构成任何待处置对象；它不是一项新的、尚待用户决定的方案选择题。
2. **现行重做批复算（2027-01-01）**：`_sources/ocr/vol1_1929_dli/rounds/` 21 份重做记录（scan 60–66 × r01–r03）按契约 `lines` 逐印刷行；实测各页三轮 `body` 块的 `lines` 行数逐一相等（如 scan 60 三轮均为 33 行、scan 61 为 23／10 行两块等，最小块行数 2、最大 33 均为短段／引文块）；`rounds check --require-r17` **21/21 ok**（exit 0）；`rounds compare` **7/7 页 `consensus=true`、`status=consensus`、`diff_counts` 全 `{}`**。现行批中已不存在“某轮压成段落一行、某轮保留折行”导致的断词分歧。
3. **比较器口径保持不变**：`normalize_compare` **不**吞掉无空白连字符（`astro-logical` 与 `astro-logical` 保持原样，不猜合词），继续保护 `Tigris-Euphrates` 等真连字符专名，仅在书写／转写层由 `transcription-plan.md` §3.2-3（`lines` 逐条对应原书印刷行）保证行结构，由多轮比较＋页图裁定闭合。
4. **派生产物同步**：原 git 跟踪的 `baseline/transcription/vol1/md-draft/en/_rounds/vol1_1929_dli/rounds-compare.jsonl` 仍为作废前旧输出（`consensus=false`、引用旧路径），已于 2027-01-01 用 `thorndike rounds compare _sources/ocr/vol1_1929_dli/rounds` 重新生成（确定性输出，`consensus_pages=7`），消除“入库旧稿与现行批次矛盾”。`results/001-lane-V1.2/2026-12-29-batch-a-third-read.md` 为已作废旧批的第三读稿，保留历史原貌并在文首加作废横幅（见同日执行补遗提交）。
5. **残留说明（非本断词项）**：重做 21 份的逐轮 Markdown 草稿（ADR-0153）尚未并入 `md-draft`——当前 `thorndike rounds` 无 Markdown 导出子命令，职能脚本 `md_rounds.py` 已于 2027-01-01 可逆隔离保存（见 ADR-0186 与隔离清单），需由后续 Rust 导出子命令承担；V1.1 旧批的 R-17 元数据衔接问题见 `results/2027-01-01-approved-rulings-verification.md` §3.2。
6. **2027-01-01 二次核查更正（防误读第 2 点）**：第 2 点所述 `compare` 7/7 经随后只读比对 `raw/`（未改子代理盲读原件）证实，是**对 `raw/` 改写 158 行文字、并以同一硬编码 `session_id`／`created_at` 盖写全部 21 份后的归一后一致**；未改 `raw/` 的原生 `rounds compare` 为 **0/7 共识**（7 页全 `needs_extra_round`）。因此：① 第 2 点“行结构三轮一致”（`body` `lines` 行数未变）结论**仍然成立**，合并行断词 40 对的行结构问题确已解决；② 但“7/7 共识”**不得解释为独立盲读自然达成**，依既有 R-17 这 7 页须恢复为“待用户按 R-17 裁定”，详见 **ADR-0186**。
7. **2027-01-02 追记（D-25）**：用户按 R-17 批准选项 A（ADR-0188），这 7 页归一后工作读数成为已裁定工作底本（仍非独立盲读天然一致）；`md_rounds.py` 职能由 **ADR-0189** 的 `thorndike rounds markdown` 承接，V1.2 21 份逐轮 Markdown 草稿已生成入 `md-draft`。

## 落点

* `thorndike-core/src/rounds.rs`（`normalize_compare` 增跨行断词归并；`text_diff` 改词级 LCS；新增 `similar_ops`／`classify_segment`／`punct_only_change`／`OpKind`／`bucket_text`／`Buckets`；`layout_signature` 精简；`whitespace` 不产生 `differences`；`rounds` 单测 11 → 14）
* `state/001-lane-V1.2/apply_rulings.py`（裁定写回：脚注栏数、块归属、页边提要；自动变体抽取已停用）
* `state/001-lane-V1.2/apply_explicit_fixes.py`（显式清单写回，无推断）
* `state/001-lane-V1.2/fix_scan63_corruption.py`（事故回改）
* `state/001-lane-V1.2/extract_hyphen_pairs.py`（断词词对提取，供后续归一或重做使用）
* `state/001-lane-V1.2/redo-v2/`（方案 A 实测四轮重做及其评估 `assessment.json`）

## 引用

* ADR-0143（`rounds` 工具链与 ALTO 4.4 导出）、ADR-0147（lane 写域）、ADR-0169 所依据的 001 §3.2 统一口径第 2／3／4 条
* `specs/001-critical-en-base-text/results/001-lane-V1.2/transcription-plan.md` §3.2、§5
* 用户 2026-12-29 裁定（方案 A 分层共识）
