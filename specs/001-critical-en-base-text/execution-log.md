# 001 执行记录（`execution-log.md`）

* 规格：`specs/001-critical-en-base-text`；正本：`ren-wu-shu-001.md`
* 记录规则：只追加；每次记录日期、动作、输出、证据与未决项。
* **分卷说明（2027-01-02，ADR-0190）**：本文件因 `check doc-size` 100 KB 单体上限按年分卷——2026-12-17 至 2026-12-31 条目原样移入 `execution-log-2026.md`（取原文件前 90,012 字节并去末尾跨卷分隔空行 1 字节＝90,011 字节，SHA-256 `2d93c1764509427ef263328358b1e4333f3f9d6a18f14b6633ce2eac9889f68e`；原前段 90,012 字节 SHA-256 `eddd4975bf0007fd8c427e441606b45374cf664d977add19ef641a3f54322e40`）；本卷自 2027-01-01 起只追加（余部 14471 字节，SHA-256 `bae763f82f97a5c5f3964574784b35d234ca0c73b34b3a71606387c304069025`；分卷前全文件 104483 字节，SHA-256 `abcbda272e43ce88567d4bca9c3e4a4078b8079ce09eae612a3079406bce0f27`）。引用“`execution-log.md` 2026-… 条”者请查 `execution-log-2026.md` 同日期条。

## 2027-01-01（已批裁定勘误清单 7 条核准落地：R-01～R-07）

* **用户授权**：2026-12-30 Q3“B 的轻量版”既有授权＋2027-01-01“复核后执行全部建议”。主会话单干（零子代理），只用 PyMuPDF `get_pixmap` 从 `_sources/clean/`（无文字层活动正本）渲染页图裁片＋最近邻像素放大，由主会话 ViewImage 目视读字，未读文本层、未跑 OCR／本地模型。
* **核准结论与落地**：① R-01：`fn7-2` 系 r05／r06 幻觉拆注误导第三读的共同误读（印本仅 `¹` 一条、第二段无序号），删 `_sources/ocr/vol1_1923_umich/layout.jsonl` 的 `fn7-2` 并更正第三读 `.md`/`.json`（保留 `original_ruling`），`en/` 与 `baseline/transcription/vol1/` 原本即单 `fn7-1` 不改；② R-02：`² Budge, pp. xi, 170-1.`（短横 `-`）读法成立、原书自带 `¹`–`⁷` 非人为顺延、`en/` 原本不缺注；连带核准 `Holmes`（非 `Holmès`）、`Material,`（非句点）及 `1914.`（1923 句点）vs `1914,`（1929 逗号）真实异文，按 D-16 改 `en/` 为 `1914, 34 pp.`（`E-1008`）；③ R-03：`Chaldean` 成立不改；④ R-04：p.7 `Ægypten`／`Ægypter`、p.10 `Ægypter`（均 `Æ` U+00C6）及连带 p.9 `Altægyptischen`、p.11 `ægypt.`／`Palæopathology`（均 `æ` U+00E6）两印同读，`en/` 精确改 6 词形（`E-1002`–`E-1007`），对照 `formulae` 确为分写 `ae` 不改，原清单“p.71”坐标笔误澄清为 p.7；⑤ R-05：两本 1941 印本均作 `The Aristotelians:`，`en/` 卷六补 `s`（`E-6001`）；⑥ R-06：600 dpi 确认 `E. B. Havell` 与短横 `-`（非 en dash），改本地 `preview_v1.md`／`preview_v8.md` 共 4 处 `–`→`-` 并补记 `2026-12-18-trial-stones.md`；⑦ R-07：两印均 `pp. 29-51.`，原裁定成立，澄清唯一位置为 p.7（scan 53）非 p.10。
* **分片与生成物**：`errata-vol01` +7、`errata-vol06` 首条 +1（36→44），`errata.jsonl`／`errata.md` 由 `thorndike errata render --merge` 装配未手改。
* **不可改写边界**：r04–r06 原始轮次 JSON、`md-draft` 轮次稿、`zh/`、TBX、`copy-registry.json` 均未改。复跑发现 088 T-2 对 V1.1 12-29 旧批 33 件轮次追溯报 `E_ROUNDS_META`（仅含 3/5 R-17 字段）及 r04 `scan_0056` 自带 `E_ROUNDS_FN_SPLIT`（6 块 vs `layout.footnotes` 7 键），属存量历史批次与 T-2 判据衔接问题，已登记于 `results/2027-01-01-approved-rulings-verification.md` §3.2 待后续裁定，未擅自改写原件或放宽判据。
* **门禁**：`check all` exit 0（0 error，预期 `W_TR_LEDGER_PRE_EN` 与上游超前提示 `W_TB_SYNC_UPSTREAM_AHEAD` 两条非阻断告警）；`errata` 四连检全 0；`en` 0.25.0 硬门 lint 346 文件 0 issue；本批 6 份改动文档定点 0.25.0 lint 0 issue；25 件裁片哈希与入库清单 `results/2027-01-01-approved-rulings-crops.json` 100% 一致。
* **并发纪律**：工作期间有并发会话改动 `rules/reference/translation-methodology/**`（含新增未跟踪文件），一律不读改、不暂存、不提交；本批只显式暂存本批文件。证据：`results/2027-01-01-approved-rulings-verification.md`、`results/2027-01-01-approved-rulings-crops.json`、更新后的 `results/2026-12-30-approved-rulings-errata-list.md`。

