# 089 执行日志（只追加）

## 2026-12-31 立项与审计基线

* 方向声明、标准筛查、优化目标／适用范围／验收标准、四件套与试金石落 `spec.md`。
* 逐项台账 `results/2026-12-31-audit-ledger.md`（C-31–C-39、B-01–B-06、D-11–D-15）。
* 既往重审 `results/2026-12-31-prior-audit-rereview.md`（083 48 项＋X 组、001、085–088、ADR-0104/0111/0156/0172、rules/05 R5/R6）。
* 基线度量 `results/2026-12-31-cache-build-metrics.json`；HEAD `989283e`，GitHub CI run `52793821672` 失败于 fb2 缺源。

## 2026-12-31 代码、配置与规则整改

* `thorndike-core/src/fb2.rs`：`render --check` 在无显式 `--registry` 且登记源缺失时返回 `skipped: true`＋`W_FB2_SOURCE_MISSING`；新增 `render_check_skips_when_source_missing_without_writing` 单测（覆盖缺源跳过、显式 `--registry` 仍 `E_INPUT`、补源后完整比对）。
* `sep-core/src/checks/clean.rs`：保护件分 `REQUIRED_PATHS`／`PROTECTED_PATHS`、`SKIP_DIRS` 增 `_sources`／`target`、`run_cache` 25 候选含 `target` 分级子目录、`--include-site` 生效、`class_budgets` 去重核算、`W_CACHE_OVER_BUDGET` 警告；新增 5 单测；`sep-core/BOOK-ADAPTATION.md` §6 登记相对上游的受控偏离。
* `thorndike-core/src/checks/junk.rs` 补齐 `GIT_*` 环境隔离；`sep-core/src/checks/all.rs` 与 `cli/mod.rs` 同步口径。
* `Cargo.toml` 增 `[profile.dev] debug = "line-tables-only"` 与 `[profile.dev.package."*"] debug = 0`；`.github/workflows/ci.yml` 缓存键含 `rustc -V`、增 `cache budget report`（告警）／`clean --check --strict`（硬门）／`clean-build` 周净构作业。
* 文档同步：ADR-0173 与索引、`rules/05/rust-engineering.md` R4.4／R5／R6／R9.3、`rules/05/ci-workflows.md`、`rules/10-standards-clauses.md`、`AGENTS.md`（172 篇）、`CHANGELOG.md`、`DEPENDENCIES.md`、`specs/README.md`。

## 2026-12-31 本地逐项复核清理与复验

* 清理前归档：`results/deletion-review.md`、`results/clean-strict-before.json`、`results/static-audit.json`。
* 按 A+B+C 组执行 `clean-approved.mjs`（71 项，护栏校验 `_sources/`、受跟踪文件、`target/release` 零触碰）；实测释放 **52,057,196,817 字节（48.48 GiB）**，`target/` 51.6 GiB → 1.5 GiB（落回 4 GiB 预算内）；`_sources/` 前后均 **18,716,653,245 字节**，零改动；`state/` 30 天内文件与 `script/` 保留期内文件未动。
* 复验：`check toolchain`、`sep check layout`、`sep clean --check --strict`、`check repo`、`check all` 全 exit 0；`sep clean --cache --json` exit 0 且仅对 `state/` 发 `W_CACHE_OVER_BUDGET`（超 1 GiB 但 0 过期文件，按 R5.4 只告警）；`fb2.matches=true`；`cargo test --locked` 全绿；`RUSTDOCFLAGS=-D warnings cargo doc --no-deps --locked` 与 `cargo deny check` 全绿；覆盖率 `thorndike-core` 91.09%（18,901/20,749）、`sep-core` 73.54%（48,576/66,057）；`thorndike.exe` 5,555,712 B、`sep.exe` 14,349,312 B 均落各自分档预算；`en`／`ru`／`zh` 三条 markdownlint 硬门 0 问题。

## 2026-12-31 提交、推送与 CI 验证

* 四笔中文小步提交并推送 `origin/main`：`f698211`（fb2 缺源跳过）→ `d06acac`（clean.rs 本书适配）→ `b16c4e5`（构建与 CI 缓存治理）→ `3e944dd`（089 台账／既往重审／ADR-0173）。
* GitHub CI run `52822778833`（`3e944dd`）**success**：`Rust quality, tests & coverage`（11m56s，含新增 `Cache budget report`／`Clean strict gate`／`Repository governance checks` 全绿）、`Windows gnullvm`（12m20s，Test 步已由原 HEAD `52793821672` 的失败转为成功）；同提交 `Markdown 格式（只读）` 52822778966、`CodeQL` 52822778882、`OpenSSF Scorecard` 52822778947 均 success。
