# 091 术语／人名 TBX 跨项目双向同步与 sep-core 整仓再基线

状态：已完成（2026-12-31 用户四项逐条选定）｜立项：2026-12-31
关系：修订 ADR-0135 决策 6；新增 ADR-0177；整仓再基线 `sep-core`（`9c61660f9` → `8b7c7707`）；新增 `thorndike termbase sync` 与 `thorndike check termbase-sync`

## 1 方向声明（`rules/08-intent-first.md` §1）

* **意图复述**：把 SEP-CN 当前术语表／人名表（术语 11,339／人名 4,960）迁移到本书，并建立可重复的跨项目**双向**同步机制（SEP-CN → 本书、本书 → SEP-CN），确保后续两边都能更新而不互相覆盖。
* **目标**：①`sep-core` 整仓再基线到 SEP-CN 当前 HEAD，使新引擎通过新库校验／渲染（含 `isolate` 状态）；②首次迁移按键三路合并，结果与上游逐字节一致；③新增 `thorndike termbase sync pull|push|status`（纯 Rust、禁 `unsafe`）与同步清单 `baseline/termbase/sync.json`；④新增 `thorndike check termbase-sync` 门禁并入 `check repo`／`check all`；⑤规则同步（ADR-0177、`rules/00` §3.5、AGENTS.md）。
* **非目标**：不改写 SEP-CN 除术语库与渲染 MD 之外的任何文件；不自动提交 SEP-CN 仓库；不做 `en/`／`zh/` 正文翻译。
* **验收判据**：`cargo fmt --check`、`cargo clippy --all-targets -- -D warnings -D unsafe_code`、`cargo test --locked`、`check repo` 全绿；`sep termbase check --kind terms|persons --idempotent`、`render --check`、`check-md` 全绿；同步后两 TBX 与两 MD 的 sha256 与 SEP-CN 逐字节一致；`thorndike check termbase-sync` 报 `files_checked=12/12`。
* **作废条件**：`sep-core` 再基线丢失本书未采纳补丁；`sync` 写入 SEP-CN 未走 `--apply` 或未先 `tbx::validate`；清单 schema 或逻辑哈希口径被静默改动。
* **约束与代价**：`sync.json` 约 0.76 MB 入库；本地改 TBX 后须跑 `pull` 刷新清单；`push --apply` 会改动 SEP-CN 工作区（须由其会话或用户提交）；依赖 SEP-CN 语料的 84 项测试以 `#[ignore]` 跳过。
* **标准基线**：沿用 089／090 已登记标准（ISO/IEC/IEEE 12207:2026、15289:2019、15939:2017／GB/T 32424-2015、ISO/IEC 25010:2023）；TBX 剖面依 ISO 30042:2019（TBX-Core）与 `baseline/termbase/tbx-profile.md`。

## 2 方法与落实

| 项 | 做法 | 实测 |
| --- | --- | --- |
| sep-core 整仓再基线 | 以 `f77a9e6` 快照为基准对 69 个本地改动文件做三方合并，上游已采纳者以上游为准、未采纳者逐项回填；拆分模块（`task`／`terms`／`stages`／`reassemble`）采用上游目录版 | 编译零错误零警告；lib 1,625 通过／64 忽略；集成全绿 |
| 首次三路合并 | `thorndike termbase sync pull --from <SEP-CN>`，基准＝本地快照自播种 | 术语 11,339（+1,314／更新 473／删除 7）、人名 4,960（+26／更新 9／删除 0）、冲突 0 |
| 逐字节一致 | 同步后本地两 TBX 与两 MD 的 sha256 与 SEP-CN 对比 | 4 件 sha256 全同 |
| 引擎验证 | 新 `sep` 对 SEP-CN 当前库跑 `check --idempotent`、`render --check`、`check-md` | 两 kind 全 `ok: true`、`up_to_date: true` |
| 同步命令 | `thorndike termbase sync pull|push|status`（`termbase_sync.rs`） | dry-run／正式 pull 已跑；`push` 干跑与 `--apply` 未在 SEP-CN 上实写（本轮无本地增量） |
| 门禁 | `thorndike check termbase-sync`（并入 `repo`／`all`） | `files_checked=12/12`，`ok: true` |
| 规则 | ADR-0177、`rules/00` §3.5、AGENTS.md、`BOOK-ADAPTATION.md` §8 | 已写 |

## 3 证据

* 命令输出摘要与哈希：`results/2027-01-01-termbase-sync.md`
* 同步清单：`baseline/termbase/sync.json`
* 引擎适配记录：`sep-core/BOOK-ADAPTATION.md` §8
