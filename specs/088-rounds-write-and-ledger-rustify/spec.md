# 088 轮次写入与台账修复 Rust 化（无 Python、无 `state/` 证据黑洞）

状态：实施中（T-1／T-2／T-3／T-5 已落地；2027-01-01 增 T-1 写一次保护 ADR-0186；T-4 已删原 4 具名脚本并将 lane 尾项 16 脚本可逆隔离出 lane 目录，物理删除待职能收口与保留期届满；2027-01-02 增 `rounds markdown` 补齐逐轮 Markdown 职能（ADR-0189），V1.2 21 份草稿已入 `md-draft`，保留期不豁免（D-25））| 立项：2026-12-30
关系：新增；落实 `rules/08-intent-first.md` §12（同类发案二次即升防线）；修订 ADR-0159-3（批次日志）与 ADR-0147（lane 写域）的执行手段；与 ADR-0170（fb2 门禁并入）／ADR-0171（errata 契约同源）并列

## 1 问题（实证）

V1.2 批 A 的两类失败**都源于用 Python 脚本改写受控记录**：

| 事实 | 复算口径 | 后果 |
| ---- | -------- | ---- |
| 30 份 staging 记录**零** R-17 元数据 | `grep -rl` 对 `session_id`／`model`／`image_sha256`／`output_sha256`／`created_at` 皆 0 命中（30/30 缺失，本次独立复算） | 无法回溯“哪一轮由哪个模型在何时读的”，R-17 契约形同虚设 |
| p.16→p.17 跨页续注被拆 | 印本 p.16 末行 `…mystic properties as-`、p.17 首行 `cribed to the number seven…`（`ascribed`）；现 staging 里 p.16 为 `footnote`、p.17 同句为 `body` | 脚注结构破坏，而 `rounds check` 仍全绿（检查器不校验跨页连续性） |
| 证据全在 `state/`（gitignore） | `state/001-lane-V1.2/` 下 30 余个脚本与批次 JSON，仓库内零证据 | 审计不可复核；`state/` 一旦损坏则整批不可重建 |

三条共同根因：**受控记录由一次性脚本就地改写**（`normalize_rounds.py`／`apply_rulings.py`／`fix_redo_v2.py`／`fix_scan63_corruption.py`），且改写后由同一批人自评通过。

## 2 目标（三门前置）

把轮次写入与台账修复全部交给 Rust 子命令，使脚本无法绕过：

### 门 1 `lane-scope`：写入路径白名单

`thorndike rounds write` 只接受 `--lane <V1.1|V1.2|…>` 与 `--copy <copy_id>`，落点由登记推导（`_sources/ocr/<copy_id>/rounds/`），**不接受任意 `--out`**。任何试图写入 `baseline/transcription/` 之外或跨 lane 的调用即 `E_LANE_SCOPE`。

### 门 2 元数据强制

`rounds write` 与 `rounds check` 都要求每份记录含 R-17 元数据：

| 字段 | 语义 | 来源 |
| ---- | ---- | ---- |
| `session_id` | 产出该轮的主会话／子代理会话标识 | 写入时由主会话传入 |
| `model` | 产出模型标识 | 同上 |
| `created_at` | ISO 8601 时间戳 | 同上 |
| `image_sha256` | 渲染页图哈希 | 写入时从 PNG 计算，不接受外部传入 |
| `output_sha256` | 记录自身规范化哈希 | 写入时自算 |

缺任一项：`rounds write` 拒绝写盘（`E_ROUNDS_META`）；`rounds check` 报错。存量 30 份记录按本规格 §4 处置（作废重做，不补写）。

### 门 3 ALTO XSD 校验

`rounds alto --validate` 在导出后立即用内置或外部 4.4 XSD 校验；失败即 `E_ROUNDS_ALTO_INVALID`。本仓库已实测官方 XSD 可用（2026-12-30，`VALID`），见 `contracts/rounds-jsonl.md` §5。

### 附加（本规格同期落地，已实测）