## 2027-01-01（执行补遗：J1–J3 回填完成、L 组与断词 40 对口径收口；不升 rev 号）

* **J1–J3 回填**：按 ADR-0170 条 4 与 `results/2026-12-30-j1-j3-status-and-fb2-fix.md` 条件（修复提交已入库并推送 `origin/main` 后，在后续提交回填完成）。2027-01-01 实测 `fb2 render --check` exit 0（`matches: true`、`files: 26`、`paragraphs: 1372`、0 error），`fb2` 已在 `check all`／`repo` 门内。故将 J1、J2、J3 三节点由“部分完成”回填“完成”，节点总数 72 不变、已完成 **20 → 23**（原 20＝A1–A6＋G1、G3＋B0＋C0＋H1–H6＋I1＋K1–K3）。同步 `spec.md`／`plan.md`／`tasks.md`／`ren-wu-shu-001.md`／`AGENTS.md`／`specs/README.md`／`CHANGELOG.md`；rev 保持 14，记“2027-01-01 执行补遗”。
* **L1／L2–L4 不伪标完成**：L1 验收缺 ≥4 页真实页 ≥3 轮试金石（现仅合成夹具＋卷四 p.261 单页 `pending` 台账），维持“重开”；L2–L4 按 D-24 恢复随 B／E／F 执行，B／E／F 远未闭合，维持“待执行（随 B／E／F）”。用户提示第 4 条把 ADR-0170 专属于 J1–J3 的“复绿回填”扩及 L2–L4 属口径混淆，已书面说明不执行虚假勾选。清理 `AGENTS.md`、`specs/README.md`、`tasks.md` B1–B8 行中残留 D-20“L1 已收口／L2–L4 无对象”，给两份 12-24 L1 报告加撤销横幅，给两 lane `kickoff.md`／`transcription-plan.md`／`001-lane-INDEX.md` 加 D-24 追记并**废止“正常页预填 `content_status="not_applicable"`”指令**（消除 R-20 静默漏表风险）。顺带核实 `AGENTS.md` 旧“仍后置”列表中的 `--dry-run` 与 `content.rs` 非测试区 unwrap 已在 ADR-0175 落地，一并更正。
* **待用户裁定 1 项（本批不改 R-26）**：L1 lane 放行门在 R-26／`tasks.md`（“K2＋L1 双门／未过 L1 不得开 lane”）与 `plan.md` §1 表 1.9 行／§2.7／§9.3／§10.6 及 `spec.md` §1.4（“K2 全绿即开 lane、L1 随 lane 补做”）之间自相矛盾。已整理 A／B 两方案写入 `results/2027-01-01-backfill-and-hyphen-closure.md` §3 提请用户裁定。
* **断词 40 对销案**：核实 40 对全部来自已按 Q2-A 作废的旧批，用户 12-30 已裁方案 A（重做行结构）并完成重做；现行 21 份重做记录各页三轮 `body` `lines` 行数序列逐一相等，`rounds check --require-r17` exit 0，`compare` 7/7 `consensus` 且 `diff_counts` 全 `{}`。ADR-0169 追加销案补记（`normalize_compare` 不合并无空白连字符的保护逻辑不变），用 `thorndike rounds compare` 确定性重生成 git 跟踪的旧 `md-draft/en/_rounds/vol1_1929_dli/rounds-compare.jsonl`（消除 12-29 旧假差异输出），并给已作废的 `results/001-lane-V1.2/2026-12-29-batch-a-third-read.md` 加作废横幅。逐轮 Markdown 未入 `md-draft` 属 `rounds` 无 Markdown 导出子命令的职能缺口，如实列入 088 T-4 台账，不混称完成。
* **门禁**：`check all` 完整复跑 exit 0（0 error）；`check repo`／`check doc-size`／`sep check layout` 均 exit 0；新建收口报告定点 0.25.0 markdownlint 0 issue；`zh/` diff 为空。证据：`results/2027-01-01-backfill-and-hyphen-closure.md`、ADR-0169 销案补记。

