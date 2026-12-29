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

## 落点

* `thorndike-core/src/rounds.rs`（`normalize_compare` 增断词归并；`text_diff` 改词级 LCS；新增 `similar_ops`／`classify_segment`／`punct_only_change`／`OpKind`；`rounds` 单测 11 → 14）

## 引用

* ADR-0143（`rounds` 工具链与 ALTO 4.4 导出）、ADR-0147（lane 写域）、ADR-0169 所依据的 001 §3.2 统一口径第 2／3／4 条
* `specs/001-critical-en-base-text/results/001-lane-V1.2/transcription-plan.md` §3.2、§5
* 用户 2026-12-29 裁定（方案 A 分层共识）
