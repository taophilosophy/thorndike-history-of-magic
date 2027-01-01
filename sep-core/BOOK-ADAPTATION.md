# sep-core 本书适配记录（ADR-0134）

本文件记录本书对 SEP-CN `sep-core` 完全独立副本（commit `9c61660f9`，BSD-2-Clause，归属见 `NOTICE`）所做的**最小适配**与遗留差异。

## 1 采用方式

* 161 个跟踪文件原样复制（`src/` 144、`tests/` 16、`Cargo.toml`、`README.md`、`SUPPLY-CHAIN.md`），无 SEP-CN 路径依赖。
* 与 `thorndike-core` 同属一个 workspace；依赖与 `deny.toml` 在根级并集（ADR-0134）。
* 初始快照未改动任何实现逻辑（`src` 仅加 `#[ignore]` 属性，见 §2）；2026-12-21 安全审计后回移上游安全提交并加本地安全补丁，见 §4。

## 2 `#[ignore]` 测试清单（59 项）

以下测试依赖 SEP-CN 仓库内容语料（`baseline/entries.json`、`baseline/catalog.json`、`specs/073-residual-consolidation/results/*.tsv`、`tools/tests/fixtures/`、`tools/golden/`、`html/`、`yuanwen` 等），本书未携入这些语料，故原样保留并以 `#[ignore]` 标记（默认 `cargo test` 跳过；上游语料就位时用 `--include-ignored` 可复跑）。本书删除的是“可运行性”而非测试判据。

### 单元测试（48）

* `assembly::cli::tests::judge_slug_real_entries_match_with_link_text_scope`
* `assembly::parity_tests::real_dict_loads_and_verifies`
* `assembly::parity_tests::real_pages_split_meta_and_copyright`
* `checks::academic::tests::docs_mode_clean_and_missing_file`
* `checks::academic::tests::done_entry_tail_still_enforced`
* `checks::academic::tests::fixture_hard_errors_match_python`
* `checks::academic::tests::footnote_orphans_and_unverified_note_defs`
* `checks::academic::tests::pubinfo_entries_and_dates`
* `checks::academic::tests::strict_promotes_warnings`
* `checks::academic::tests::structural_warnings_not_hard`
* `checks::academic::tests::stub_inflight_and_scaffold_skips`
* `checks::academic::tests::style_attest_cutoff_and_exemptions`
* `checks::academic::tests::task_pin_and_evidence_reported`
* `checks::citations_ledger::tests::ledger_dump_matches_python_indent_one_format`
* `checks::fidelity::tests::iter_entries_includes_dotted_supplements`
* `checks::fidelity::tests::supplement_body_regression_is_clean`
* `checks::fidelity::tests::supplement_chain_regression_is_clean`
* `checks::fidelity::tests::supplement_shared_regression_is_checked`
* `checks::junk::tests::letter_and_digit_dirs_are_allowed`
* `checks::layout::tests::declared_paths_cover_containers`
* `checks::layout::tests::l4_execution_log_pair_and_bad_dirname`
* `checks::layout::tests::l4_root_json_flagged_and_exception_allowed`
* `checks::math_zh::tests::c1_sep_macro`
* `checks::stages::tests::repo_pipeline_is_green`
* `checks::tables_images::tests::iter_zh_covers_current_layout`
* `checks::terms::tests::check_ledger_accepts_closed_ledger`
* `checks::terms::tests::check_ledger_rejects_unfilled_rows`
* `checks::terms::tests::check_ledger_requires_source_and_reviewer`
* `checks::terms::tests::five_column_registry_parsing`
* `checks::terms::tests::fixture_gate_hard_and_warnings`
* `checks::terms::tests::injected_mode_writes_no_reports`
* `checks::terms::tests::ledger_requires_docs_mode`
* `checks::terms::tests::ledger_written_with_facts_and_blank_judgement`
* `checks::terms::tests::parse_person_reads_nation_and_years`
* `checks::terms::tests::person_table_exempt_from_orig_warning`
* `checks::terms::tests::slug_fixture_gate_is_hard`
* `checks::toc_titles::tests::real_repo_passes_with_expected_counts`
* `convert_extract::tests::render_blocks_decodes_entities_and_keeps_math`
* `convert_extract::tests::render_blocks_is_deterministic`
* `fetch::entry::tests::discover_package_finds_direct_link_goldens`
* `fetch::entry::tests::discover_package_keeps_chain_files`
* `fetch::entry::tests::discover_package_keeps_cross_shared_and_orphan`
* `parser::tests::parse_entry_fixtures_match_python_contract`
* `parser::tests::parse_entry_real_goldens_find_supplements`
* `rebuild_catalog::tests::snapshot_path_accepts_inside_catalog`
* `yuanwen::patches::tests::check_real_repo_is_green`
* `yuanwen::patches::tests::real_pool_passes_admission`
* `yuanwen::patches::tests::real_pool_reverses_to_identity`