## 2027-01-01（088 T-4 尾项可逆隔离、T-1 写一次保护与 V1.2 重做批原始性核查更正：ADR-0186）

* **起因**：承接用户“复核后执行全部建议”第 1 项（T-4 尾项 16 个 `state/` lane 本地 Python 脚本）。主会话先只读审读全部 16 脚本源码，再执行处置。
* **两颗地雷脚本查明**：`apply_explicit_fixes.py` 硬编码 `(65, "kamkal", "kankal")`（与 1600 dpi 证实的 `kamkal` 相反，误跑会改坏正确文本）；`build_ledger.py` 第 44 行硬编码伪脚注 `fn7-2`（误跑会复活 R-01 刚删掉的伪脚注）。另有 `normalize_sup.py`／`normalize_body_sup.py` 代码直接覆写 `_sources/ocr/.../rounds/*.json` 并用 Python 重算 `output_sha256`。
* **未直接硬删的理由与可逆隔离**：ADR-0173 决策 6 规定 `state/` 30 天保留期内文件不动（16 件均为 12-29／30 生成，仅 2–3 天），`lane-phase.json` 仍 `phase=active`（V1.1／V1.2 未归档），且 `md_rounds.py`（逐轮 Markdown 投影）等职能未 Rust 化。故用同卷 `os.rename` 将 16 件原子移入 `state/_quarantine/088-t4-2027-01-01/<原相对路径>.py.quarantined`，16/16 移动前后 SHA-256 完全相同、字节数与 mtime 保留；两 lane 目录 `.py` 由 16 → **0**，两 lane `results/` 目录 `python|.py` 检索均为 **0**。`sep clean --check --strict` 前后均 exit 0。T-4 验收谓词由字面全 `state/` 收敛到两个目标 lane 目录（根 `state/` 29 个非 088 早期 `.py` 未触碰）。物理删除四前置与恢复 PowerShell 命令入 `specs/088-rounds-write-and-ledger-rustify/results/2027-01-01-t4-quarantine-manifest.json`。
* **V1.2 重做批原始性核查（只读，未改轮次）**：对 `raw/`（21 份子代理盲读原始输出）与现行 `rounds/`（21 份）逐行比对：① `raw/` 21/21 全缺 R-17 五字段，现行 `rounds/` 的 `session_id`（全批 1 个值）、`model`（1 个）、`created_at`（全为常量 `2026-12-30T02:14:14Z`）均由 `apply_v12_rulings.py` 硬编码统一盖写，三轮独立会话在元数据上不可区分；② 共 **158 行**文字差异（结构／行数未变）：裁定 7 行＋裁定加空格 1 行＋上标空格直接写盘 146 行＋清单外补改 4 行（`79-90.`、`kamkal`、`Assyr.-`、`Ibid,`；主会话补做 600 dpi 页图核证 `79-90.` 与 `Assyr.-` 亦合印本，四处方向均对），与重做报告 §4“不改原始记录”矛盾；③ 未改 `raw/` 跑现行 `rounds compare` 得 **0/7 共识（7 页全 `needs_extra_round`）**，改写后 `rounds/` 才 7/7——现行“7/7”属裁定归一后一致，非 R-17 独立盲读原生共识。依既有 R-17（`spec.md` §2.3 0a）与 `2026-12-30-001-full-audit.md` M-6-3，将 V1.2 `vol1_1929_dli` scan 60–66 这 7 页恢复为**“待用户按 R-17 裁定”，不得标 `ok`**（本批同时补正 `AGENTS.md`、ADR-0169 补记、001 补遗报告、12-30 重做报告 §8 更正节中先前未加限定的 7/7 表述；`baseline/transcription/` 正本原未含这 7 页，未被污染）。40 对合并行断词在**行结构层面**确已由方案 A 重做消除（行数未变且三轮一致），断词行结构销案维持。
* **原始证据保全与哈希冻结**：`raw/` 21 份在 `state/` 原处保留不动，另逐字节复制至 `_sources/ocr/vol1_1929_dli/raw-redo-2026-12-30/`（防 `state/` 30 天清理，21/21 哈希一致）；42 份当前 SHA-256 冻结于 `specs/088-rounds-write-and-ledger-rustify/results/2027-01-01-v12-raw-and-rounds-sha256.json`，158 行逐行全表于 `results/2027-01-01-v12-redo-raw-vs-final-diff.json`。
* **工具层硬修（ADR-0186，纯 Rust）**：`thorndike-core/src/rounds.rs` `write_cmd` 增写一次保护——目标已存在且同字节则幂等返回 `written:false, unchanged:true` 不写盘；异字节返回 `ok:false`（exit 1）＋`E_ROUNDS_OVERWRITE`、`written:false`，原字节不动（须递增 `round` 号）。新增单测 `write_gate_refuses_overwrite_and_keeps_idempotent_replay` 与带标签临时根助手；`thorndike-core/README.md` 同步。
* **门禁实测**：`rounds` 模块单测 **29 passed / 0 failed**；`cargo clippy --all-targets --locked -- -D warnings -D unsafe_code` 通过；`cargo fmt --all -- --check` 通过；CI 同款 `cargo llvm-cov --locked --workspace --exclude sep-core --ignore-filename-regex 'sep-core' ... --fail-under-lines 90` **exit 0**（全测试通过，行覆盖 **91.12%**，LF 23,873／LH 21,752，新守卫逻辑行命中 >0）；`sep clean --check --strict` exit 0。`cargo test --locked --workspace` **exit 0**（全工作区 0 failed）；`check all` **exit 0**（0 error；告警仅 `W_TR_LEDGER_PRE_EN` 与 `W_TB_SYNC_UPSTREAM_AHEAD`）；`check repo`／`sep check layout`／`sep clean --check --strict` 均 exit 0；`rounds write` 写一次保护在 `state/cli-e2e-overwrite/` 沙箱以重建 release 二进制三连测通过（首写 `written:true` exit 0；同字节重放 `unchanged:true` exit 0；改 1 字段 `E_ROUNDS_OVERWRITE` exit 1 且文件哈希写前写后同）；本批新增文档定点 0.25.0 markdownlint 0 issue；`zh/` 无改动。
* **待用户裁定**：① V1.2 7 页是否按 R-17 批准归一后工作读数（A 批准并留 `raw/` 见证＋独立裁定清单；B 不批准、按 `rounds write` 新 `round` 号重跑再裁）；② 是否豁免 T-4 纯废止类隔离脚本的 30 天物理删除保留期（默认不豁免），及是否立项 Rust 逐轮 Markdown 导出命令。