* **跨页续注校验**：`rounds check` 增 `E_ROUNDS_CONTINUATION`——若 `scan_page = n` 的末块以 `-` 结尾、`scan_page = n+1` 的首块以对应字母开头，则两者须同为 `footnote` 或同为 `body`（同一续接类型），且须在台账记 `continuation` 关系；不得一方 `footnote`、一方 `body`。
* **脚注切分口径**：`rounds check` 校验 `footnotes[].key` 与 `blocks` 中 `kind=footnote` 的条数一一对应；不一致即 `E_ROUNDS_FN_SPLIT`。

## 3 任务分解

| 编号 | 任务 | 验收 |
| ---- | ---- | ---- |
| T-1 | `thorndike rounds write`（lane-scope＋元数据＋原子写） | 三夹具：越界 lane 拒绝／缺元数据拒绝／正常写入成功且哈希自算一致 |
| T-2 | `rounds check` 增元数据、跨页续注、脚注切分三谓词 | 存量 30 份必红（证明检查能拦）；新批必绿 |
| T-3 | `rounds alto --validate`（内置 XSD 校验） | 导出件全部 `VALID`；注入非法属性必红 |
| T-4 | 迁移：lane 轮次处理脚本的职能由上述子命令承担后移除脚本（原授权范围为四个具名脚本，尾项 16 个见 §8） | 目标 lane 目录 `state/001-lane-V1.1/`、`state/001-lane-V1.2/` 无 `.py` 脚本（可逆隔离出 lane 目录亦计入移除出活目录，须留哈希与恢复清单）；`rg -e python -e .py` 对两 lane 的 `results/001-lane-V1.1/`、`results/001-lane-V1.2/` 返回零命中；尾项物理删除须过 §8 前置条件 |
| T-5 | 批次日志 Rust 化：`thorndike lane log --append`（防手改，带时间戳与哈希） | 每次写盘留痕；`--check` 复算一致 |

## 4 与作废重做的关系

V1.2 批 A 已按 `spec.md` §7-4 作废重做（2026-12-30，`results/2026-12-30-v12-batch-a-void-and-redo.md`）。重做批次**须经 T-1／T-2 门**方可标 `ok`；在 T-1 落地前，重做批次的记录由主会话按本规格 §2 门 2 的字段手工登记并逐字校验，且**不得**再经任何脚本改写。

## 5 边界

不改 `en/`／`zh/`／`baseline/errata/shards/`；不新增 Python；`unsafe` 全域禁止；`state/` 仍不入库（但证据改为入 `results/`）。

## 6 证据

* 本次审计与复算：`results/2026-12-30-001-full-audit.md`（§3 三项 Critical 之一即本条问题）
* 元数据缺失复算：本次会话 `grep` 统计（30/30）
* 跨页续注目视：`state/001-lane-V1.2/` 外的 150 dpi 渲染（已清理）

## 7 实施记录（2026-12-31，T-1／T-2／T-3／T-5 落地）