### 集成测试（11）

* `a_group_evidence`：`a1_5_a1_6_anchor_evidence_snapshot_consistent`、`a5_1_gap_tsv_verdicts_and_entries_consistent`、`a5_2_catalog_bundle_complete_and_projection_consistent`、`a5_6_tasks_have_new_fields_and_no_legacy_zh_doc`
* `d7_closure`：`d5_review_corrections_are_recorded`、`real_repo_d7_closure`
* `e3_l4`：`l4_pool_all_classified_and_q_list_matches`
* `golden`（`tests/golden.rs`）：`golden_cases_all_mapped`、`golden_metas_have_no_python_command`、`golden_replays_frozen_entry_parse`
* `i33_l2`：`pool_l2_recomputes_from_current_pool_and_persons`

其余测试全绿（本书 2026-12-23 实测：sep-core lib 1,182 通过／48 忽略；thorndike-core lib 147 通过；cli 集成 6、tei_cli 4；sep 集成 6 套件；全仓合计 1,366 通过／0 失败／59 忽略，其中忽略项为依赖 SEP-CN 语料之测试）。

## 3 尚未适配／预期不适用

* `sep check --all`／`--list-gates` 的 28 门中依赖 `html/`、`yuanwen/`、`baseline/entries.json`、`baseline/catalog.json`、`zh/mu-lu-s.md`、`tools/`、`specs/005` 等的门禁在本书没有对应语料，属不适用或待适配；本书门禁仍以 `thorndike check repo` 为准（见 `specs/081` 沙盘报告）。
* `sep progress`：本书 `baseline/entries.json` 不存在，且该命令固定写 `zh/PROGRESS.md`（违反 001 R-05 中文冻结）。2026-12-23 已改为基线缺失／损坏时 `EXIT_DATA_ERROR`（fail-closed），本书仍**不运行**该命令；`sep stage`／`journal replay` 为诊断器，可只读运行（`journal replay` 在缺 `tasks/` 时 exit 2）。
* `sep check math-zh`／`style`／`pairs`：本书 `zh/` 无 SEP-CN 单字母目录，故不带显式路径时扫描面为空；2026-12-23 已改为缺输入／空扫 `EXIT_INPUT_MISSING`（fail-closed），不得再出现“0 文件绿灯”。详见 `specs/001-critical-en-base-text/results/2026-12-23-r9-residual-review.md`。
* `sep fetch`／`compare`／`assemble`／`campaign`／`sync`／`clean`／`golden` 等 SEP-CN 抓取与转换链命令不适用本书（`rules/00` §8.3）。
* 上游 `sep-core/tests/{e2_l3,e4_l5}.rs`（`4ac0430e8` 新增，依赖 073 `results/`）未携入。

## 4 2026-12-21 安全审计本地补丁（ADR-0141）

快速通道说明：以下改动不属于 SEP-CN `9c61660f9` 原样副本，是本书安全审计后经用户批准（R6–R9）的本地安全补丁；后续再基线到 SEP-CN 新提交时须逐项比对。上游提交 `bff50fc1d`（task slug 白名单／`clear` 包含性）与 `ed748533a`（fmt）已回移；其余为本书本地补丁（应上游化）：

