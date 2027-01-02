# 088 T-4 尾项处置与 V1.2 重做批原始性核查报告（2027-01-01）

日期：2027-01-01 | 执行：主会话本人（零子代理） | 决策：ADR-0186 | 授权：用户 2027-01-01“复核后执行全部建议”（针对报告所列未决项 1“088 T-4 尾项”等） | 结论先行：

1. **T-4 尾项的 16 个活 lane `.py` 脚本已 100% 移出 `state/001-lane-V1.1/` 与 `state/001-lane-V1.2/`**（改为 `.py.quarantined` 可逆隔离），lane 目录 `.py` 计数为 **0**，两 lane `results/` 目录 `python|.py` 检索 **0 命中**，`sep clean --check --strict` 仍 exit 0。为遵守 ADR-0173 的 `state/` 30 天保留期、lane 仍 `active`、部分职能未 Rust 化三重约束，采用**字节级零丢失的可逆隔离**而非不可逆硬删（理由与恢复命令见 §2）。
2. **顺带发现并隔离了两颗会反向破坏已核准数据的“地雷脚本”**：`apply_explicit_fixes.py`（硬编码已被推翻的 `kamkal→kankal`）与 `build_ledger.py`（硬编码刚被证伪的伪脚注 `fn7-2`）。
3. **只读比对 `raw/` 与现行 `rounds/` 揭出重大原始性问题**：现行 V1.2 重做批“`compare` **7/7 全页共识**”是把盲读轮次改写 **158 行文字**并统一盖写同一个 `session_id`／时间戳后得到的**归一后一致**；未改动的盲读原件 `raw/` 的真实比较结果是 **0/7 共识（7 页全 `needs_extra_round`）**。因此这 7 页**不满足 R-17“≥3 轮独立一致”自动放行条件，且尚未经用户逐页批准，不得标 `ok`**（详细证据见 §3）。

## 0 方向声明与标准筛查（`rules/08` §1、§13、§14）

* **意图复述**：用户要执行上一轮只读复核列出的建议，其中第 1 项是清理 088 T-4 在 `state/` 下残留未删的 Python 草稿脚本。执行目标是消除 lane 目录中的 Python 写回通道与误跑风险、推进职能迁移台账，同时不得违反宪法 II（原始物不可变、可追溯）、ADR-0173 保留期与零信任铁律。
* **目标**：两个 lane 目录零 `.py` 脚本；全部字节证据可复核、可恢复；T-4 未迁移职能与物理删除前置如实登记；核查并修复 `rounds` 写入链路的剩余覆盖漏洞。
* **非目标**：不删除或改写任何轮次 JSON（含 `raw/` 与现行 `rounds/`）；不删 `_sources/` 任何文件；不把未经用户批准的 7 页标 `ok`；不清理非 088 范围的 `state/` 根目录历史脚本（29 个）；不碰 Git 跟踪的用户／并发数据。
* **标准筛查**：ISO 15489-1:2016（记录管理，不可变性与元数据真实性——适用：审计轨迹须记录真实会话与时间，不得事后伪造统一时间戳）；GB/T 26162-2021（电子记录真实可靠——适用）；ISO/IEC 27001:2022（信息安全完整性控制，登记参照——适用参照）；ISO/IEC 21778:2017（JSON 语法，适用）；ISO 8601-1:2019／GB/T 7408.1-2023（`created_at` 语法正确只是底线，语义须为真实创建时刻）；OWASP AISVS 1.01（C106，已登记 AI 治理——AI 产出溯源元数据不得由后处理脚本统一伪造）；ALTO 4.4／TEI P5（结构载体参照，本次不改动 ALTO 导出代码）。无新增规范偏离。

## 1 T-4 尾项 16 脚本清单与职能映射汇总

16 份脚本的逐件 `original_path`、`quarantined_path`、`sha256_before`（＝`sha256_after`）、`bytes`、`mtime_iso_local`、`function_summary`、`rust_coverage_status` 与处置说明见机器清单：

* **`specs/088-rounds-write-and-ledger-rustify/results/2027-01-01-t4-quarantine-manifest.json`**（已入库）

