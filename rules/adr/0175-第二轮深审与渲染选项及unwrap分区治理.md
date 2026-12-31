# 0175. 第二轮逐模块深审、C-13 渲染选项与 C-14 unwrap 分区治理

状态：accepted | 日期：2026-12-31 | 用户裁定：2026-12-31 在四条工作线中全选 A／B／C／D 并指示“继续完成未完成的全部任务” | 关系：承接 089（全仓逐项审计）与 083（C-13／C-14 后置项）；修改 `sep-core` 上游冻结副本的受控偏离；落实 `specs/090-second-round-deep-audit/`

## 背景

第一轮深审（083／089）已把 `sep-core` 视为 ADR-0134 冻结副本，仅抽查共享与高危文件；第二轮按用户要求逐模块深审未覆盖模块，并对 083 留下的 C-13、C-14 收口。实测要点（详见 `specs/090-second-round-deep-audit/results/2026-12-31-second-audit-ledger.md`）：

1. `sep termbase render` 无 `--dry-run`／`--out`，写盘不可预演、不可另存（C-13）。
2. `sep-core` 非测试区仍有 835 处 `.unwrap(`、50 处 `.expect(`（总数 885，含 `content.rs` 类外的 `assembly`／`yuanwen` 等上游模块），且 `checks/cite.rs`、`checks/grammar.rs`、`checks/en_source.rs` 存在 `let _ = fs::write(...)`／`let _ = create_dir_all(...)` 的静默吞错，与 C-01 同类：审计命令写 `state/axis` 或 `--out` 失败不报。
3. `checks/grammar.rs` 读取文件失败时 `sha256_hex` 回退空串，会让 gate 以哈希不符方式误报而非输入错误；`wm.rs` 序列化失败 `unwrap_or_default()` 会写空行。
4. `thorndike-core` 非测试区 10 处 `.unwrap()` 均为静态正则／捕获组，无逻辑风险但缺乏增量防线。

## 决策

1. **C-13 落地**：`sep termbase render` 增 `--dry-run`（只渲染并报告 `target`／`bytes`／`entries`，不写盘）与 `--out <path>`（另存且不动默认登记册）。`--check` 与 `--out` 互斥 → `E_TB_ARGS` exit 3；默认行为与 `--check` 语义不变；新增 2 项单测（互斥拒绝；dry-run／out 不改默认登记册且 out 字节与默认渲染一致）。
2. **C-14 三层分区**：
   * **Tier A（本书 crate 零新增 unwrap）**：`thorndike-core/src/lib.rs` 增 `#![cfg_attr(not(test), deny(clippy::unwrap_used))]`；非测试区 10 处 `.unwrap()` 改 `.expect("静态正则合法")`／`.expect("RE 捕获组 0")`，现为 0 处 `.unwrap()`；`expect` 保留作不变量标注。
   * **Tier B（上游冻结副本棘轮）**：新增 `sep-core/tests/unwrap_ratchet.rs`，以 2026-12-31 基线（unwrap 835／expect 50／panic 0，非测试区首个 `#[cfg(test)]` 之前计数）为上限，只许下降不许上升；存量不批量重写（避免破坏上游行为 parity），随每次再基线逐步消化。
   * **Tier C（测试代码）**：不管辖；测试 `unwrap` 仍允许。
3. **审计命令写盘失败显式化**：`checks/cite.rs`（`--init` manifest 与 `--out`）、`checks/grammar.rs`（`save()` 与 `--out`）改为传播错误：`E_WRITE` 或把问题记入 `problems`，exit 3（`EXIT_DATA_ERROR`）；`checks/en_source.rs` 链接缓存写失败改为 stderr 告警 `W_LINK_CACHE`（缓存旁证，不阻断审计）。`checks/grammar.rs` 测试改为 `let _ = save(...)`。
4. **不变量与边界**：不改变任何默认输出格式与成功退出码；`sep-core` 偏离逐项入 `BOOK-ADAPTATION.md` §7；再基线时逐项比对，不追上游。

## 后果

* 正面：C-13／C-14 两后置项收口；审计命令不再静默丢报告；`thorndike-core` 与 `sep-core` 均有可机检的 unwrap 防线（前者 deny，后者棘轮）；第二轮深审台账入库。
* 负面／代价：`sep-core` 新增 1 个测试文件与 3 个文件受控改动；棘轮基线为静态计数，重构降计数时须同步下调基线。
* 回退：`git revert` 本 ADR 对应提交；`sep-core` 可单独 `git checkout <前提交> -- sep-core/src/checks/{cite,grammar,en_source}.rs sep-core/src/termbase/{render,mod,repair}.rs sep-core/tests/unwrap_ratchet.rs`。
