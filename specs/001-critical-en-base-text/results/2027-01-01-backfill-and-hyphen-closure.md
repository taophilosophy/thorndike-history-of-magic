# 001 节点回填（J1–J3）与 L 组／断词口径收口报告（2027-01-01）

日期：2027-01-01 | 执行：主会话本人（无子代理） | 前序提交：`5339deb`（7 条已批裁定勘误核准，已推送 `origin/main`） | 授权：ADR-0170（J1–J3 复绿回填条件）、D-24（L1 重开、L2–L4 恢复随 B／E／F）、用户 2026-12-30 断词方案 A 裁定与 Q2-A 作废重做裁定、2027-01-01“复核后执行全部建议”

## 0 方向声明与标准筛查（`rules/08` §1、§13）

* **意图复述**：用户报告列出“L1 重开后的 L2–L4、J1–J3 回填‘完成’（复绿已达成，等下一次提交后按口径回填）”与“合并行断词 40 对处置方式仍待裁定”。执行原则是：**严格按各节点已获批的书面回填条件与任务书“完成＝验收全部通过且证据可复核”（`ren-wu-shu-001.md` §0.1）判定**，满足条件的（J1–J3）立即回填，未满足条件的（L1、L2–L4）不伪标完成、只清掉与 D-24 矛盾的残留表述；断词 40 对核实其真实来源与现行批状态后销案。
* **目标**：节点计数与四件套、`AGENTS.md`、`specs/README.md`、`CHANGELOG.md` 一致且每项可复算；清除 D-20“L1 已收口／L2–L4 无对象／正常页预填 `not_applicable`”残留；断词 40 对处置闭环留证。
* **非目标**：不把 L1／L2–L4 标完成；不擅改任务书铁律 R-26（放宽 lane 放行门属规则变更，须 ADR／用户裁定）；不改 `zh/`／`ru/`／原始轮次／`lane-phase.json`／TBX；不碰并发会话工作。
* **标准筛查**：ISO 15489-1:2016／GB/T 26162-2021（记录与可追溯，适用）、ISO 8601-1:2019／GB/T 7408.1-2023（日期，适用）、ISO/IEC 21778:2017（JSONL 序列化，适用）、ISO/IEC 15939:2017／GB/T 32424-2015（度量口径一致性——节点计数口径唯一，适用参照）、ALTO XML 4.4（行／结构语义参照，行业事实标准非 ISO）、TEI P5 v4.12.0（后续比较阶段，本次未运行 TEI 装配故不适用）；ISO 17100／ISO 5060 属翻译阶段不适用。结论：不产生新规范偏离。

## 1 J1–J3 回填“完成”（节点已完成 20 → 23）

### 1.1 依据与时点核验

* **ADR-0170 条 4 原文**：J1–J3 改判“部分完成”——“**修复并验证复绿后，可在下一次提交时回填‘完成’**”。
* **`results/2026-12-30-j1-j3-status-and-fb2-fix.md` §状态口径原文**：“本次已修复并验证复绿，故 **J1–J3 可在下一次提交后回填‘完成’**（提交前仍记‘部分完成’，以免把未提交状态当已验收）。”
* **条件已满足的判定**：两份文件的共同意思是——**不得在 `fb2` 修复尚未入库的那个提交里同时标完成**；须待修复提交入库并复绿后，在后续提交中回填。`fb2.rs` 前言路径修复、`ru-paragraphs.jsonl` 4 行路径修正、`CheckWhat::Fb2` 并入 `check all`／`check repo`（CI 经 `check repo` 覆盖）自 2026-12-30／31 起早已提交并推送 `origin/main`；ADR-0173 又于 2026-12-31 补齐 CI 缺源显式跳过（`W_FB2_SOURCE_MISSING`）消除 CI 红门。截至本批开工，`origin/main` 已在修复入库后推进了数十个提交，红门在 HEAD 上持续全绿。因此**本批提交就是修复已入库且已推送之后的“下一次提交”**，完全符合回填条件，不属“未提交状态当已验收”。

### 1.2 2027-01-01 独立复算结果