* `src/task.rs`：回移 `bff50fc1d`／`ed748533a`；`save_task`、`clear` 写盘改 `atomic_file`。
* `src/atomic_file.rs`（新增）：共享原子写（同目录 `create_new` 唯一临时文件、fsync、读回校验、rename、失败清理）。
* `src/http.rs`：响应体读取错误不再吞成空体；仅允许 `https://plato.stanford.edu`／`www.plato.stanford.edu`（443）；agent `https_only(true)`；落盘原子写。
* `src/fetch.rs`／`src/fetch/entry.rs`／`src/fetch/all.rs`：slug 白名单校验；`BaselineState::load`／`load_ctx` 损坏 JSON fail-closed；基线／日志／页面原子写；写失败传播；目录为空／缺 slug 拒绝覆盖；委派 `discover_package` 非法 slug 返回空。
* `src/checks/clean.rs`：跳过 symlink 与含反斜杠/控制字符文件名；`zh`／`.secrets`／`.env` 等保护路径在扫描与删除阶段强制排除；`delete` canonicalize containment 且拒绝 symlink；git 子进程清理环境变量。
* `src/journal_migrate.rs`：暂存目录全量成功后替换、旧文件仅清非新路径；slug/报告路径约束；解析错误 fail-closed；symlink 跳过。
* `src/termbase/tbx.rs`／`write.rs`／`flow.rs`／`grade.rs`／`prescreen.rs`／`tbx_export.rs`／`audit.rs`／`analysis.rs`：`write_atomic` 委托共享实现；写锁覆盖 load→变更→save 全事务且按 token 释放；写错误传播（不再 `let _` 吞掉）。
* `src/qchain.rs`／`checks/baseline_audit.rs`／`checks/term_pool.rs`／`checks/fidelity.rs`／`checks/en_lint.rs`／`checks/math.rs`／`drift_scan.rs`／`merkle.rs`／`summary_sync.rs`／`checks/en_source.rs`／`campaign.rs`／`checks/catalog_network.rs`／`parser.rs`／`phase12.rs`：修复假绿、越界、可触发 panic、O(n²) 与 `--no-write`／`--fetch` 互斥等（详见 ADR-0141）。

## 5 2026-12-30 全仓审计修复（C-01：`sep check` 默认只读）

* `src/checks/terms.rs`：`Options` 增 `write_reports`（默认 `false`）；`run_opts` 仅在 `--write`（CLI `sep check terms --write`）且非注入／非 golden 回放时写 `specs/008-terminology-campaign/results/orig-missing.txt`、`specs/013-person-attribution/results/{person-missing,person-dangling-first,person-terminal-2026-11-26}.{txt,tsv}`、`specs/058-term-full-reextraction/results/term-dangling-first.txt`；`sep check --all` 因走 `terms::run`（默认 false）而全程只读。
* `src/cli/check.rs`：`CheckCommand::Terms` 增 `--write`（默认不写）；其余调用点（`checks/all.rs`、`backfill.rs`、`task.rs`）无需改，保持只读。
* 规则同步：`rules/README.md`、`rules/06-governance.md`、`SECURITY.md` 改为“默认只读、显式 `--write` 才刷新并单独提交”。
* 该行为属本书相对上游 SEP-CN 的本地补丁（上游 `check` 默认写报告）；建议上游化为“`check` 默认只读、`--write` 显式刷新”。
* 同批 C-11：`src/http.rs` 的 `log_record` 写入失败不再 `let _` 静默吞掉，改为 stderr 告警（日志是旁证，不阻断 `sep fetch` 主流程）。
* 2026-12-30 第二批 C-11：`src/qchain.rs` 六轴节点 `tool` 字段由历史 Python 文件名改为真实执行器 `sep audit cite|logic|grammar|register|measure|punct`（六器自 064 T090 起由 Rust 承接，旧值会让下游误报“执行了 Python 脚本”）；`src/sync_guard.rs` 判弃判据由 subject 多重集改为 `git patch-id --stable` 为主判据（同标题不同补丁不再被误判为“未丢”，patch-id 不可得或被冲突解决改写时按标题配对并记入 `rewritten` 供人工复核），`rebase_in_progress` 改用 `git rev-parse --git-path rebase-merge|rebase-apply`（链接工作树下 `.git` 是文件，旧 `root/.git` 探测恒 false）。单测 8→11。
* 2026-12-30 C-12（口径边界，不改代码）：`sep check quotes` 是 SEP-CN 全语料扫描器，覆盖本仓 `.specify/skills`、`rules/adr`、TBX 生成表等支撑目录（实测 120 处直角引号），本书的引号口径由 `thorndike check quotes` 只扫 `zh/` 正文（实测 0 处）承担；两者不是同一判定面，`sep check --all` 因此不会全绿，不得据此判定书籍体例不合规。

