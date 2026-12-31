# 0177. 术语人名跨项目双向同步（按键三路合并、同步清单与门禁）与 sep-core 整仓再基线

状态：accepted | 日期：2026-12-31 | 用户裁定：2026-12-31 四项逐条选定——①首次迁移“按键三路合并”；②sep-core“整仓再基线”；③双向写入“直接写 SEP-CN”（显式解除该路径的只读约束）；④机制“Rust 命令＋清单＋门禁” | 关系：修订 ADR-0135 决策 6（I 组增量“待后续按快照同步”改为本 ADR 的同步机制）；修订 AGENTS.md 与 `rules/00-book-project.md` §1 的“SEP-CN 只读”硬约束（仅 `thorndike termbase sync push --apply` 例外）；补充 ADR-0134（sep-core 全量独立复用的再基线）

## 背景

1. **术语库已大幅增长**：本书 ADR-0135 的 SEP-CN `9c61660f9` 快照为术语 10,032 条／人名 4,934 条；SEP-CN 当前 HEAD（`8b7c7707`）为术语 11,339 条／人名 4,960 条（新增术语键 1,314、上游改键／并键 7、人名新增 26）。快照口径已滞后。
2. **旧引擎无法消费新库**：SEP-CN 于 2026-12-30 引入 TBX `isolate` 状态（上游 ADR-0144，7 条）与渲染规则变化（`deprecated` 退出渲染等），本书 `sep-core`（`9c61660f9` 版）校验新库报 7 条“status 非法”，`render --check` 不一致。
3. **后续更新无机制**：ADR-0135 决策 6 把增量留给“后续按快照同步”，但既无命令、无清单、无门禁，也无“双向”路径；本书开始新增术语／人名后，快照式覆盖会丢本地条目。
4. **用户 2026-12-31 指令**：“完全复用迁移 SEP-CN 的既有术语表人名表到魔法史书翻译项目，并支持后续更新”“确保术语人名可以跨项目双向同步更新”，并就四项设计逐条选定（见状态行）。

## 决策

1. **sep-core 整仓再基线**：以 SEP-CN 当前 HEAD（`8b7c7707`）为基线，对 69 个本地改动文件做三方合并（基准 `f77a9e6` 快照）；上游已采纳的本地补丁（`write_reports` 默认只读、`atomic_file`、`clean.rs` 策略化、`try_load` fail-closed 等）以**上游实现为准**；上游未采纳的本地补丁逐项回填（`termbase render --dry-run/--out`、`qchain` 执行器名、`cite`／`grammar` 写错传播、`en_source` 链路缓存告警、`style` H3 空目录 fail-closed 等）。逐项记录见 `sep-core/BOOK-ADAPTATION.md` §8。
   * 上游把 `task`／`terms`／`stages`／`reassemble` 拆成目录模块，本书旧的单文件版本删除，采用上游目录版；本书独有 `tests/unwrap_ratchet.rs`、`BOOK-ADAPTATION.md` 保留。
   * `sep-core` 新增 `pub use render::{header_of, render_text};`（本书适配），供 `thorndike-core` 复用渲染。
   * 依赖 SEP-CN 语料的单元测试 64 项与集成测试 20 项加回 `#[ignore]`（本书未携入 `html/`、`tools/golden/` 等语料，BOOK-ADAPTATION §2）。
   * `unwrap_ratchet` 基线重定：unwrap 951、expect 55、panic! 1（上游 `clean_policy.rs::require_class` 的配置不变量，其余不得新增）。