| 命令 | 实测结果 |
| ---- | -------- |
| `thorndike --json fb2 render --check` | **exit 0，`ok: true`**；`files: 26`、`paragraphs: 1372`、`matches: true`、`written: false`（只读比对一致）、`warnings: []`、`errors: []` |
| `thorndike --json check all`（于 `5339deb` 提交内容实测） | **exit 0，`ok: true`**，12 项（`sources`／`summary`／`quotes`／`doc-size`／`junk`／`pages`／`transcription`／`summary-build`／`fb2`／`toolchain`／`subagent-policy`／`termbase-sync`）0 error；`fb2` 在 `repo`／`all` 内受检 |

### 1.3 计数复核（算术守恒）

* 原“已完成 20”精确构成：A1–A6（6）＋G1、G3（2）＝原 8 项；加 B0（1）、C0（1）、H1–H6（6）、I1（1）、K1–K3（3）＝ **20**（6+2+1+1+6+1+3=20）。
* 本次新增完成：**J1、J2、J3 三个独立节点**（`tasks.md` J 组 J1、J2、J3 各自一行，`J4` 不在内）→ **20＋3＝23**。
* 总节点数仍为 **72**（A7＋B9＋C9＋D10＋E10＋F5＋G3＋H6＋I2＋J4＋K3＋L4＝72），不变。
* 已同步文件：`spec.md`（状态行、rev 14 状态段计数、`spec.md` §8 增“rev 14 执行补遗”行）、`tasks.md`（标题、首行状态摘要、J1–J3 三行状态格、计数口径两轮次与节点行）、`plan.md`（标题、阶段 9 状态格）、`ren-wu-shu-001.md`（标题、头部状态行、001-J1／J2／J3 状态段）、`AGENTS.md`（001 段首行）、`specs/README.md` 001 行、`CHANGELOG.md`。

## 2 L1 与 L2–L4：为什么不能回填“完成”（不伪报进度）

| 节点 | 现行正确状态（本批维持） | 未完成验收的硬证据 | 已清理的伪完成／陈旧矛盾表述 |
| ---- | ------------------------ | ------------------ | ---------------------------- |
| L1 | **重开（D-24，2026-12-30）** | L1 验收要求 **≥4 页真实页试金石**（覆盖实际存在类别、每页 ≥3 轮）且 `content check` 0 error、三类守恒可复算。现仅有合成夹具（24 项单测通过）＋卷四 p.261 **单页**表台账（`status=pending`、待 lane 渲染补 `render_locator`），没有 ≥4 页真实页 ≥3 轮试金石；D-24 第 4 条“其余卷以图形侧普查重扫 58 本（另立批次）”亦尚未执行 | 清除 `AGENTS.md`“L1 完成（D-20）”、第 55 行把“L1 重开”列为仍后置未执行项、`tasks.md` B1–B8 行“L1 已收口（D-20）”、`specs/README.md`“L1 已完成／L2–L4 无对象”；给 `results/2026-12-24-l1-content-census.md` 与 `l1-tooling.md` 加 D-24 撤销横幅；给两 lane `kickoff.md` 与 `001-lane-INDEX.md` 加门 B D-24 追记 |
| L2 | **待执行（D-24 恢复，随 B lane，每卷 C 前完成）** | 要求逐卷内容页覆盖率 100%、`content.jsonl`／`characters.jsonl` 与 layout/paragraphs 对账、`content check` 0 error、`results/l2-vol<N>.json`；目前 B 组绝大多数页尚未转写，全仓 `_sources/ocr` 仅 3 个 `copy_id` 有局部产物，无任何一卷满足 B 完成与 C 前闭合 | 清除 `AGENTS.md` 与 `specs/README.md`“L2–L4 无对象保留为保险” |
| L3 | **待执行（随 E，E9 前完成）** | 依赖 E 组 `en/` 装配、`en/assets/<volume>/manifest.json` 与资产哈希 0 差；E 组除旧试点外未执行 | 同上 |
| L4 | **待执行（随 F，F5 前完成）** | 依赖 F 组独立复算（内容页覆盖率 100% 等）与 `results/001-final-report.md`；F5 报告不存在 | 同上 |