## 6 2026-12-31 缓存与清理治理本书适配（ADR-0173／specs/089）

* `src/checks/clean.rs`：保护件分 `REQUIRED_PATHS`（本书存在性锚点：去上游 `html`，增 `rules`／`specs`／`Cargo.toml`）与 `PROTECTED_PATHS`（禁止删除前缀：增 `_sources`／`.specify`）；`SKIP_DIRS` 增 `_sources` 与 `target`（`target` 为 `rules/layout.json` 登记的构建产物目录，归 `run_cache` 分级核算，不再作未登记垃圾报红，避免 CI 构建后 strict 门必红）；`run_cache` 候选补根 `target` 分级子目录（保留 `target/release`）、`en/.mimosa` 与站点缓存／产物，实现此前空转的 `--include-site`；预算按类别去重核算于 `class_budgets`，超预算发 `W_CACHE_OVER_BUDGET` 警告而不自动删除。
* `src/cli/mod.rs`：`--include-target` 帮助文案同步为“保留 target/release 两二进制”。
* `src/checks/all.rs`：注释去掉已不适用本书的 `tools/check_all.py` 引用。
* 该行为属本书相对上游 SEP-CN 的受控本地补丁，再基线时须逐项比对；不得把上游 `html/` 目录假设重新引入本书。

## 7 2026-12-31 第二轮深审、C-13 与 C-14 分区治理（ADR-0175／specs/090）

* `src/termbase/{render,mod,repair}.rs`：`sep termbase render` 增 `--dry-run`（只报告 `target`／`bytes`／`entries`）与 `--out <path>`（另存且不动默认登记册）；`--check`＋`--out` → `E_TB_ARGS` exit 3；新增 `run_opts`（`run` 保留为默认写盘入口），默认行为不变。
* `src/checks/cite.rs`：`--init` manifest 写盘与 `--out` 写盘失败不再 `let _ =` 吞掉，记入 `problems` 并以 `E_WRITE` exit 3；`src/checks/grammar.rs`：`save()` 返回 `Result`，`--init`／`--out` 写失败传播；`src/checks/en_source.rs`：链接缓存写失败改 stderr 告警 `W_LINK_CACHE`（旁证不阻断）。
* `tests/unwrap_ratchet.rs`（新增）：C-14 Tier B 棘轮，非测试区 `.unwrap(` ≤835、`.expect(` ≤50、`panic!` = 0，只许下降。
* `src/clean_policy.rs`：`parse()` 由 `serde_json::from_str(...).expect(...)` 改为 `match`，解析失败时 stderr 输出 `E_CLEAN_POLICY` 并以 `std::process::exit(3)` 退出；保持非测试区 `.expect(` 计数为 50（ADR-0175 棘轮基线），不新增 `unwrap`／`panic!`。
* 上述均属本书受控本地补丁；再基线时逐项比对。

## 8 2027-01-01 整仓再基线至 SEP-CN 当前 HEAD（ADR-0177／specs/091）