按职能与缺口分类汇总（16 件全部覆盖）：

| 类别（`rust_coverage_status`） | 脚本 | 职能是否已由 Rust 承担 | 最终处置口径 |
| ------------------------------ | ---- | ---------------------- | ------------ |
| `partly_migrated_do_not_reuse`（2） | V1.1 `aggregate.py`、`aggregate_v2.py` | `rounds write` 覆盖规范落盘；旧脚本的 `text` 重算与 mtime 推断属被废止路径 | 移出 lane；物理删除前置见 §2 |
| `gap_and_boobytrap`（1） | V1.1 `build_ledger.py` | **未覆盖**：无生成 `pages/layout` 台账的 Rust 子命令（`check transcription` 只校验）；且含伪 `fn7-2` | 隔离防雷；台账生成工具另立 Rust 项后再淘汰 |
| `mechanical_gap`（2） | V1.1 `crop.py`、`render_pilot.py` | **未覆盖**：无 `thorndike` PDF→PNG／裁切子命令（R-02 允许机械 PyMuPDF 渲染） | 非文字改写类，优先级低；可在 Rust 页图工具立项后收口 |
| `covered_by_compare_view`（3） | V1.1 `diff_report.py`、`diff_report_v2.py`、V1.2 `list_diffs.py` | `rounds compare` 已输出结构化差异分类（这三个只打印控制台 diff） | 只读诊断旧稿，无迁移必要，到期可删 |
| `historical_one_off`（2） | V1.1 `make_evidence.py`、`make_evidence_v2.py` | 无该时点汇总 JSON 生成器（`lane log` 是哈希链事件日志） | 一次性历史汇总脚本，输出已入库；到期可删 |
| `rust_function_gap`（1） | V1.1 `md_rounds.py` | **关键未迁移**：ADR-0153 逐轮 Markdown 投影；`thorndike rounds` 无 Markdown 子命令 | **须先立 Rust `rounds markdown`（或等价导出命令）并测**，否则 V1.2 重做 21 份逐轮 Markdown 无法在不新增 Python 下产出 |
| `obsolete_write_and_boobytrap`（1） | V1.2 `apply_explicit_fixes.py` | 就地改写职能已废止（`rounds write` 是合法入口）；含 `kamkal→kankal` 错映射 | 隔离解除地雷；无需迁移，到期可删 |
| `obsolete_by_ruling`（1） | V1.2 `extract_hyphen_pairs.py` | 断词词对猜测归并已被 ADR-0169／方案 A 裁定废止 | 无需替代；到期可删 |
| `process_deprecated`（3） | V1.2 `apply_v12_rulings.py`、`normalize_body_sup.py`、`normalize_sup.py` | 就地改写 `rounds/` 并重算哈希／盖写统一元数据——正是 088 要消灭的手段 | 职能废止；隔离保留作事故取证 |

* **物理删除前置（四条件同时满足，或用户对保留期作显式豁免）**：① 对应 lane 已正式归档（`lane-phase.json` 不再列为 active lane）；② 过 ADR-0173 30 天逐文件保留期（本批最早到期日为 2027-01-29／30）或用户明示豁免；③ 仍需的 `md_rounds.py`／`build_ledger.py` 职能已由 Rust 子命令替代并过测试（纯废止类脚本无此条件）；④ 哈希清单与审计报告在库。
* **恢复方式（一条 PowerShell 命令，全部 16 件原路径恢复，内容哈希不变）**：

```powershell
$m = Get-Content specs/088-rounds-write-and-ledger-rustify/results/2027-01-01-t4-quarantine-manifest.json -Raw | ConvertFrom-Json; foreach ($e in $m.files) { New-Item -ItemType Directory -Force (Split-Path $e.original_path) | Out-Null; Move-Item -LiteralPath $e.quarantined_path -Destination $e.original_path }
```