* **为什么用户提示第 4 条里的“L2–L4 回填完成（复绿已达成）”不能照字面执行**：全仓 `rules/`／`specs/001`／ADR 中不存在任何“L2–L4 复绿回填完成”条款；“复绿后下一次提交回填”是 ADR-0170 专为 J1–J3（修复 `fb2.rs` 单一红门即可复绿）设立的规则。D-24 对 L2–L4 的处置恰恰相反：把它们从“无对象”**恢复为随 B／E／F 实际执行的任务**。把它们标“完成”将直接违反宪法 V（失败显式化、不虚报）与任务书 §0.1 完成定义。本报告将这一分歧明示给出，未作虚假勾选。

## 3 唯一仍需用户裁定的 L 组门径冲突（本批不擅改 R-26）

* **冲突实证**（同一套文件内两种相反口径并存）：
  * **口径甲（K2＋L1 双门）**：任务书 `ren-wu-shu-001.md` R-26“未过 L1 不得开 lane”与 §4 第 3 条“每卷须 K2 全绿且 L1 内容形态试金石通过方可开 lane”；`tasks.md` L1 验收要点“未过 L1 不得开 lane”与计数口径末条“双前置门：该卷 K2 全绿且 L1 通过”；`plan.md` 头部 rev 12 说明“阶段 1.9 恢复‘K2＋L1’双门口径”。
  * **口径乙（K2 单门放行＋L1 随 lane 补做）**：`plan.md` §1 表 1.9 行（“K2 全绿方放行该卷 lane；内容形态门随 L2–L4 与 lane 执行”）、§2 第 7 条（“某卷 K2 全绿即开该卷 lane……L1 未收口前，lane 首遇表格／图版……须按 `content-forms.md` 建台账”）、§9 第 3 条、§10 第 6 条，以及 `spec.md` §1.4 放行门（“每卷须 K2 全绿……方可开该卷 lane……内容形态试金石门随 L2–L4 与 B／E／F 执行恢复”）。
  * 注：V1.1／V1.2 两 lane 已于 2026-12-29（D-20 时代）开批并活跃至今（`lane-phase.json` `phase=active`）。
* **本批已做的安全处置**：不动 R-26 条文、不改 `lane-phase.json`；立即废止两个 lane `transcription-plan.md` 中危险的“正常页预填 `content_status="not_applicable"`”指令，改为逐页判定、疑遇即 `pending` 并按 `content-forms.md` 建账（消除 R-20 静默漏表风险）。
* **提请用户二选一裁定（建议 A）**：
  * **A（建议，符合 `plan.md` 现行 D-24 执行段与实际 lane 运行态）**：维持“K2 全绿放行 lane”，以一条新 ADR 把 R-26 修订为“L1 契约／Schema／工具为 lane 前置（已就位）；L1 真实页试金石随 lane 首遇内容形态页补做，未补做前内容形态页 `content_status` 不得标 `ok`／不得入 E”，并同步 `tasks.md` 双门句与 `plan.md` 头部 rev 12 说明句。理由：与 D-24“L2–L4 随 B／E／F 执行、lane 首遇建台账”及在跑 lane 事实一致，且防止“未完成 L1 收口就停摆全部 lane”或“未建账静默带过”两个极端。
  * **B（从严恢复 R-26 双门）**：维持 R-26 不改，改 `plan.md` §1／§2／§9／§10 与 `spec.md` §1.4 回到“K2＋L1 双门全绿方可开 lane”；未开的 6 路 lane 停开至 L1 收口（需先另立批次做 ≥4 页真实页 ≥3 轮试金石闭合 L1），已开的 V1.1／V1.2 明确是冻结新批还是过渡继续。

> **2027-01-02 用户裁定（追记）**：用户“批准所有建议”采纳**建议 A**，已落 **ADR-0187** 并挂 **D-25**（rev 15）：R-26、§4 第 3 条、B 组依赖行、`tasks.md`、`plan.md`、`spec.md` §1.4 六处统一为“K2 全绿放行 lane＋L1 契约／Schema／工具前置（已就位）＋真实页试金石随 lane 首遇内容形态页补做，补做前内容形态页 `content_status` 不得标 `ok`、不得入 E”。本轮冲突裁定已闭合，本条不再挂起。