* **T-1 `rounds write`**（`thorndike-core/src/rounds.rs`＋`lane_guard.rs`）：只接受 `--lane`／`--copy`／`--in-file`／`--image`／`--session-id`／`--model`／`--created-at`，无 `--out`；落点由 58 本登记（`baseline/sources.json`＋`baseline/alt-sources.json`）与 ADR-0147 lane→卷域推导为 `_sources/ocr/<copy_id>/rounds/r<RR>_scan_<NNNN>.json`；越界／未登记 lane／copy 卷号不符 → `E_LANE_SCOPE`；非 ISO 8601 → `E_ROUNDS_META`；非 PNG 页图 → `E_ROUNDS_META`；`image_sha256` 由 PNG 字节实测、`output_sha256` 由递归键排序紧凑 JSON（排除自身）SHA-256 自算，不接受输入值；原子写。
* **T-2 `rounds check`**：`validate_r17`（缺省对含任一 R-17 字段的批次强制全套并验 `output_sha256`；无元数据的历史批次记 `W_ROUNDS_META_ABSENT`；`--require-r17` 将缺项升为 `E_ROUNDS_META`，用于存量无元数据批次“必红”验收）；`validate_continuation`（相邻扫描页 `-` 断词接续且块类型 footnote／body 不一致 → `E_ROUNDS_CONTINUATION`）；`validate_footnote_split`（`layout.footnotes` 条数 ≠ `blocks` 中 `kind=footnote` 条数 → `E_ROUNDS_FN_SPLIT`）。实测真实 V1.2 重做批 21/21 `ok=true`、0 警告 0 错误。
* **T-3 `rounds alto --validate`**：官方 ALTO 4.4 XSD 以 `include_str!` 内置（`thorndike-core/data/alto-4-4.xsd`，ALTO Editorial Board 已全球放弃版权；`--xsd` 可外置）；`lane_guard::validate_alto_44` 解析 XSD 的 complexType／simpleType／attributeGroup／extension 继承，校验 ns-v4 命名空间、`alto@SCHEMAVERSION=4.4`、元素与属性白名单、required 属性、几何属性有限非负；失败 `E_ROUNDS_ALTO_INVALID` 且不写盘。范围声明：非完整 XSD 1.0 验证器（不验元素顺序）。实测真实记录导出 `xsd_valid=true`（10,989 B），注入 `BOGUS` 属性单测必红。
* **T-5 `lane log --append/--check`**（`thorndike-core/src/lane.rs`）：落点由 lane 推导 `specs/001-critical-en-base-text/results/001-lane-<lane>/batch-log.jsonl`；每行规范化 JSON 带 `prev_sha256` → `entry_sha256` 哈希链；追加前复算既有链，断裂拒绝追加；`--check` 逐行复算哈希、链衔接、lane 一致、copy 属域与 ISO 时间戳，违例 `E_LANE_LOG`。
* **T-4 迁移**：`state/001-lane-V1.2/{normalize_rounds,apply_rulings,fix_redo_v2,fix_scan63_corruption}.py` 四个具名脚本已删除（其职能由 `rounds write`／`rounds check`／`rounds alto --validate` 与 `lane log` 承担）；`specs/001-critical-en-base-text/results/001-lane-V1.2/` 对 `python|.py` 检索 0 命中。**未完成部分**：`state/001-lane-V1.2/` 另有 `apply_explicit_fixes.py`、`extract_hyphen_pairs.py` 与 `redo-2026-12-30/*.py`，以及 `state/001-lane-V1.1/` 的 lane 本地草稿脚本，不属本批四个具名脚本授权范围，保留待各 lane 归档后删除。
* **验收**：新增单测 9 项（`lane_guard` 5、`lane` 2、`rounds` 2）全绿；`thorndike-core` 全测 363 通过；`rounds check _sources/ocr/vol1_1929_dli/rounds` 真实批 21/21 绿；`rounds alto ... --validate` 真实记录 `xsd_valid=true`。

## 8 T-4 尾项处置与 V1.2 重做批原始性核查（2027-01-01，ADR-0186）