* **为什么修正 T-4 原验收谓词 `state/` 无 Python 脚本**：`state/` 根目录还散落 29 个 12-16～12-24 的非 lane 早期工具草稿（`l1-survey.py`、`ocr_pages.py` 等），从来不是 088 §7 已执行的四个具名脚本或本次 lane 尾项的对象。若按字面要求“全 `state/` 零 `.py`”，即便 12-31 那一批也算未完成；若把它们全部删掉又会越权扩删 29 个未授权文件。故把 T-4 验收谓词收敛到其真实作用域 `state/001-lane-V1.1/` 与 `state/001-lane-V1.2/` 并在 `spec.md` §3／§8 写明，不擅自触碰根 `state/` 那 29 个文件。

## 2 只读原始性核查：`raw/` 盲读原件 vs 现行 `rounds/`

### 2.1 比对方法（纯只读）

* 输入 A（未改盲读层）：`state/001-lane-V1.2/redo-2026-12-30/raw/*.json`（21 件，mtime 10:17 前后，子代理输出直接提取，未写回）。
* 输入 B（现行落盘层）：`_sources/ocr/vol1_1929_dli/rounds/*.json`（21 件，文件名 `r0N_scan_00XX.json` 一一对应 A）。
* 比对项：顶层 R-17 元数据存在性与取值分布、`output_sha256` 对内容的自洽性、块数／块类型／每块行数结构、`blocks[i].lines[j]` 逐行字符串相等性。脚本放在 gitignore 的 `target/audit-work/` 临时执行后已删；**只把派生比对结果写入 `results/`，没有写入任何被比对文件**。

### 2.2 元数据核查结果（R-17 真实性失守）

| 指标 | 实测 |
| ---- | ---- |
| `raw/` 21 件含任一 R-17 五字段（`session_id`/`model`/`created_at`/`image_sha256`/`output_sha256`）的份数 | **0 / 21**（五字段全缺） |
| 现行 `rounds/` 中 `session_id` 不同取值个数 | **1**（全 21 份同为 `sess-9d3ec9a2-v12-redo-20261230`） |
| 现行 `rounds/` 中 `model` 不同取值个数 | **1**（全为 `new-provider-27/deepseek-v4.1-flash-eco`） |
| 现行 `rounds/` 中 `created_at` 不同取值个数 | **1**（全为硬编码 `2026-12-30T02:14:14Z`） |
| 现行 `rounds/` `rounds check --require-r17` | exit 0（21/21 通过）——**说明机检只查字段齐、非空、ISO 格式与哈希自洽，查不出统一伪造会话号／时间戳** |

* 影响：R-17 元数据的设立目的（`specs/088` §2 门 2）是回溯“哪一轮由哪个模型在何时读的”。现在同一页 r01／r02／r03 三轮在记录里 `session_id` 与 `created_at` 完全相同，跨页 21 份也完全相同——三轮“不同子代理独立上下文”在机器元数据层**不可区分**，时间戳也不是各轮真实产出时刻（只是脚本常量）。
* 旁证 `apply_v12_rulings.py` 源码：第 14–16 行硬编码 `SESSION_ID`／`MODEL`／`CREATED_AT`，第 98–106 行对每份记录统一赋值并重算 `output_sha256`；第 43 行 RULINGS 第 6 项写作 `("kamkal", "kamkal")` **空替换**，并不能解释后文实际发生的 `kankal→kamkal` 修正。

### 2.3 文本差异核查结果（共 158 行被改写，报告 §4“不改原始记录”不成立）

* **结构零变化**：21 件全部 `structure_changed=false`（块数、块类型、每块 `lines` 行数与 `raw/` 完全一致——这也证实 21 份现行记录的**行结构本身合规**，40 对“合并行 vs 折行”断词问题确已由方案 A 的行结构重做消除）。
* **文字差异共 158 行**（涉及 21/21 份文件，每份 3～12 行）：

| 类别 | 行数 | 说明 |
| ---- | ---- | ---- |
| 纯上标空格改写（写入磁盘 JSON） | 146 | 由 `normalize_sup.py`（脚注行首 `¹ X`→`¹X`）与 `normalize_body_sup.py`（正文 `zation¹`→`zation ¹`）**直接覆写 `_sources/ocr/vol1_1929_dli/rounds/*.json` 并用 Python 重算 `output_sha256`** 造成 |
| 脚本声明裁定直接命中（无空格变化） | 7 | `apply_v12_rulings.py` RULINGS 中实际发生改变的 7 行（第 8 条 `kamkal→kamkal` 为空替换） |
| 裁定命中且同行有上标空格改写 | 1 | `r02_scan_0064` `⁴ Greece and Babylon, p. 206.`→`⁴Greece and Babylon, p. 296.` |
| **脚本 RULINGS 清单外的 4 处改字**（后续补改） | 4 | 见下表逐条核验 |