## 2027-01-02 用户“批准所有建议”落实（D-25；ADR-0187～0189；rev 15）

* **授权**：用户 2027-01-02“批准所有建议”——采纳 L1 放行门建议 A、V1.2 七页选项 A、T-4 保留期不豁免并立项 `rounds markdown`；登记为 D-25。
* **ADR-0187（L1 放行门口径统一，commit `fb472f2`）**：卷级 lane 唯以 K2 全绿为门；L1 契约／Schema／工具为 lane 前置（已就位）；真实页试金石随 lane 首遇内容形态页补做，补做前内容形态页 `content_status` 不得标 `ok`、不得入 E。同步修订任务书 R-26、§4 第 3 条、B 组依赖行、`tasks.md` L1 行与“双前置门”句、`plan.md` 头部／表 1.9／§2 第 7 条／§9 第 3 条、`spec.md` §1.4 与 D-25，四件套升 rev 15。
* **ADR-0188（V1.2 七页按 R-17 裁定批准，commit `0f04dd4`）**：`vol1_1929_dli` scan 60–66（印刷 p.14–20）归一后工作读数经用户按 R-17 批准为已裁定工作底本；建独立裁定清单 `results/001-lane-V1.2/2027-01-02-batch-a-user-adjudication.{json,md}`（7 项裁定、4 处清单外补改、158 行差异、`raw/` 见证、元数据缺陷留档）；明示非独立盲读三轮天然一致；`rounds/` 与 `raw/` 42 件哈希复核未变，冻结不改。
* **ADR-0189（`rounds markdown`，commit `c2bc9f7`）**：`thorndike rounds markdown`（`--out`／`--batch`／`--check`；落点 `<out>/<copy_id>/r<RR>/<scan:%04d>.md`；同字节幂等、漂移 `E_ROUNDS_MD_DRIFT`；2 项新单测，rounds 单测 29→31）；V1.1 33 份 `--check` 逐字节一致；生成 V1.2 21 份入 `md-draft`；en 剖面 lint 54 文件 0 issue；T-4 保留期不豁免（隔离维持）。
* **门禁真跑**：`fmt --check`、`clippy -D warnings -D unsafe_code` 通过；`cargo test --locked --workspace` 0 failed（2058 passed 汇总）；`cargo llvm-cov ... --fail-under-lines 90` exit 0（行覆盖 **91.13%**，LH 21,986／LF 24,126）；`check all` exit 0（0 error，告警 `W_TR_LEDGER_PRE_EN`／`W_TB_SYNC_UPSTREAM_AHEAD`）；`check repo`／`sep check layout`／`sep clean --check --strict` 均 exit 0；`rounds check` 21/21；新增／改动文档 0.25.0 定点 lint 0 issue（既有存量例外见 088 报告）。
* **证据**：ADR-0187／0188／0189、`results/001-lane-V1.2/2027-01-02-batch-a-user-adjudication.*`、`specs/088/.../results/2027-01-01-t4-tail-and-raw-audit.md` §5。

