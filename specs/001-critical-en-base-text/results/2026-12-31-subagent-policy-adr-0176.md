# 子代理规则修订（ADR-0176，R1–R14）执行证据

**日期**：2026-12-31｜**批准**：用户 2026-12-31 逐条批准 R1–R14，并选定：① 仅取消数字上限（保留 ADR-0034 默认禁止与期间性授权框架）；② 保留独立性下限；③ 期限保留 2027-03-31 复评；④ `batch-log.jsonl` 为准、`batch-log.md` 由工具生成；⑤ 分步提交并推送。

## 1 改动清单

| 范围 | 文件 | 内容 |
| ---- | ---- | ---- |
| ADR | `rules/adr/0176-子代理授权总则与去上限化.md` | 新立总则：去上限化、独立性下限、状态源、派发协议、台账、违例、机检、标准偏离 |
| ADR 修订注 | `rules/adr/0143-…`、`0147-…`、`0149-…`、`0159-…` | 旧数量上限与“配额”措辞改读、期限改以 `lane-phase.json` 为准、`batch-log.md` 读作 `batch-log.jsonl`＋render（原文保留） |
| ADR 索引 | `rules/adr/README.md` | 增 0176 行 |
| 治理规则 | `rules/06-governance.md` §子代理禁用 | 增“现行期间性授权”表、个数不设上限、独立性下限、只读边界与派发协议、台账与门禁 |
| 规则入口 | `rules/README.md` | 快速判例更新；标准表经 `sep check standards-table --write` 重生成（cited 104） |
| 入口指针 | `AGENTS.md` | 硬约束速览增“子代理”行 |
| 状态源 | `specs/001-critical-en-base-text/results/lane-phase.json` | schema `thorndike-lane-phase/v1`；`phase=active`；`expires_at=2027-03-31T23:59:59+08:00`；history 自 2026-12-23 起（含 2026-12-31 去上限批准） |
| 工具 | `thorndike-core/src/lane.rs` | 新增 `lane log event`（subagent／violation 结构化事件）与 `lane log render`（确定性生成 `batch-log.md`，`--check` 只比对）；`append`／`event` 自动重渲染 md |
| 门禁 | `thorndike-core/src/checks/subagent_policy.rs`、`cli.rs`、`checks/mod.rs` | 新增 `thorndike check subagent-policy`（`E_SUBAGENT_PHASE`／`APPROVAL`／`VIOLATION`／`RENDER`，`W_SUBAGENT_PHASE_EXPIRED`）；并入 `check repo`／`check all` |
| 测试 | `thorndike-core/src/checks/subagent_policy.rs` 单测、`thorndike-core/tests/cli.rs` 夹具 | 8 项单测（正常路径／超期 standing／per_turn／违例开闭／缺或坏 phase／非法事件／ISO 时间／渲染手改）；CLI 夹具增 `lane-phase.json` 与 layout `specs` 项 |
| 001 规格 | `spec.md`（rev 14）、`ren-wu-shu-001.md`（rev 14） | 清理旧成对 OCR 条款为现行口径；补 rev 14 状态与版本行 |
| 标准 | `rules/standards.json` | 增 `cited` C106（OWASP AISVS 1.01）与 `deviations` V07（不设子代理个数上限的显式偏离） |

## 2 台账回填

* **V1.1**：旧手写 `batch-log.md` 移存 `batch-B0-detail.md`；`thorndike lane log event` 回填 3 条 `subagent` 事件（`reconstructed=true`）：
  * r01–r03：派发 33／完成 33，峰值并发 11（`general-purpose` 替代，宿主未暴露 OCR1–OCR10）；
  * r04：派发 11／完成 11，峰值并发 11；
  * r05–r06：派发 22／完成 22，峰值并发 11；合计 66 次（旧文顶部“累计 44”为 r01–r04 中间口径，已在备注说明）。
* **V1.2**：回填 2 条 `subagent` 事件（`reconstructed=true`）：
  * 旧批（2026-12-29）：30 份 staging 作废（零 R-17 元数据、跨页续注结构破坏、比较器假共识，按 `spec.md` §7-4）；
  * 重做（2026-12-30）：7 页×3 轮＝21 次调用（OCR1／OCR2／OCR3 三个不同子代理），21/21 完成、`rounds check` 21/21、`rounds compare` 7/7 共识。
* 两 lane 的 `batch-log.md` 均由 `thorndike lane log render` 生成（禁手改）；`lane log check` 链完整。

## 3 标准筛查与偏离（`rules/08-intent-first.md` §13）

* 已登记标准命中：ISO/IEC 42001:2023（C63，B.6.2.8 事件日志）与 ISO/IEC 23894:2023（C64，风险管理）；NIST AI RMF 1.0 作为已引用框架。
* 新检索并登记：OWASP AISVS 1.01（C106，stable 1.01；1.02-dev 开发中）；C9.1.1／C9.1.2 建议 per-tool 配额与执行限额、C9.5.1 要求在提示词之外强制限制、C12 事件日志与决策元数据。
* 偏离 V07：用户 2026-12-31 指令“解除任何子代理个数限制”（ADR-0176 R1）与 C9.1.1／C9.1.2 相反；补偿控制：逐实例只读边界、禁写 Git 追踪文件与禁落库、`git status --porcelain` 批次后核对、哈希链台账、`check subagent-policy` 门禁、15 分钟停滞止损、2027-03-31 复评。残余风险：无上限并发的费用／限流突发，由主会话按宿主承载调度与周结算控制。

## 4 门禁与证据（执行后回填实测）

| 项 | 命令 | 结果 |
| ---- | ---- | ---- |
| 单元测试 | `cargo test --locked -p thorndike-core` | 通过：lib 373 passed／1 ignored；集成 15 passed（`adr_index` 3、`cli` 9、`json_validity` 1、`tei_cli` 2）；0 failed |
| 格式与 lint | `cargo fmt --all -- --check`；`cargo clippy --all-targets --locked -- -D warnings -D unsafe_code` | fmt 通过；clippy 0 warning |
| 依赖策略 | `cargo deny check` | advisories／bans／licenses／sources 全 ok |
| 覆盖率 | `cargo llvm-cov --locked -p thorndike-core --lcov --output-path target/llvm-cov/thorndike.info --fail-under-lines 90` | 通过（threshold 90） |
| 仓库门禁 | `thorndike check repo` | `ok:true`，0 error，1 warning（既有 `W_TR_LEDGER_PRE_EN`：卷四预转写台账无 `en/` 页锚）；`subagent-policy`：V1.1 3 条事件、V1.2 2 条事件、`phase=active` |
| 全量门禁 | `thorndike check all` | `ok:true`，0 error，1 warning（同上）；11 项含 `subagent-policy`；`sources` 8 底本＋50 对校＝58 全验 |
| 标准门禁 | `sep check standards`；`sep check standards-table`；`sep check layout` | standards 4/4 通过；standards-table ok（cited 104）；layout ok |
| JSON 校验 | `cargo test --locked --test json_validity` | 通过 |