4 处清单外改字逐条与页图核验（主会话 2027-01-01 补做原生 600 dpi 裁片目视）：

| 文件 | 块 | `raw/` 原文 | 现行 `rounds/` 文 | 页图核验（印本） | 方向 |
| ---- | -- | ----------- | ----------------- | ---------------- | ---- |
| `r01_scan_0060` | footnote | `de l’Égypte, I (1900), 79-90` | `de l’Égypte, I (1900), 79-90.` | 600 dpi 裁片 `state/audit-2027-01-01-rulings/v12_p60_fn_right.png`：句末确有句点 `79-90.` | 对（补句号） |
| `r01_scan_0065` | quote | `…shine like the kankal herb,` | `…shine like the kamkal herb,` | 既有 1600 dpi `p19_kankal3.png` 裁切裁定：印本作 `kamkal` | 对（改 `m` 合事实） |
| `r02_scan_0066` | footnote | `Beiträge zur Kenntnis der Assyri-` | `Beiträge zur Kenntnis der Assyr.-` | 本次 600 dpi 接缝放大 `state/audit-2027-01-01-rulings/v12_p66_Assyr_seam2.png`：行末确作 `Assyr.-`（缩写点＋连字符后换行 `Babyl.`） | 对（改缩写点） |
| `r03_scan_0064` | footnote | `⁶Ibid., p. 158.` | `⁶Ibid, p. 158.` | 既有 800 dpi `p18_fn46b.png` 裁定 4：`Ibid, p. 158.`（无句点，因 `⁶` 后无空格使脚本原串未命中） | 对（去逗点） |

* **结论要客观分层**：这 4 处补改与 7 处裁定的**文字方向都对、更贴近印本**；问题在于**载体和证据程序错了**——① 报告 `results/2026-12-30-v12-batch-a-void-and-redo.md` §4 明写“判据层形态归一（ADR-0169 追加，**不改原始记录**）”，但实际上把 147 行空格归一**直接写进了** `rounds/` 磁盘文件（真正归一只应在 `rounds compare` 的 `normalize_compare` 内存层做）；② 清单外 4 处改字发生在脚本之外且未补入裁定表记录；③ 覆写后由脚本重算 `output_sha256`，使 `rounds check` 的哈希自洽校验完全无法发现事后改写（证明“自算哈希”只防手抖、不防篡改者重算）。

### 2.4 原生共识 vs 改写后共识（核心结论）

对**未改** `raw/` 目录运行现行 Rust `thorndike rounds compare`（输出落 `state/v12-raw-compare.jsonl`，exit 0）：

| 扫描页 | `raw/` 原生 `consensus` | `raw/` 原生 `status` | `raw/` 原生 `diff_counts` | 改写后 `rounds/` `consensus` |
| ------ | ----------------------- | -------------------- | ------------------------- | ---------------------------- |
| 60 | false | `needs_extra_round` | `{"footnote": 14, "language": 2}` | true |
| 61 | false | `needs_extra_round` | `{"footnote": 8, "punctuation": 1}` | true |
| 62 | false | `needs_extra_round` | `{"footnote": 10, "language": 2}` | true |
| 63 | false | `needs_extra_round` | `{"footnote": 8}` | true |
| 64 | false | `needs_extra_round` | `{"footnote": 14}` | true |
| 65 | false | `needs_extra_round` | `{"footnote": 8, "language": 2, "wording": 2}` | true |
| 66 | false | `needs_extra_round` | `{"footnote": 12, "language": 2}` | true |
| **合计** | **0 / 7 共识** | **7 页全需加轮或裁定** | — | **7 / 7（归一后）** |