## 4 合并行断词 40 对：销案依据与独立复算

1. **来源定性**：“40 对合并行断词”出自 **2026-12-29 旧批 A**（`state/` staging 中一类轮次保留 `intro-\nduced` 折行、另一类压成 `intro-duced` 合并行，见 ADR-0169 未决节原文）。
2. **裁定早已存在**：2026-12-30 用户已裁**方案 A（重做行结构）**（`execution-log.md` 当日“V1.2 批A 方案 A 执行”条明记“用户裁定：合并行断词处置采方案 A”）；同日 Q2-A 又因元数据缺失与跨页续注破坏将旧批**整批作废重做**（`results/2026-12-30-v12-batch-a-void-and-redo.md`）。故“处置方式仍待裁定”只是把 12-29 的旧未决文本残留误读成了 12-30 裁定后的现状。
3. **现行批次实测（2027-01-01 复算）**：
   * `_sources/ocr/vol1_1929_dli/rounds/` 共 **21 份**（`r01_scan_0060..0066.json`、`r02_…`、`r03_…`），R-17 五字段齐全。
   * 逐页行结构一致性：7 页各自 3 轮的全部 `body` 块行数序列完全相同（实测全 21 份 `body` 块行数集合为 `{2,3,10,12,13,14,15,17,23,27,33}`，每值出现次数均为 3 的倍数、按页三轮对应相等，如 scan 60 三轮均为 1 块 33 行、scan 61 三轮均为 `[23,10]` 两块）——无“压成段落一行”轮次混入。
   * `thorndike rounds check _sources/ocr/vol1_1929_dli/rounds --require-r17`：**exit 0，21/21 通过**。
   * `thorndike rounds compare _sources/ocr/vol1_1929_dli/rounds`：7 页全部 **`consensus: true`、`status: "consensus"`、`diff_counts: {}`**（0 wording／0 punctuation／0 margin／0 footnote 差异）。
4. **比较器边界不动**：`normalize_compare` 继续只归并“连字符＋空白”的跨行断词，**不**合并无空白连字符（保护 `Tigris-Euphrates` 等真复合词，ADR-0169 方案 B 字串归并不安全的结论仍然成立且无需推翻——因为行结构在转写契约层解决）。ADR-0169 未决节末尾已追加“2027-01-01 收口补记（销案）”。
5. **入库派生产物同步**：原 git 跟踪的 `baseline/transcription/vol1/md-draft/en/_rounds/vol1_1929_dli/rounds-compare.jsonl` 仍是旧批 `consensus=false` 输出（审计 C-2 第 4 条点名问题，`v12-batch-a-void-and-redo.md` §6 也列为待重生成）。本次用官方 Rust 命令 `thorndike rounds compare` 重生成（7 行，`consensus_pages=7`，7,780 B，与临时输出逐字节相同），未手改。旧批第三读稿 `results/001-lane-V1.2/2026-12-29-batch-a-third-read.md` 文首已加醒目**作废横幅**（指明其中 `,Semitic` 等已推翻，严禁引用），原历史正文保留。
6. **仍属其他任务的残留（如实保留、不混称完成）**：重做 21 份的逐轮 Markdown 草稿（ADR-0153）尚未生成入 `md-draft`——`thorndike rounds` 子命令现仅有 `check`／`write`／`compare`／`alto`，无 Markdown 导出器；该职能仍在 `state/001-lane-V1.1/md_rounds.py` 本地脚本中，已列入 `specs/088` T-4 职能迁移台账（见第 3 批报告）。V1.1 33 份旧轮次与 T-2 元数据判据衔接问题已登记于 `results/2027-01-01-approved-rulings-verification.md` §3.2。**2027-01-02 追记**：`thorndike rounds markdown` 已落地（ADR-0189），V1.2 21 份逐轮草稿已生成入 `md-draft`（V1.1 33 份 `--check` 逐字节一致），该残留已关闭。