* **基线**：SEP-CN `8b7c7707`（2026-12-31 时的 HEAD；上游另在 `sep-core/src/{cli/catalog.rs,lib.rs}` 有未提交改动，与术语库无关，未携入）。原 `9c61660f9` 快照的 69 个本地改动文件以三方合并方式（基准 `f77a9e6`）再基线：上游已采纳的本地补丁以上游实现为准（`write_reports` 默认只读、`atomic_file` 共享原子写、`clean.rs` 策略化、`try_load` fail-closed、`fidelity`／`math`／`math_zh`／`style` 等 fail-closed 判据）。
* **本书独有 / 上游未采纳者逐项回填**：
  * `src/termbase/{render,mod}.rs`：`render --dry-run`／`--out`（C-13）与 `pub use render::{header_of, render_text}`（供 `thorndike termbase sync` 复用）。
  * `src/qchain.rs`：六轴 `tool` 记真实执行器 `sep audit cite|logic|grammar|register|measure|punct`（C-11）。
  * `src/checks/cite.rs`：`--init`／`--out` 写失败记 `E_WRITE` exit 3；`src/checks/grammar.rs`：`save()` 返回 `Result` 并传播写错；`src/checks/en_source.rs`：链接缓存写失败改 stderr 告警 `W_LINK_CACHE`。
  * `src/checks/style.rs`：`run()` 显式路径无任何可检文件时 `EXIT_INPUT_MISSING`（H3 fail-closed）；上游 `existing_empty_directory_is_ok` 与本书口径冲突，已 `#[ignore]`。
  * `src/checks/clean.rs` + `rules/clean-policy.json`：策略文件迁到上游 schema `sep-cn-clean-policy/1`（`adr` 含 `ADR-0147`；`protected_root_dirs` 去掉 `specs`／`rules` 以保住 `specs/**` 垃圾可清理）；两处上游测试按本书策略适配（站点缓存需 `--include-site`；`go_never_deletes_protected_targets` 因受保护路径均在 `skip_dirs` 而 `#[ignore]`）。
  * `src/checks/all.rs`：`gates()` 运行串按本书约定写 `sep check ...`（上游写 `state/sep ...`），测试同步改；合并时去掉重复的 `style` 等五条。
  * `src/summary_sync.rs`：恢复 `slug_initial`（上游改 `letter_s` 后未用，已删）等。
* **拆分模块**：上游把 `task`／`terms`／`stages`／`reassemble` 拆成目录模块，本书旧单文件版删除，采用上游目录版；`tests/unwrap_ratchet.rs` 与本书 `BOOK-ADAPTATION.md` 保留。
* **测试**：依赖 SEP-CN 语料的单元测试 64 项、集成测试 20 项（含上游新增 `e1_l1`／`e2_l3`／`e4_l5`／`e5_pool`／`p02_collision_parity` 等）加回 `#[ignore]`；`unwrap_ratchet` 基线重定 unwrap 951／expect 55／panic! 1（上游 `clean_policy.rs::require_class` 配置不变量）。
* **依赖**：`thorndike-core` 新增 path 依赖 `sep-core`（同 workspace）。
* 结果：`cargo test -p sep-core --lib` 1,625 通过／64 忽略；`cargo test -p thorndike-core` 全绿；`cargo clippy` 通过；`sep termbase check/render --check/check-md` 对 SEP-CN 当前库（terms 11,339／persons 4,960，含 `isolate`）全绿。

## 9 2027-01-01 上游增量追补（SEP-CN 0b7fa4c3 术语库同步）

* 回移上游 `8226fdae`（SEP-028）的 `Kind::source_desc` 文案：术语／人名 TBX 的 `sourceDesc` 统一指向 TBX 本体（`baseline/termbase/terms.tbx`／`persons.tbx`），与随同步更新的 `baseline/termbase/tbx-profile.md` 一致，使 `thorndike termbase sync pull` 重序列化后的两 TBX 与上游逐字节一致。
* 上游同期 `tbx.rs` 的多源语言重复检测与全字段 XML 校验未回移，留待下次整仓再基线逐项比对（不改变当前数据校验结果）。