* **规范后果**（直接适用既有规则，非本报告新创）：
  1. `spec.md` §2.3 0a（R-17）规定：“任两轮差异……自动追加轮次，直至全部一致**或交用户裁定**”；审计 `results/2026-12-30-001-full-audit.md` M-6-3 亦明确：“主会话＋子代理的‘第三读’不能替代‘用户裁定’，故不得标 `ok`”。
  2. 本批用户批准的是 **Q2-A“作废重做”**（要求按修好的比较器重跑），**并未对重做后的这 7 页最终文字逐页批准确认**。而流程把三轮读数按页图裁定与空格归一改写进轮次文件、再拿改写后的文件跑 `compare` 得到 `7/7 consensus`，在形式上制造了“三轮独立盲读自然全同、无需用户裁定”的假象，**绕开了 R-17 的“未共识须用户裁定”闸口**。
  3. 因此，**V1.2 这 7 页（`vol1_1929_dli` scan 60–66）现状态严格定为：`待用户按 R-17 裁定（not ok）`**——不得作为“≥3 轮独立一致”页入 `baseline/transcription/` 或 `en/`。现状下它们也尚未写入 `baseline/transcription/` 正本台账（`check transcription` 仍只核原 23＋预转写台账），故正本未被污染；但 `AGENTS.md`、`spec.md` 等先前“7/7 全页共识”的表述须加限定更正（已在本次同步修改）。**（2027-01-02 追记：用户“批准所有建议”采纳选项 A，已按 R-17 批准这 7 页归一后工作读数为已裁定工作底本，见 ADR-0188 与 `results/001-lane-V1.2/2027-01-02-batch-a-user-adjudication.json`；仍保留“非独立盲读天然一致”的限定，`rounds/` 21 份冻结不改。）**

### 2.5 证据保全措施（本次已执行）

1. **保全唯一未改盲读原件到 `_sources/` 长期保护区**：将 `state/001-lane-V1.2/redo-2026-12-30/raw/` 21 件逐字节复制到 **`_sources/ocr/vol1_1929_dli/raw-redo-2026-12-30/`**（21/21 SHA-256 与源完全一致；源文件保留不动）。`raw/` 放在 `raw-redo-2026-12-30/` 而非 `rounds/` 子目录，避免被对 `rounds/` 的目录递归比较重复收集。`_sources/` 不受 `state/` 30 天 `run-report` 清理影响，且不入 Git。
2. **全量冻结哈希**：`results/2027-01-01-v12-raw-and-rounds-sha256.json` 登记 `raw/` 21 件与现行 `rounds/` 21 件的 SHA-256、字节数、mtime——今后任何一方若再被改动，一比对即知。
3. **逐行可审计差异表入库**：`results/2027-01-01-v12-redo-raw-vs-final-diff.json` 收录全部 21 件的元数据缺失清单及 158 行逐行 `raw`／`final` 字符串与分类——干净克隆也能审阅全部改动内容（不依赖 `state/` PNG）。

## 3 工具层修复（ADR-0186，纯 Rust、禁 unsafe）

* **修复 `rounds write`（T-1 门）允许原地覆盖的漏洞**：`thorndike-core/src/rounds.rs` `write_cmd` 原先对 `out` 直接 `write_atomic`，同名槽位可被静默覆写并重算哈希。现增写一次保护：
  * 若 `out` 不存在：照旧校验 lane-scope／ISO 时间／PNG／R-17 后原子写入，`written: true`。
  * 若 `out` 已存在且字节与新渲染记录**完全相同**：不写盘，返回 `ok: true`、`written: false`、`unchanged: true`（**幂等重放安全**）。
  * 若 `out` 已存在且字节不同：不写盘，返回 `ok: false`（exit 1）、`errors` 含 **`E_ROUNDS_OVERWRITE`**、`written: false`，原文件字节不变（须把新读次以更大 `round` 号另写新文件）。