## 2027-01-02（续）`check md-draft` 门禁落地（ADR-0191）

* **新增判据**：`thorndike check md-draft`（纯只读）扫描 `_sources/ocr/*/rounds/`，copy→卷号由 58 本登记推导；仅对已建 `baseline/transcription/vol<N>/md-draft/en/_rounds/<copy>/` 的副本逐份核对，缺草稿 `E_MD_DRAFT_MISSING`、内容漂移 `E_MD_DRAFT_DRIFT`；记录无 `batch`（V1.2 批）时取既有草稿注释标签回填，避免误判。
* **跳过路径**：有轮次但未建投影目录 → `W_MD_DRAFT_ABSENT`（试验副本 `vol1_1929_zl-a67d0506`）；不在登记 → `W_MD_DRAFT_UNREGISTERED`；`_sources` 缺失（干净克隆／CI）→ `W_MD_DRAFT_NO_SOURCES` 且 0 文件通过。
* **聚合并入**：`check repo` 11→12 项、`check all` 12→13 项（`md-draft` 在 `transcription` 之后）；实测真实仓库 `copies_checked: 2`、`records: 54`、`matched: 54`、`missing: 0`、`drift: 0`，唯一警告为试验副本未建投影。
* **测试**：`rounds` 单测 31→33（`check_md_draft_requires_matching_projection_and_reports_drift`、`check_md_draft_without_sources_passes_with_warning`）。
* **门禁真跑**：`fmt --check`、`clippy -D warnings -D unsafe_code` 通过；`cargo test --locked --workspace` 0 failed（2060 passed 汇总）；`cargo llvm-cov … --fail-under-lines 90` exit 0（行覆盖 **91.18%**，LH 22,166／LF 24,311）；`check repo`／`check all` exit 0（`check all` 13 项 0 error；告警 `W_TR_LEDGER_PRE_EN`／`W_MD_DRAFT_ABSENT`／`W_TB_SYNC_UPSTREAM_AHEAD`）。commit `d3f5a2a`。

## 2027-01-02（续）V1.1-B0 历史批次验收放行（ADR-0192）

