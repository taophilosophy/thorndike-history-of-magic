# CI 工作流清单与运行时基线（本书版）

> 本文件于 2026-12-17 按本书实际重写（ADR-0127）；原 SEP-CN 版（`checks.yml` 等 12 个工作流、`sep` 25 门矩阵）仅存于 SEP-CN 仓库，本仓不适用。
> 修改工作流须同步更新本表（`rules/06-governance.md` 变更管理）。

## CI 工作流清单（`.github/`）

| 文件 | 行为 | 触发 |
| ---- | ---- | ---- |
| `.github/workflows/ci.yml` | 单工作流两作业。**quality**：checkout → 安装 Rust stable（rustfmt、clippy、llvm-tools-preview）→ Cargo 缓存 → `cargo fmt --all -- --check` → `cargo clippy --all-targets --locked -- -D warnings -D unsafe_code` → `cargo build --release --locked` → `cargo test --locked` → Setup Bun → `bunx markdownlint-cli2@0.24.2 --config .markdownlint-cli2.jsonc`（默认规则面，只读，**告警级**：继承规则与 reference 存量表格式告警不阻断，ADR-0121 原口径）→ 同命令加 `--no-globs "en/**/*.md"`（en 只读，**硬门**：2026-12-17 实测 9 文件 0 issue）→ `cargo doc --no-deps --locked`（`RUSTDOCFLAGS=-D warnings`）→ `cargo deny check` → `cargo llvm-cov --locked --workspace --lcov --output-path lcov.info --fail-under-lines 90` → `./target/release/thorndike --json check repo`。**dependency-review**：仅 pull request，使用 dependency-review-action（`fail-on-severity: moderate`）。 | push main / pull_request / schedule（周一）/ workflow_dispatch |
| `.github/dependabot.yml` | Cargo 依赖与 GitHub Actions 每周一 04:00 UTC 自动升级 PR（每类最多 5 个未合 PR） | weekly |

* `markdownlint` 自 2026-12-17 起纳入 CI（只读；不得对 `en/` 或 `zh/` 运行 `--fix`；配置以根 `.markdownlint-cli2.jsonc` 为准，ADR-0121）。`en/` 只读为硬门（实测 9 文件 0 issue）；默认规则面对全仓只读为告警级（继承 `rules/reference` 与 ADR 存量有 MD060 表格式告警，非本轮新增；不阻断）。不通过项由转写者或格式补丁修复，不得关闭规则。本地实跑入口：`bun run "$HOME/.bun/install/global/node_modules/markdownlint-cli2/markdownlint-cli2-bin.mjs" --config .markdownlint-cli2.jsonc`（本机 `bunx` 包装损坏，直接用 `bun run`，见 2026-12-17 复核）。
* 第三方 action 白名单（`rules/05/rust-engineering.md` §7）：格式类（markdownlint、autocorrect、md-padding）、分析类（dependabot、dependency-review）、构建类（checkout、rust-toolchain、rust-cache、setup-bun）；新增须钉 SHA。
* `check repo` 不含 `_sources/` 底本哈希（CI 无底本）；本地全量用 `thorndike check all`，`sources` 含 8 底本与 35 对校本（`baseline/alt-sources.json`）。

## 运行时基线

* **Rust**：stable（滚动；`rust-toolchain.toml`）；crate 级 `#![forbid(unsafe_code)]`，workspace `unsafe_code = "forbid"`，CI `-D unsafe_code`。
* **Bun**：仅作 markdownlint 运行时（`markdownlint-cli2@0.24.2`）；不是应用运行时。
* **无 Python / Node.js 应用运行时依赖**：`script/`、`state/` 为本地草稿与运行态（gitignore，不入库、不入 CI）。
* **覆盖率**：CI 行覆盖率门禁 ≥90%（`cargo llvm-cov`）；实测数值以 CI 工件为准，不在本表复制。

## 门禁清单（本地复现与 CI 同口径）

| 命令 | 说明 |
| ---- | ---- |
| `cargo fmt --all -- --check` | 格式 |
| `cargo clippy --all-targets --locked -- -D warnings -D unsafe_code` | lint（禁 unsafe） |
| `cargo build --release --locked` | release 构建 |
| `cargo test --locked` | 单元测试与 CLI 集成测试（含真实仓库 `check repo`） |
| `cargo doc --no-deps --locked`（`RUSTDOCFLAGS=-D warnings`） | 文档 |
| `cargo deny check` | 依赖 advisories / bans / licenses / sources |
| `cargo llvm-cov --locked --workspace --summary-only` | 行覆盖率（≥90%） |
| `bunx markdownlint-cli2 --config .markdownlint-cli2.jsonc` | 默认规则面只读 |
| `bunx markdownlint-cli2 --config .markdownlint-cli2.jsonc --no-globs "en/**/*.md"` | en 只读 |
| `cargo run --locked --release -- check repo` | 仓库门禁（不含底本哈希） |
| `cargo run --locked --release -- check all` | 本地全量（需 `_sources/` 底本与对校本在位） |
| `cargo run --locked --release -- termbase check` | TBX 机器载体验证（两登记册为渲染产物） |

* 二进制、`target/`、`_sources/`、`state/`、`script/` 不得入库（`.gitignore`）；CI 无 bin 入库断言（可另立）但 `check junk` 以 `rules/layout.json` 为单一源核查根目录。
* 门禁失败定位：按上表命令本地复现；退出码语义见 `thorndike-core/README.md`。不存在“CI 比本地多查一项”。