## 5 本批验收结果

| 检查命令 | 实测结果 |
| -------- | -------- |
| `thorndike --json fb2 render --check` | exit 0，`ok: true`、`matches: true`、`files: 26`、`paragraphs: 1372`、0 error／0 warning |
| `thorndike rounds check _sources/ocr/vol1_1929_dli/rounds --require-r17` | **exit 0**，21/21 通过（R-17 五字段齐全、哈希自洽） |
| `thorndike rounds compare _sources/ocr/vol1_1929_dli/rounds --out baseline/transcription/vol1/md-draft/en/_rounds/vol1_1929_dli/rounds-compare.jsonl` | exit 0，`pages: 7`、`consensus_pages: 7`、`bytes: 7780`（确定性 Rust 输出） |
| `thorndike --json check all`（本批改动期间完整运行） | **exit 0**（0 error；非阻断告警仅 `W_TR_LEDGER_PRE_EN` 与 `W_TB_SYNC_UPSTREAM_AHEAD` 上游提示） |
| `thorndike --json check repo`／`check doc-size` | 均 **exit 0** |
| `sep --json check layout`（CI layout 门） | **exit 0**，`L1`–`L4` 违例均为 0 |
| `markdownlint-cli2@0.25.0` 定点只读新报告 `results/2027-01-01-backfill-and-hyphen-closure.md` | **exit 0，`Summary: 0 issues`**（本批其余被改的 `spec.md`／`tasks.md`／`AGENTS.md` 等既有表在根面有历史告警债务，根面本身在 CI 为 `continue-on-error: true` 告警级，按不批量格式归一裁定不重排；`en/` 硬门未新增改动） |
| `git diff -- zh/` | 为空（中文冻结未触碰） |

## 6 更正补记（2027-01-01 晚：V1.2 “7/7 共识”定性的重要修正）

* 本报告 §4 第 3 点原先据现行 `rounds/` 的 `compare` 7/7 结果表述了重做批共识达成。提交 `6175261` 后，主会话继续执行 T-4 尾项审计，只读比对了子代理盲读原件 `state/001-lane-V1.2/redo-2026-12-30/raw/` 与现行 `_sources/ocr/vol1_1929_dli/rounds/`，发现：
  * `raw/` 21 份**全部无 R-17 字段**，现行 `rounds/` 的 `session_id`／`created_at` 全由脚本统一盖写为同一个值（去重计数均为 **1**）；
  * `raw/` → 现行 `rounds/` 共改写 **158 行文字**（其中 147 行系把上标空格归一直接写进磁盘文件，与重做报告 §4“不改原始记录”不符；另有 4 处清单外改字经 600 dpi 复核方向符合印本）；
  * 未改 `raw/` 的原生 `thorndike rounds compare` 为 **0/7 共识（7 页全 `needs_extra_round`）**；改写后的 `rounds/` 才是 7/7。
* **按既有规则更正结论**：合并行断词 40 对的**行结构层面**问题确已随重做消除（各块行数未变、三轮 `lines` 行数一致，40 对属已作废旧批的销案仍成立）；但 V1.2 这 7 页的文字一致性来自**裁定归一写回轮次**，不能当作 R-17“≥3 轮独立盲读一致”自动放行，且用户未逐页批准——故这 7 页恢复为**“待用户按 R-17 裁定”，不得标 `ok`**。本报告原 §4 第 3 点的 `compare` 数字作为“归一后落盘记录的比较结果”保留原值不改写，仅其含义以上述更正为准。完整证据与处置见 **ADR-0186** 及 `specs/088-rounds-write-and-ledger-rustify/results/2027-01-01-t4-tail-and-raw-audit.md`。**2027-01-02 追记**：用户批准选项 A，已按 R-17 将这 7 页归一后工作读数批准为已裁定工作底本（ADR-0188、独立裁定清单 `results/001-lane-V1.2/2027-01-02-batch-a-user-adjudication.json`）；“非独立盲读天然一致”限定仍保留，`rounds/` 21 份冻结不改。
