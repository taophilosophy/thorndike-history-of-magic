# sep-core 本书适配记录（ADR-0134）

本文件记录本书对 SEP-CN `sep-core` 完全独立副本（commit `9c61660f9`，BSD-2-Clause，归属见 `NOTICE`）所做的**最小适配**与遗留差异。

## 1 采用方式

* 161 个跟踪文件原样复制（`src/` 144、`tests/` 16、`Cargo.toml`、`README.md`、`SUPPLY-CHAIN.md`），无 SEP-CN 路径依赖。
* 与 `thorndike-core` 同属一个 workspace；依赖与 `deny.toml` 在根级并集（ADR-0134）。
* 未改动任何实现逻辑（`src` 仅加 `#[ignore]` 属性，见 §2）。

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

其余测试全绿（本书 2026-12-20 实测：sep-core 1,174 通过／59 忽略；thorndike-core 104 通过）。

## 3 尚未适配／预期不适用

* `sep check --all`／`--list-gates` 的 28 门中依赖 `html/`、`yuanwen/`、`baseline/entries.json`、`baseline/catalog.json`、`zh/mu-lu-s.md`、`tools/`、`specs/005` 等的门禁在本书没有对应语料，属不适用或待适配；本书门禁仍以 `thorndike check repo` 为准（见 `specs/081` 沙盘报告）。
* `sep fetch`／`compare`／`assemble`／`campaign`／`sync`／`clean`／`golden` 等 SEP-CN 抓取与转换链命令不适用本书（`rules/00` §8.3）。
* 上游 `sep-core/tests/{e2_l3,e4_l5}.rs`（`4ac0430e8` 新增，依赖 073 `results/`）未携入。
