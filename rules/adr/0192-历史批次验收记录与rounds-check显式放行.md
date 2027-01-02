# 0192. 历史批次验收记录与 `rounds check` 显式放行（V1.1-B0 33 件）

状态：accepted | 日期：2027-01-02 | 用户授权：2027-01-02“请继续执行任务”（在已批 B0 第三读与勘误核准基础上推进 E0 前阻塞项；按既有“用户或主会话在合规框架下裁定处置路径”授权主会话裁定） | 关系：落实 `results/2027-01-01-approved-rulings-verification.md` §3.2 建议；新增 `rounds check --acceptance`；不改 R-17 与 T-2 默认判据

## 背景

V1.1 `vol1_1923_umich/rounds/` 33 件为 2026-12-29 生成的 088 前历史批次：每件仅含 `session_id`／`model`／`image_sha256` 三个 R-17 字段，缺 `created_at`／`output_sha256`；按 088 T-2（含任一 R-17 字段即强制全套）实跑 `rounds check` 为 **exit 1、34 errors**（33×`E_ROUNDS_META`＋1×`E_ROUNDS_FN_SPLIT`）。其中 `r04/scan_0056` 的脚注切分错误是真实数据缺陷：r04 整块漏印本脚注 ²（`Budge, pp. xi, 170-1`），把印本 ³–⁶ 顺移读作 ²–⁵、末条保留印字 ⁷，`layout.footnotes` 列 7 条而脚注块仅 6 条；该缺陷已在 2027-01-01 核准的 B0 第三读中裁定并体现在 `en/` 定稿。

两条硬约束：① 原始轮次不可改写（宪法 II；`rules/00` §2；ADR-0186）；② 这 33 件是 000 试点归并（E0）的直接前置证据，红门不得带进 E0。重读新轮次无法恢复 2026-12-29 的真实时间戳，且会另造一批数据、不能替代历史证据。故采用**显式历史批次验收记录**：默认判据不放松，只有列入验收清单、按 SHA-256 绑定、逐码列明理由的文件才降级为告警。

## 决策

1. **`rounds check` 新增 `--acceptance <JSON>`**（纯只读、禁 `unsafe`；不传时行为与现状完全一致）：
   * 验收 JSON schema 固定 `thorndike-rounds-acceptance/v1`，须含 `files` 数组；每项含 `path`（仓库相对路径，禁绝对路径与 `..`）、`sha256`（64 位十六进制）、`accepted_findings`（至少一条，`code` 限于 `E_ROUNDS_META`／`E_ROUNDS_FN_SPLIT`／`E_ROUNDS_CONTINUATION`，`reason` 非空）。
   * 加载时先核验清单内每个文件实测 SHA-256 与登记一致；不一致即 `E_ROUNDS_ACCEPTANCE_HASH`（exit 3），拒绝放行。
   * 仅把“文件路径＋错误码”同时命中清单的错误降级为 `W_<CODE>_ACCEPTED` 告警（消息附 `reason`）；清单独有的文件、未列错误码、其他一切错误照常判红。
2. **V1.1-B0 验收清单落地**：`baseline/transcription/vol1/rounds-acceptance.json` 覆盖 33 件（33×`E_ROUNDS_META`＋`r04/scan_0056` 追加 `E_ROUNDS_FN_SPLIT`），依据写明 2027-01-01 用户核准 B0 第三读与 7 条勘误裁定；`policy` 字段声明“仅按清单路径＋SHA-256＋错误码放行；任何字节变化即哈希不符；其余照常判红”。33 件轮次与 `md-draft` 均零改动。
3. **E0 放行口径**：E0 前以
   `thorndike --json rounds check _sources/ocr/vol1_1923_umich/rounds --acceptance baseline/transcription/vol1/rounds-acceptance.json`
   作为该历史批次的验收命令（实测 exit 0、0 error、34 项降级、67 warnings：33 `W_ROUNDS_PAGE_SIZE`＋33 `W_ROUNDS_META_ACCEPTED`＋1 `W_ROUNDS_FN_SPLIT_ACCEPTED`）。**不带 `--acceptance` 时仍 exit 1／34 errors**（默认不放宽）。
4. **适用范围与边界**：验收清单仅用于 088 前已存在的历史批次；任何 088 后新批次、重读、补读必须经 `rounds write` 写入真实 R-17 五字段，禁止用验收清单绕过；验收不修改、不补写、不重算任何轮次。
5. **文档同步**：`thorndike-core/README.md`（用法与判据表）、`results/2027-01-01-approved-rulings-verification.md` §3.2（追记处置结果）、`CHANGELOG.md`、执行日志。

## 可判性四件套（`rules/08` §14）

| 件 | 内容 |
| -- | ---- |
| 机检谓词 | ① 默认 `rounds check _sources/ocr/vol1_1923_umich/rounds`：exit 1、`errors.len()==34`（33 `E_ROUNDS_META`＋1 `E_ROUNDS_FN_SPLIT`）、其它批次不受影响；② 同命令加 `--acceptance baseline/transcription/vol1/rounds-acceptance.json`：exit 0、`errors.len()==0`、`data.acceptance.downgraded==34`、warnings 含 33 `W_ROUNDS_META_ACCEPTED`＋1 `W_ROUNDS_FN_SPLIT_ACCEPTED`；③ 任一被验收文件改动 1 字节后带清单运行：exit 3、错误码 `E_ROUNDS_ACCEPTANCE_HASH`；④ 清单错误码不在白名单（如 `E_ROUNDS_JSON`）→ `E_ROUNDS_ACCEPTANCE` 拒绝加载（单测固定）；⑤ `check all`／`check repo` 不因本机制改变。 |
| 预期命中数 | 默认 34 errors；验收 0 errors＋34 降级；哈希变 1 字节必红；非法码 1 次拒绝；`rounds` 单测 33→34。 |
| 幂等证明 | 纯只读：验收运行不改任何轮次／清单；重复运行数据与退出码不变；清单以文件 SHA-256 绑定，与时间无关。 |
| 一行回退 | `git revert <提交>`（撤 `--acceptance` 代码、清单与文档）；R-17／T-2 判据原样，历史轮次与 `md-draft` 未动，不影响其他批次。 |

## 后果

* **正面**：E0 前历史批次的判红变成“显式、按哈希绑定、逐码留理由”的验收告警；默认判据不放松，新批次仍被 T-2 强制；历史证据零改写；E0 阻断解除。
* **代价**：每次验收须携带清单并保证文件不变；失败码与告警码增多（文档已列）；`r04` 的结构缺陷作为已裁定历史缺陷长期保留，不得据此重算或“修复”原件。
* **验证**：`rounds` 单测 **34**（新增 `acceptance_downgrades_only_listed_findings_with_hash_binding`）；真实两路实测如上；`fmt`／`clippy -D warnings -D unsafe_code`／`cargo test --workspace`／`llvm-cov`／`check all` 全绿（数值见执行日志）。
