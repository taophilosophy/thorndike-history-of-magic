# 091 首次术语／人名同步证据（2027-01-01）

## 1 首次三路合并（`thorndike termbase sync pull --from C:/Users/ykla/Documents/SEP-CN`）

* 上游：SEP-CN `8b7c7707e736f7d6d1f635f2372cec2cce261847`（术语库工作区与 HEAD 一致）
* 同步时间：`2026-12-31T17:16:34Z`（清单 `synced_at`）
* 基准：首次无清单，以本地当前 TBX（`9c61660f9` 快照）自播种

| 表 | 合并后条目 | 新增 | 更新 | 删除 | 冲突 |
| --- | ---: | ---: | ---: | ---: | ---: |
| terms | 11,339 | 1,314 | 473 | 7 | 0 |
| persons | 4,960 | 26 | 9 | 0 | 0 |

## 1.1 增量 pull（同日，上游在会话期间前移）

* 上游 HEAD 前移 `8b7c7707` → `e8e7901e`（另一会话在改 SEP-CN），人名表新增 20 条更新。
* 第二次 `pull`（清单基准，非自播种）：terms 无变化；persons 更新 20／新增 0／删除 0／冲突 0。
* 结果仍与上游逐字节一致；清单 `upstream_commit = e8e7901e…`，`synced_at = 2026-12-31T20:21:15Z`。

## 2 逐字节一致（sha256，本地 = SEP-CN）

| 文件 | sha256 |
| --- | --- |
| `baseline/termbase/terms.tbx` | `4dbf5c4bb94e412067bef94b19c871518e907213dc026ec678f8d6981400f41b` |
| `baseline/termbase/persons.tbx` | `e3876f54744e7329c85b606fdbfb2cf1e01973d81691a162e710570b00f86ce5`（首次同步时为 `9e554d2b…`） |
| `zh/shu-yu-biao.md` | `292adda49620068650d53bb335d78855dd3244e518afa2f7d0fed16b727c5029` |
| `zh/ren-ming-biao.md` | `8ca37baa51466fa2aa0ce0dabe1f45f4687d6e7ded31acafc338db5f5a62f9f6`（首次同步时为 `ed19e77f…`） |

同步清单 `baseline/termbase/sync.json`：757,082 字节，schema `thorndike-termbase-sync/1`，12 件逐件 sha256＋逐键逻辑哈希。

## 3 引擎与门禁（再基线后）

| 命令 | 结果 |
| --- | --- |
| `sep --json termbase check --kind terms --idempotent` | `ok: true`，`entries: 11339`，`idempotent: true` |
| `sep --json termbase check --kind persons --idempotent` | `ok: true`，`entries: 4960` |
| `sep --json termbase render --kind terms --check` | `ok: true`，`up_to_date: true` |
| `sep --json termbase render --kind persons --check` | `ok: true`，`up_to_date: true` |
| `sep --json termbase check-md --kind terms`／`persons` | 均 `ok: true` |
| `thorndike --json check termbase-sync` | `ok: true`，`files_checked: 12`，`files_total: 12` |
| `thorndike --json check repo` | `ok: true`，`exit_code: 0` |

## 4 sep-core 再基线测试

* `cargo test -p sep-core --lib`：1,625 通过、0 失败、64 忽略（依赖 SEP-CN 语料，BOOK-ADAPTATION §2）
* 集成测试：全部通过（`a_group_evidence`／`d7_closure`／`e1_l1`／`e2_l3`／`e3_l4`／`e4_l5`／`e5_pool`／`golden`／`i31_alias`／`i33_l2`／`p02_collision_parity`／`term_collision_notes` 中依赖语料的用例已 `#[ignore]`）
* `cargo test -p thorndike-core`：全绿（lib 383 通过、1 忽略；集成 9＋1＋2＋3 通过）
* `cargo clippy --locked -p sep-core --all-targets -- -D warnings -D unsafe_code`：通过

## 5 增量 pull（2027-01-01，上游 eecd634f → 0b7fa4c3 → 89b515be）

* 上游 SEP-CN 在会话期间前移：`eecd634f` → `0b7fa4c3` → `89b515be`（后者术语库内容与 `0b7fa4c3` 一致）。
* `pull --dry-run`：terms 更新 1（`continental philosophy`）、新增 0／删除 0／冲突 0；persons 更新 20、新增 0／删除 0／冲突 0。
* 回移上游 `8226fdae`（SEP-028）的 `Kind::source_desc` 文案并同步 `tbx-profile.md`，使本地重序列化两 TBX 的 `sourceDesc` 与上游一致（`sep-core/BOOK-ADAPTATION.md` §9）。
* 逐字节一致（sha256，本地 = SEP-CN）：

| 文件 | sha256 |
| --- | --- |
| `baseline/termbase/terms.tbx` | `6fe863db463a275f1c2405180bb23ebdeb1cc7238538e8a4545d27054a5bfb31` |
| `baseline/termbase/persons.tbx` | `98dbcfdc32a17b8b4f971877470f7b3f187fedf7f355984e29657cc9b1371efd` |
| `zh/shu-yu-biao.md` | `756abd1b30f316c46b40dacb8160be9d0aea0a24d8b83a379f26561a18dc6887` |
| `zh/ren-ming-biao.md` | `f9bc036d7d851a27a6dea5f377945df222d07e84da620723c268753d26218527` |

* 清单 `baseline/termbase/sync.json`：757,082 字节，`upstream_commit = 89b515be68931dc51fbd8e85f93a1b00ccd1ef81`，`synced_at = 2027-01-01T07:31:07Z`。
* 门禁：`sep termbase check --kind terms|persons --idempotent`（11,339／4,960）、`render --check` 两 kind、`thorndike check termbase-sync`（12/12）、`thorndike check repo`（0 error，仅 `W_TR_LEDGER_PRE_EN`）全部通过。
