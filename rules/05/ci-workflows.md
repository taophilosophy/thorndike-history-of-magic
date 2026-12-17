# CI 工作流清单与运行时基线（本书版）

> 本文件于 2026-12-17 按本书实际重写（ADR-0127），2026-12-18 按 CI 真实化复核更新（ADR-0128）；原 SEP-CN 版（`checks.yml` 等 12 个工作流、`sep` 25 门矩阵）仅存于 SEP-CN 仓库，本仓不适用。
> 修改工作流须同步更新本表（`rules/06-governance.md` 变更管理）。

## CI 工作流清单（`.github/`）

| 文件 | 行为 | 触发 |
| ---- | ---- | ---- |
| `.github/workflows/ci.yml` | 单工作流两作业。**quality**（30 分钟超时）：checkout（`persist-credentials: false`）→ 安装 Rust stable（rustfmt、clippy、llvm-tools-preview）→ Cargo 缓存（peeled commit；仅 main 保存）→ `cargo fmt --all -- --check` → `cargo clippy --all-targets --locked -- -D warnings -D unsafe_code` → `cargo build --release --locked` → `cargo test --locked` → Setup Bun 1.4.5 → `bunx markdownlint-cli2@0.24.2 --config .markdownlint-cli2.jsonc`（默认规则面，只读，**告警级**；2026-12-18 基线 712 issues／102 files，含本轮新增与历史债）→ 同命令加 `--no-globs "en/**/*.md"`（en 只读，**硬门**：2026-12-18 实测 9 文件 0 issue）→ `cargo doc --no-deps --locked`（`RUSTDOCFLAGS=-D warnings`）→ `cargo deny check` → `cargo llvm-cov --locked --workspace --lcov --output-path target/llvm-cov/lcov.info --fail-under-lines 90` → `./target/release/thorndike --json termbase check` → `./target/release/thorndike --json check repo`。**dependency-review**（10 分钟超时）：仅 pull request，使用 dependency-review-action（`fail-on-severity: moderate`）。 | push main / pull_request / schedule（周一）/ workflow_dispatch |
| `.github/dependabot.yml` | Cargo 依赖与 GitHub Actions 每周一 04:00 UTC 自动升级 PR（每类最多 5 个未合 PR） | weekly |

* `markdownlint` 自 2026-12-17 起纳入 CI（只读；不得对 `en/` 或 `zh/` 运行 `--fix`；配置以根 `.markdownlint-cli2.jsonc` 为准，ADR-0121）。`en/` 只读为硬门（实测 9 文件 0 issue）；默认规则面对全仓只读为告警级，**2026-12-18 基线为 712 issues／102 files**（含 `specs/060` 新文档、生成登记册与历史规则债），不得将其表述为“仅继承表格式告警”，也不得新增问题不计数。本地实跑入口：`bun run "$HOME/.bun/install/global/node_modules/markdownlint-cli2/markdownlint-cli2-bin.mjs" --config .markdownlint-cli2.jsonc`（本机 `bunx` 包装损坏，直接用 `bun run`，见 2026-12-18 复核）；联网环境可用 `bun x markdownlint-cli2@0.24.2`。
* 第三方 action 白名单（`rules/05/rust-engineering.md` §7，ADR-0128）：格式类（markdownlint、autocorrect、md-padding）、分析类（dependabot、dependency-review；dependency-review 为 PR 阻断式例外）、构建支持类（actions/checkout、dtolnay/rust-toolchain、Swatinem/rust-cache、oven-sh/setup-bun）、PDF（weasyprint／mdconv，本书未用）。构建支持类的理由与替代：checkout／toolchain／cache 为 Rust 构建必需（替代为手工 `git`／`rustup`／`sccache`，维护成本更高），setup-bun 仅用于 markdownlint 运行时（替代为固定本地二进制或 `bun x` 联网下载，前者可复现更好）。新增 action 须钉 SHA；分析类不默认阻断。
* `check repo` 不含 `_sources/` 底本哈希（CI 无底本）；本地全量用 `thorndike check all`，`sources` 含 8 底本与 35 对校本（`baseline/alt-sources.json`）；`termbase check` 已入 CI 与本地门禁。

## 运行时基线

* **Rust**：stable（滚动；`rust-toolchain.toml`）；crate 级 `#![forbid(unsafe_code)]`，workspace `unsafe_code = "forbid"`，CI `-D unsafe_code`。
* **Bun**：仅作 markdownlint 运行时（`markdownlint-cli2@0.24.2`）；不是应用运行时。
* **无 Python / Node.js 应用运行时依赖**：`script/`、`state/` 为本地草稿与运行态（gitignore，不入库、不入 CI）。
* **覆盖率**：CI 行覆盖率门禁 ≥90%（`cargo llvm-cov --fail-under-lines 90`）；输出 `target/llvm-cov/lcov.info`（不落根目录、不上传工件；实测数值以 CI 日志为准，不在本表复制）。

## 门禁清单（本地复现与 CI 对照）

> 本地与 CI 并非逐项同集：`termbase check` 已同时纳入；`sources`（8 底本＋35 对校本）只在有 `_sources/` 的本地运行；`dependency-review` 只在 PR 运行；覆盖率本地与 CI 均带 90% 阈值。

| 命令 | 说明 |
| ---- | ---- |
| `cargo fmt --all -- --check` | 格式 |
| `cargo clippy --all-targets --locked -- -D warnings -D unsafe_code` | lint（禁 unsafe） |
| `cargo build --release --locked` | release 构建 |
| `cargo test --locked` | 单元测试与 CLI 集成测试（含真实仓库 `check repo`） |
| `cargo doc --no-deps --locked`（`RUSTDOCFLAGS=-D warnings`） | 文档 |
| `cargo deny check` | 依赖 advisories / bans / licenses / sources |
| `cargo llvm-cov --locked --workspace --summary-only --fail-under-lines 90` | 行覆盖率（≥90%） |
| `bun run "$HOME/.bun/install/global/node_modules/markdownlint-cli2/markdownlint-cli2-bin.mjs" --config .markdownlint-cli2.jsonc` | 默认规则面只读（告警基线 712/102） |
| `bun run "$HOME/.bun/install/global/node_modules/markdownlint-cli2/markdownlint-cli2-bin.mjs" --config .markdownlint-cli2.jsonc --no-globs "en/**/*.md"` | en 只读硬门（9/0） |
| `cargo run --locked --release -- termbase check` | TBX 机器载体验证（两登记册为渲染产物；CI 同跑） |
| `cargo run --locked --release -- check repo` | 仓库门禁（不含底本哈希） |
| `cargo run --locked --release -- check all` | 本地全量（需 `_sources/` 底本与对校本在位） |

* 二进制、`target/`、`_sources/`、`state/`、`script/` 不得入库（`.gitignore`）；CI 无 bin 入库断言（可另立）但 `check junk` 以 `rules/layout.json` 为单一源核查根目录。
* 门禁失败定位：按上表命令本地复现；退出码语义见 `thorndike-core/README.md`。CI 与本地差异见上表前注（不是“完全同集”）。
* CI 工作流本身曾因 YAML 语法错误而三次 0 job（2026-12-17，ADR-0128）；修改后须先以 `python -I -c "import yaml; yaml.safe_load(open(...))"` 或等价方式校验 YAML，并观察一次真实 GitHub run。