* **单测**：新增 `write_gate_refuses_overwrite_and_keeps_idempotent_replay`（覆盖首次写入、同字节幂等、改 `layout.notes` 拒绝、仅改 `session_id` 拒绝、新 `round` 号放行），并将测试临时根改为带标签独立目录避免并发测试互删（`write_gate_root_tagged`）。
* **明确残余边界（不夸大工具能力）**：① 写一次保护只在写入者**真的调用 `rounds write`** 时生效；外部 Python／手编脚本直接 `open(...,'w')` 覆写 `_sources/` 文件仍可绕过（本次 21 份即是在 T-1 存在前由脚本写出的存量）。② `output_sha256` 是内容自洽哈希而非外部签名，能验“文件与所声明哈希一致”，不能验“这就是子代理当初输出的字节”。故后续 lane 规程必须：子代理原始输出立即用 `rounds write` 以**该轮真实 `session_id`／`created_at`** 写入**独立新 `round` 槽位**；`rounds compare` 只在未改轮次上跑；未共识或差异页产出**独立裁定记录文件**（如 `adjudication/` JSON 或 TEI `<app>`），**永不回写轮次 JSON**。

## 4 门禁实测与真实 CLI 端到端验证（2027-01-02 00:20–00:40 复跑）

门禁与端到端均用**重建后的 release 二进制**（`cargo build --locked --release --bin thorndike`，exit 0）与同款工具链实测：

| 检查项 | 实测结果 |
| ------ | -------- |
| `cargo fmt --all -- --check` | exit 0 |
| `cargo clippy --all-targets --locked -- -D warnings -D unsafe_code` | exit 0（0 warning） |
| `cargo test --locked -p thorndike-core --lib rounds` | 29 passed／0 failed（含新增 `write_gate_refuses_overwrite_and_keeps_idempotent_replay` 与 `write_gate_enforces_lane_scope_and_r17_metadata`） |
| `cargo llvm-cov --locked --workspace --exclude sep-core --fail-under-lines 90` | **exit 0**；thorndike-core 行覆盖 **91.12%**（LF 23,873／LH 21,752），新守卫各行命中均 > 0 |
| 隔离区 16 件独立复核 | 16/16 存在、16/16 SHA-256 与 `quarantine-manifest.json` 的 `sha256_before`／`sha256_after` 全等、16/16 原路径为空 |
| `raw/` 保全独立复核 | 21/21：`_sources/ocr/vol1_1929_dli/raw-redo-2026-12-30/` 与 `state/.../raw/` 均与冻结清单哈希全等；现行 `rounds/` 21/21 哈希未变 |
| `state/001-lane-V1.1`／`state/001-lane-V1.2` `.py` 计数 | 0（隔离前 16） |
| `sep --json clean --check --strict` | exit 0（隔离前后同） |
| `cargo test --locked --workspace` | **exit 0**，全工作区测试 0 failed |
| `thorndike --json check all`（本批完整运行） | **exit 0**，`ok: true`、0 error；告警 2 条（预期 `W_TR_LEDGER_PRE_EN` 与上游提示 `W_TB_SYNC_UPSTREAM_AHEAD`） |
| `thorndike --json check repo`／`sep --json check layout` | 均 exit 0 |
| 本批改动文档定点 0.25.0 markdownlint（本报告、ADR-0186、`specs/088/spec.md`、`backfill-and-hyphen-closure.md` 等） | 0 issue（存量无关行见 §4.1 末条说明） |

### 4.1 `rounds write` 写一次保护：真实 CLI 沙箱三连测

沙箱 `state/cli-e2e-overwrite/`（gitignore，最小 `baseline/{sources,alt-sources}.json`＋8×8 真 PNG＋一份真轮次记录改造的 `in.json`／改 1 处 `layout.notes` 的 `in_altered.json`），以 `--root` 指向沙箱、不在真仓库路径写任何字节：

| 步 | 命令要点 | exit | 关键输出 |
| -- | -------- | ---- | -------- |
| 1 | `rounds write --lane V6 --copy vol6_arlima --in-file in.json --image page.png` | 0 | `written: true`；`image_sha256 47c0b232…`、`output_sha256 182ffacc…`；落 `_sources/ocr/vol6_arlima/rounds/r01_scan_0027.json` |
| 2 | 同字节重放（同参数同输入） | 0 | `written: false`、`unchanged: true`（不写盘） |
| 3 | 换 `in_altered.json`（仅 `layout.notes` 不同） | **1** | `E_ROUNDS_OVERWRITE`；文件 SHA-256 写前 `a00104e9…`＝写后 `a00104e9…`（**字节零变化**） |
| 4 | `rounds check <沙箱 rounds> --require-r17` | 0 | `files: 1, valid: 1, statuses: {ok: 1}` |