* **问题**：`_sources/ocr/vol1_1923_umich/rounds` 33 件（2026-12-29 生成，088 前批次）仅含 3 个 R-17 字段，按 T-2 实跑 **exit 1、34 errors**（33 `E_ROUNDS_META`＋1 `E_ROUNDS_FN_SPLIT`），挡 E0 归并；原件按记录不可变原则不得补写。
* **方案**：`rounds check` 增 `--acceptance <JSON>`（默认行为不变）。清单 schema `thorndike-rounds-acceptance/v1`，逐文件 `path`＋`sha256`＋允许码（仅 `E_ROUNDS_META`／`E_ROUNDS_FN_SPLIT`／`E_ROUNDS_CONTINUATION`）＋理由；加载与运行都先实测 SHA-256，任一字节变化即 `E_ROUNDS_ACCEPTANCE_HASH`；只降级命中项为 `W_<CODE>_ACCEPTED`，其余照常判红。
* **清单**：`baseline/transcription/vol1/rounds-acceptance.json`，33 件（r04/scan_0056 另列 `E_ROUNDS_FN_SPLIT`，理由引 2027-01-01 已批 B0 第三读与勘误核准）；`policy` 明示仅按哈希＋码放行，任何字节变化立即失效。
* **实测**：不带清单 **exit 1／34 errors**（默认不放宽）；带清单 **exit 0／0 errors／34 降级**（33 `W_ROUNDS_META_ACCEPTED`＋1 `W_ROUNDS_FN_SPLIT_ACCEPTED`，另 33 `W_ROUNDS_PAGE_SIZE`）。33 件与 `md-draft` 零改动。
* **测试**：`rounds` 单测 33→34（新增 `acceptance_downgrades_only_listed_findings_with_hash_binding`）。`fmt --check`／`clippy -D warnings -D unsafe_code` 通过。
* **门禁真跑**：`cargo test --locked --workspace` 0 failed（2061 passed 汇总）；`cargo llvm-cov … --fail-under-lines 90` exit 0（行覆盖 **91.15%**，LH 22,314／LF 24,480）；`check repo`（12 项）／`check all`（13 项）均 exit 0，告警 `W_TR_LEDGER_PRE_EN`／`W_MD_DRAFT_ABSENT`／`W_TB_SYNC_UPSTREAM_AHEAD`；`sep check layout`／`sep clean --check --strict` exit 0；改动文档 0.25.0 定点 lint 0 issue。
* **边界**：验收清单仅适用 088 前历史批次；088 后新批／重读必须经 `rounds write` 写真实 R-17，不得以清单绕过；`r04` 结构缺陷作为已裁定历史缺陷长期留档，不得据此重算或改原件。

## 2027-01-02（续）E0 试点 11 页复核（结论待批）

* **授权与范围**：用户 2027-01-02“批准继续”；按 E0 任务定义复核 `en/Volume_I.../01_Introduction.md`（115 行）与 `baseline/transcription/vol1/{pages,layout}.jsonl`（各 11 行），**未改 `en/` 与台账**。
* **方法**：结构机检（11 页锚、36 引用／36 定义、14 边注、14 `paragraph_anchor`、11 行台账，全一致）；页图直读 1923 初印 p.1–6、p.11（7 页，0.5 倍整页）＋沿用 2027-01-01 p.7–10 原生高倍裁片；对 D1 九条与 2027-01-01 八条共 17 条记录、23 项“新读法在位／旧误读清零”断言全部通过。
* **结论**：试点 11 页无新异文、无页锚／脚注键／边注待改项；建议**保留现状**、E0 以此收口（报告 `results/e0-legacy-pilot-review.md`；待用户逐项批准后方可标完成）。
* **复核发现并修正**：`E-0010` 原记“两印均 `1914.`”与 2027-01-01 高清裁片（1923 句点／1929 逗号）及 `E-1008` 冲突；已更正为 `printing_variant`、默认取二印 `1914, 34 pp.`、locator 收窄、notes 记更正原因，并重装配 `errata.jsonl`／`errata.md`（commit `7eaa2f7`）。
* **门禁**：`check pages`／`check transcription`（36/36、14 边注）／`errata check --shards`／`errata render --merge --check` 均 exit 0；`check repo` exit 0；报告 0.25.0 定点 lint 0 issue；`errata.md` lint 0 issue。报告提交 `3b06006`。