* **尾项 16 个脚本已移出活 lane 目录（可逆隔离，非硬删）**：`state/001-lane-V1.1/` 10 个、`state/001-lane-V1.2/`（含 `redo-2026-12-30/` 4 个）6 个 `.py` 全部以同卷原子移动迁入 `state/_quarantine/088-t4-2027-01-01/<原相对路径>.py.quarantined`，16/16 移动前后 SHA-256 逐件一致、字节数与 mtime 保留，lane 目录 `.py` 计数为 **0**；两 lane `results/` 目录对 `python|.py` 检索亦为 **0** 命中。选择可逆隔离而非立即硬删的理由：① ADR-0173 决策 6 的 `state/` 30 天保留期（这些文件仅 2–3 天）且 `lane-phase.json` 仍为 `phase=active`（V1.1／V1.2 未归档）；② `md_rounds.py`（逐轮 Markdown 投影）与 `build_ledger.py`（台账生成）等职能尚未 Rust 化；③ 用户要求“执行全部建议”消除 T-4 尾项，可逆隔离同时达成“lane 目录零 `.py`、排除地雷误跑”与“证据零丢失可回溯”。
* **两颗地雷脚本解除**：`apply_explicit_fixes.py` 硬编码已被 1600 dpi 证伪的 `(65, "kamkal", "kankal")`（会把正确的 `kamkal` 改回错字）；`build_ledger.py` 硬编码刚由 R-01 证伪的 `fn7-2`。隔离后路径不再是 `.py`，杜绝误执行。
* **T-4 原验收句范围校正**：§3 表原写“`state/` 无 Python 脚本”系泛指笔误——`state/` 根下另有 29 个 2026-12-16～12-24 的非 lane 早期草稿 `.py`（如 `l1-survey.py`、`rev5_spec.py`），从未属于 088 的四个具名脚本或 lane 迁移范围（§7 实际执行的也只是 V1.2 四个具名脚本）。本批将 T-4 验收谓词明确收敛至两个目标 lane 目录 `state/001-lane-V1.1/` 与 `state/001-lane-V1.2/`，消除规格内部“表称全 `state/`、正文只改 lane”的自相矛盾；根 `state/` 旧脚本不在本次 lane 尾项内（若后续要清理，须按 `sep clean`／ADR-0173 30 天保留期规则另批）。
* **职能缺口（2027-01-02 部分收口）**：`md_rounds.py`（ADR-0153 逐轮 Markdown 投影）原无对应 `thorndike rounds` 子命令，V1.2 重做 21 份逐轮 Markdown 草稿当时未入 `md-draft`；**2027-01-02 用户批准立项并由 ADR-0189 落地 `thorndike rounds markdown`**（V1.1 33 份逐字节一致、V1.2 21 份已生成入 `md-draft`），该缺口关闭；`build_ledger.py` 的台账生成与 `render_pilot.py`／`crop.py` 的机械页图渲染／裁切仍无专用 Rust 子命令。详见隔离清单 `results/2027-01-01-t4-quarantine-manifest.json` 的逐件 `rust_coverage_status` 字段与恢复 PowerShell 命令。
* **重大原始性发现（只读复算 `raw/` vs `rounds/`，未改任何原件）**：
  1. `state/001-lane-V1.2/redo-2026-12-30/raw/` 的 21 份子代理盲读原始输出**全部不含** R-17 五字段；现行 `_sources/ocr/vol1_1929_dli/rounds/` 21 份的 `session_id`、`model`、`created_at` 全由脚本 `apply_v12_rulings.py` 用单一硬编码值统一盖写（21 份 `session_id` 取值集合大小＝**1**：`sess-9d3ec9a2-v12-redo-20261230`；`created_at` 全为 `2026-12-30T02:14:14Z`），无法区分三轮独立会话、不反映各轮真实完成时间。
  2. `raw/` → 现行 `rounds/` 共有 **158 行文字差异**（块结构、`lines` 行数未变）：显式裁定替换 7 行＋裁定叠加空格 1 行＋纯上标空格归一 146 行＋脚本清单外 4 处改字（`79-90`→`79-90.`、`kankal`→`kamkal`、`Assyri-`→`Assyr.-`、`⁶Ibid.,`→`⁶Ibid,`）。经主会话 600 dpi 原生裁片复核，`79-90.`（p.14）与 `Assyr.-`（p.20）均与印本相符（四处额外改字内容方向均对）；但与重做报告 §4 所称判据层归一“**不改原始记录**”不符——147 行空格变化被直接写进了轮次文件。
  3. **原生共识 vs 改写后共识**：对未改 `raw/` 跑 `thorndike rounds compare` 得 **`consensus_pages: 0`（0/7，全部 `needs_extra_round`）**；改写后的 `rounds/` 才是 `7/7 consensus`、`diff_counts` 全空。故现行“7/7 全页共识”是**裁定归一后的一致**，不能当作 R-17“≥3 轮独立盲读自然一致”绕过用户裁定。重做 7 页的最终文字**尚未获用户逐页批准**，依 R-17 与 `2026-12-30-001-full-audit.md` M-6-3 判据，**V1.2 这 7 页状态为“待用户按 R-17 裁定”，不得标 `ok`**（目前也未写入 `baseline/transcription/` 正本台账）。**（2027-01-02 追记：用户批准选项 A，已按 R-17 批准为已裁定归一后工作底本，见 ADR-0188 与独立裁定清单；原“尚未获用户批准”为 01-01 时点事实。）**
  4. **原始证据保全**：21 份 `raw/` 原件在 `state/` 原处未动，另逐字节复制保全至 `_sources/ocr/vol1_1929_dli/raw-redo-2026-12-30/`（防 `state/` 30 天保留期到期后被清理而丢失唯一未改盲读证据）；`raw/` 与 `rounds/` 全部 42 份当前 SHA-256 已冻结登记于 `results/2027-01-01-v12-raw-and-rounds-sha256.json`；逐行差异全表在 `results/2027-01-01-v12-redo-raw-vs-final-diff.json`。