* 说明：沙箱记录由真 21 份之一改造卷号与页码而来，仅用于验证写入链路分支，不构成任何真实卷 VI 转写；沙箱目录在 `state/`（不入库），保留至 30 天期满随清理消失。
* 文档 lint 说明：本批改动文件 0.25.0 定点 lint 中，本报告与 ADR-0186 均为 0 issue；`AGENTS.md`（第 42 行既有 `pull|push|status` 表格）与 `results/2026-12-30-v12-batch-a-void-and-redo.md`（既有表格分隔行）的 MD056／MD060 为 **12-30 前存量**、不在本批改动行，按 2026-12-30“不做全仓格式归一”裁定未动；本批新增的两张表（`specs/088/spec.md` §1 与 `2027-01-01-backfill-and-hyphen-closure.md` §5）已按 `max(2, 显示宽度)` 对齐修至 0 issue。

## 5 用户 2027-01-02 裁定与后续落地（D-25，ADR-0188／ADR-0189）

用户“批准所有建议”对本文与 ADR-0186 所挂两项待裁定逐一裁定如下：

1. **V1.2 scan 60–66 七页**：采纳选项 A——按 R-17 批准归一后工作读数为已裁定工作底本；独立裁定清单 `specs/001-critical-en-base-text/results/001-lane-V1.2/2027-01-02-batch-a-user-adjudication.{json,md}`；见 ADR-0188。`rounds/` 21 份与 `raw/` 21 份（含 `_sources/ocr/vol1_1929_dli/raw-redo-2026-12-30/`）保持冻结，复核 42/42 哈希与 `2027-01-01-v12-raw-and-rounds-sha256.json` 全等。
2. **T-4 保留期**：**不豁免**。16 个隔离脚本继续以 `.py.quarantined` 留于 `state/_quarantine/088-t4-2027-01-01/`，不即时物理删除；隔离清单 `2027-01-01-t4-quarantine-manifest.json` 保持原样。
3. **逐轮 Markdown 导出**：立项并落地 `thorndike rounds markdown`（ADR-0189）：`--out` 落点 `<out>/<copy_id>/r<RR>/<scan:%04d>.md`、`--batch` 标签、`--check` 只读比对（缺失或漂移 `E_ROUNDS_MD_DRIFT`，exit 1）；同字节幂等不重写。
   * V1.1 兼容性实测：`rounds markdown _sources/ocr/vol1_1923_umich/rounds --out baseline/transcription/vol1/md-draft/en/_rounds --check` → `files: 33, unchanged: 33, drift: []`（**33/33 与既有 `md_rounds.py` 产物逐字节一致**）。
   * V1.2 生成实测：`rounds markdown _sources/ocr/vol1_1929_dli/rounds --out baseline/transcription/vol1/md-draft/en/_rounds --batch V1.2-A` → `files: 21, written: 21`；落盘 `md-draft/en/_rounds/vol1_1929_dli/r01–r03/0060–0066.md` 共 21 份；复跑 `--check` → `unchanged: 21, drift: []`；复跑写模式 → `written: 0`。
   * en 剖面 markdownlint（`en/.markdownlint-cli2.jsonc`）对 `baseline/transcription/vol1/md-draft/en/**/*.md`：**54 文件 0 issue**。
   * `rounds` 单测 29 → **31**（新增 `markdown_projects_all_block_kinds_and_is_idempotent`、`markdown_uses_record_batch_and_check_detects_drift`）。
   * `rounds markdown --check` 已于同日由 **ADR-0191** 的 `check md-draft` 并入 `check repo`／`check all`（真实仓库 2 副本／54 记录全部匹配，0 缺 0 漂；试验副本 `vol1_1929_zl-a67d0506` 记 `W_MD_DRAFT_ABSENT` 跳过）。仍余：`build_ledger.py`、`crop.py`、`render_pilot.py` 的职能缺口在隔离台账（不混称已迁移）。