2. **首次迁移按键三路合并**：以本地当前 TBX 为基准（首次无清单时自播种），与 SEP-CN 当前库按键合并。实测：术语 11,339 条（新增 1,314／更新 473／删除 7）、人名 4,960 条（新增 26／更新 9／删除 0）、冲突 0；合并结果与上游两 TBX 及两份渲染 MD **逐字节一致**（sha256 全同）。
3. **同步命令（Rust、禁 `unsafe`）**：`thorndike termbase sync pull|push|status`。
   * `pull [--from <path>] [--dry-run]`：读 SEP-CN 两 TBX → 三路合并 → 写本地两 TBX → 重渲染两 MD → 复制 8 件附属件 → 刷新清单。
   * `push [--to <path>] [--apply]`：把本地新增／修改的条目写入 SEP-CN 两 TBX 并重渲染其两 MD；默认干跑，`--apply` 才写。
   * `status [--from <path>]`：报告本地清单漂移、上游 HEAD 漂移与待合并／待推送项。
4. **同步清单 `baseline/termbase/sync.json`**（schema `thorndike-termbase-sync/1`）：记录 `upstream_repo`、`upstream_commit`、`synced_at`、`files`（12 件逐件 sha256，两 TBX 附条目数）与 `entries`（terms／persons 逐键逻辑哈希，作三路合并基准）。
   * 逻辑哈希按固定字段序做长度前缀编码后 SHA-256 取前 16 位；不含 `id`（由 key 派生）与 `order`（全局行序，合并时重排），跨序列化稳定。
5. **合并规则（按 key）**：两侧相同→保留；仅上游变→取上游；仅本地变→留本地；两侧都变且不同→冲突，保留本地并告警 `W_TB_SYNC_CONFLICT` 待人工裁定；仅上游有→上游新增（基准存在且未变＝本地删除，保留上游并告警）；仅本地有→本地新增（基准存在且未变＝上游删除，删）；本地独有条目接在最大 `order` 之后分配行序。
6. **双向写入**：`push --apply` 直接写 SEP-CN 的 `baseline/termbase/{terms,persons}.tbx` 与 `zh/{shu-yu-biao,ren-ming-biao}.md`（写前 `tbx::validate` 校验，失败不写）。用户 2026-12-31 显式解除“SEP-CN 只读”对该路径的限制；其余 SEP-CN 文件仍只读，不得修改。推送不删除上游条目（上游有而本地无者仅告警 `W_TB_SYNC_LOCAL_ABSENT`）。
7. **门禁 `thorndike check termbase-sync`**：清单存在且 12 件逐件 sha256 与本地一致（不一致报 `E_TB_SYNC_DRIFT`）；上游仓库在场时 HEAD 前移告警 `W_TB_SYNC_UPSTREAM_AHEAD`，不在场告警 `W_TB_SYNC_UPSTREAM_MISSING` 并跳过；并入 `check repo`／`check all` 与 CI。
8. **依赖**：`thorndike-core` 新增 path 依赖 `sep-core`（同 workspace），仅用于复用 TBX 解析／序列化／校验与渲染函数。

## 后果

* 正面：术语／人名库回到 SEP-CN 当前状态；后续更新有确定机制（`pull`／`push`／`status`）与门禁；本地新增不会在下次同步丢失；冲突可追溯。
* 负面：`sync.json` 约 0.76 MB 入库（逐键哈希基准）；本地手工改 TBX（如 `sep termbase add`）后须跑一次 `pull` 刷新清单，否则 `check termbase-sync` 报漂移；`push --apply` 会改动 SEP-CN 工作区文件（需由 SEP-CN 会话或用户提交）。
* 回退：`git revert` 本批提交即可回退到 `9c61660f9` 快照与旧引擎；`push --apply` 对 SEP-CN 的改动可在 SEP-CN 仓库 `git checkout` 回退。

## 关联

* 承：ADR-0134（sep-core 全量独立复用）、ADR-0135（术语人名库快照）
* 修订：ADR-0135 决策 6；`rules/00-book-project.md` §3.5；AGENTS.md 硬约束“SEP-CN 只读”
* 规格：`specs/091-termbase-cross-project-sync/`
* 上游对照：SEP-CN ADR-0144（`isolate` 状态）、ADR-0147（`clean-policy.json`）