* **T-1 正门漏洞修补（Rust）**：原 `write_cmd` 直接 `write_atomic` 覆写同名槽位并重算 `output_sha256`，使 T-1 自身也允许原地改写轮次。现加**写一次保护**（ADR-0186）：目标文件已存在时，内容逐字节相同则幂等返回 `written:false, unchanged:true` 不写盘；不同则返回 `ok:false` 与 `E_ROUNDS_OVERWRITE`、`written:false` 且原文件字节不动（重读须递增 `round` 号写新槽位）。单测 `write_gate_refuses_overwrite_and_keeps_idempotent_replay` 覆盖同字节幂等、改文字拒绝、改 `session_id` 拒绝、新 `round` 放行四分支。工具自洽哈希仍不能识别外部脚本绕过 `rounds write` 后重算哈希——故治理铁律重申：子代理原始输出只准经 `rounds write` 写一次入 `rounds/`，**裁定文字一律写入独立裁定文件／TEI `<app>` 层，严禁回写轮次 JSON**。
* **详证与清单**：`results/2027-01-01-t4-tail-and-raw-audit.md`、`results/2027-01-01-v12-redo-raw-vs-final-diff.json`、`results/2027-01-01-v12-raw-and-rounds-sha256.json`、`results/2027-01-01-t4-quarantine-manifest.json`；决策见 ADR-0186。

## 9 2027-01-02 用户裁定落实（ADR-0188／ADR-0189，D-25）

* **T-4 保留期不豁免**：16 个隔离脚本继续留于 `state/_quarantine/088-t4-2027-01-01/`（`.py.quarantined`），不即时物理删除；`md_rounds.py` 职能缺口由 `rounds markdown` 关闭。
* **新增 `thorndike rounds markdown`**（ADR-0189）：`--out` 落点 `<out>/<copy_id>/r<RR>/<scan:%04d>.md`、`--batch` 标签、`--check` 只读比对；同字节幂等不重写，缺失或漂移报 `E_ROUNDS_MD_DRIFT`；新增 2 项单测（`rounds` 单测 29→31）。实测：V1.1 33 份 `--check` 33/33 一致；V1.2 21 份生成入 `baseline/transcription/vol1/md-draft/en/_rounds/vol1_1929_dli/r01–r03/`，`--check` 21/21 一致、复跑 `written:0`；en 剖面 markdownlint 54 文件 0 issue；`rounds/` 与 `raw/` 42 件哈希未变。
* **`check md-draft` 并入聚合门禁（ADR-0191）**：新增只读检查，严格核对已建投影的 2 副本／54 记录（缺失 `E_MD_DRAFT_MISSING`、漂移 `E_MD_DRAFT_DRIFT`），试验副本与缺源显式警告跳过；`check repo` 11→12 项、`check all` 12→13 项。
* **V1.2 七页裁定批准**：用户按 R-17 批准选项 A，见 ADR-0188 与独立裁定清单 `results/001-lane-V1.2/2027-01-02-batch-a-user-adjudication.{json,md}`；`rounds/` 冻结不改。
