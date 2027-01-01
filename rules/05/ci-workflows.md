# CI 工作流清单与运行时基线（本书版）

> 本文件于 2026-12-17 按本书实际重写（ADR-0127），2026-12-18 按 CI 真实化复核更新（ADR-0128），2026-12-19 按三次再基线与 CI 治理增强更新（ADR-0131／ADR-0133），2026-12-20 按四次再基线、`sep-core/` 全量复用与 termbase 门禁迁移更新（ADR-0134／0135／0136），2026-12-21 按安全审计整改更新（ADR-0141），2026-12-27 按工具链铁律更新（ADR-0156：默认 shell 改 pwsh、工具版本升 Bun 1.5.0／markdownlint-cli2 0.25.0、components 加 `llvm-tools`、新增 attestation 与 `check toolchain` 步）；原 SEP-CN 版（`checks.yml` 等 12 个工作流、`sep` 25 门矩阵）仅存于 SEP-CN 仓库，本仓不适用。
> 修改工作流须同步更新本表（`rules/06-governance.md` 变更管理）。工具链铁律（`rules/05/rust-engineering.md` §11）：`defaults.run.shell: pwsh`；action 钉 40 位 SHA；命令位置不出现 MSVC／GNU 工具；`thorndike check toolchain` 判定。

## CI 工作流清单（`.github/`）

| 文件 | 行为 | 触发 |
| ---- | ---- | ---- |
| `.github/workflows/ci.yml` | 单工作流四作业（quality／clean-build／windows-gnullvm／dependency-review；`defaults.run.shell: pwsh`）。**quality**（ubuntu-latest，30 分钟超时）：checkout（`persist-credentials: false`）→ 安装 Rust stable（rustfmt、clippy、**llvm-tools**）→ Cargo 缓存（peeled commit；仅 main 保存）→ **Expose toolchain llvm-tools on PATH**（把 `rustc --print sysroot`／`lib/rustlib/x86_64-unknown-linux-gnu/bin` 的 `llvm-ar` 加入 `$env:GITHUB_PATH`；Linux runner 无 unversioned `llvm-ar`，2026-12-27 首轮 CI 实证）→ **Toolchain attestation**（`rustc -vV`／`cargo -V`／`clang --version`／`llvm-ar --version`）→ `cargo fmt --all -- --check` → `cargo clippy --all-targets --locked -- -D warnings -D unsafe_code` → `cargo build --release --locked` → `cargo test --locked`（两 crate；`sep-core` 59 项依赖 SEP-CN 语料之测试以 `#[ignore]` 标）→ `./target/release/thorndike --json check toolchain` → Setup Bun `1.5.0`（env `BUN_VERSION`）→ `bunx markdownlint-cli2@0.25.0 --config .markdownlint-cli2.jsonc`（env `MARKDOWNLINT_CLI2_VERSION`；默认规则面，只读，**告警级**；2026-12-23 在 0.24.2 上实测基线 **44,068 issues／120 files**（主要为 MD055／MD056 表格式历史债，见 R11 专项）；0.25.0 后基线数以 CI 日志为准）→ `--no-globs "en/**/*.md"`／`ru/**/*.md`／`zh/**/*.md` 三条只读硬门（各 0 issue）→ `cargo doc --no-deps --locked`（`RUSTDOCFLAGS=-D warnings`）→ `cargo deny check` → 覆盖率分 crate 两步：`cargo llvm-cov --locked --workspace --exclude sep-core --ignore-filename-regex 'sep-core' --lcov --output-path target/llvm-cov/thorndike.info --fail-under-lines 90`（thorndike-core ≥90%）与 `cargo llvm-cov --locked -p sep-core --lcov --output-path target/llvm-cov/sep.info --fail-under-lines 60`（sep-core ≥60%）→ 术语／人名门禁六项（`sep --json termbase check --kind terms\|persons --idempotent`、`render --kind terms\|persons --check`、`check-md --kind terms\|persons`）→ `./target/release/sep --json check layout`（2026-12-30 审计 P-02；ADR-0172）→ `./target/release/thorndike --json check repo`。**windows-gnullvm**（windows-latest，45 分钟超时，ADR-0156）：`rustup toolchain install stable-x86_64-pc-windows-gnullvm --profile minimal --component rustfmt --component clippy --component llvm-tools` → PowerShell 下载 llvm-mingw 20261215（`Invoke-WebRequest`），SHA256 `3a8a99a5…a2797`＋字节数 190,743,735 双因子校验，`Expand-Archive` 解包并前置 `bin` 到 `$env:GITHUB_PATH` → rust-cache（键含 gnullvm）→ attestation → fmt／clippy／build release／test → `./target/release/thorndike.exe --json check toolchain`。**dependency-review**（10 分钟超时）：仅 pull request，使用 dependency-review-action（`fail-on-severity: moderate`）。 | push main / pull_request / schedule（周一）/ workflow_dispatch |
| `.github/workflows/codeql.yml`＋`.github/codeql/codeql-config.yml` | CodeQL SAST（ADR-0133）：固定语言矩阵 `actions`＋`rust`（`build-mode: none`；CodeQL 官方确认 Rust 支持 none，生成代码不完整分析属已知限制）；范围限 `.github/workflows`、`thorndike-core`、`sep-core`、`rules`、`specs`（排除 `results/`、`_sources/`、`en/`、`zh/` 等）；只产报告不阻断（分析类白名单）；第三方 action 钉 SHA；矩阵构造脚本改 pwsh（`Add-Content` 写 `$env:GITHUB_OUTPUT`，ADR-0156）。 | push main / pull_request / schedule（周一）/ workflow_dispatch |
| `.github/workflows/scorecard.yml` | OpenSSF Scorecard 仓库安全基线（ADR-0133）：分析类、只产报告不阻断；SARIF artifact 保留 14 天；权限最小化；无 `run:` 步骤（不需 shell 声明）。 | 周一定时 / main push / branch_protection_rule |
| `.github/workflows/links.yml`＋`.github/lychee.toml` | lychee 链接检查（ADR-0133）：范围由 `.github/lychee.toml` 的 `exclude_path` 单点决定（排除 `en/`、`_sources/`、`script/`、`state/`、`target/`、`.zcode/`、`.github/`、`specs/**/results/` 等）；TLS 证书校验开启（`insecure = false`），`accept` 仅接受 2xx 与 429；只报告不阻断（`fail: true`＋`continue-on-error: true`，保留真实退出码供日志查看）；无 `run:` 步骤。 | 定时（每月 15 日 18:00 UTC）＋手动 |
| `.github/workflows/format.yml` | markdownlint 只读作业（ADR-0133；`defaults.run.shell: pwsh`，ADR-0156）：pull_request 用 pwsh 收集改动 Markdown（`git diff --name-only`＋`Where-Object` 排除 `en/` 与禁改区，`Set-Content` 落 `$env:RUNNER_TEMP\lint-files.txt`），以 `bunx markdownlint-cli2@0.25.0` 只读检查（告警级）；push main／workflow_dispatch 只读全量默认规则面与 en／ru／zh 三条硬门；不提供 `--fix` 自动改写 PR（避免机械改写；修复由人工会话执行）。 | pull_request / push main / 手动 |
| `.github/dependabot.yml` | Cargo 依赖与 GitHub Actions 每周一 04:00 UTC 自动升级 PR（每类最多 5 个未合 PR） | weekly |

* **2026-12-31 缓存与清理治理增补（ADR-0173／specs/089）**：`ci.yml` 两处 `rust-cache` 的 `key` 显式含 OS＋`rustc -V`＋`rust-toolchain.toml`／`Cargo.lock` 哈希；同工具链恢复前缀由 action 内建 `restoreKey` 自动生成（2027-01-01 移除不受支持的 `restore-keys` 输入，见 ADR-0183），不跨工具链误命中；quality 作业新增 `sep --json clean --cache --json`（告警级预算报告，超预算发 `W_CACHE_OVER_BUDGET`）、`sep --json clean --check --strict`（硬门，与 `thorndike --json check junk` 双绿）；新增 `clean-build` 作业，仅在定时／手动触发时无缓存净构复验（`cargo clean` 后跑 fmt／clippy／release build／test／`check toolchain`／`sep clean --check --strict`），落实 R5.3。
* **2027-01-01 rust-cache 输入清理（ADR-0183）**：两处 `Swatinem/rust-cache` 移除不受支持的 `restore-keys` 输入（v2.9.3 无此输入，GitHub 仅发“Unexpected input(s)”告警且实际忽略）；同 `rustc -V`／环境哈希恢复前缀由 action 内建 `restoreKey` 提供，缓存键与 R5.2 语义不变。
* **2027-01-01 clean strict gate 适配（ADR-0182）**：`_sources` 保留于 `protected_root_dirs`／`skip_dirs`（防删与跳过），移出 `protected_paths`，不再要求 CI 空检出中存在本地忽略目录；`sep clean --check --strict` 恢复在本仓干净检出通过。
* **2027-01-01 覆盖率口径修复（ADR-0181）**：`thorndike-core` 覆盖率两步命令（quality 与 clean-build）新增 `--ignore-filename-regex 'sep-core'`，排除其 path 依赖 `sep-core` 在 thorndike-core 运行中未执行测试导致的 0% 误计；阈值 90% 与 `sep-core` ≥60% 口径不变；`termbase_sync` 补测后 thorndike-core 行覆盖 91.09%（`termbase_sync.rs` 96.16%）。
* **2026-12-31 工程治理修订（ADR-0174）**：两处缓存键补 profile／target 段（`linux-release-test`／`gnullvm-release-test`）；`cargo-deny`／`cargo-llvm-cov` 改用钉版 `taiki-e/install-action`（v2.91.7，`CARGO_DENY_VERSION`／`CARGO_LLVM_COV_VERSION`），`cargo deny --locked check`；`clean-build` 补齐 `cargo doc --no-deps --locked`、`cargo deny --locked check` 与两 crate 覆盖率（≥90%／≥60%），超时 60 分钟。**同日实施补记**：仓库 Actions 策略为 `allowed_actions: selected`＋`sha_pinning_required=true`，原五项允许模式不含 `taiki-e/install-action`，致工作流编译阶段 `startup_failure`；经用户 2026-12-31 批准，将 `taiki-e/install-action@*` 加入允许模式（SHA pin 仍强制），工作流文件不变。
* `markdownlint` 自 2026-12-17 起纳入 CI（只读；不得对 `en/` 或 `zh/` 运行 `--fix`；配置以根 `.markdownlint-cli2.jsonc` 为准，ADR-0121）。`en/` 只读为硬门（2026-12-21 复测 9 文件 0 issue）；默认规则面对全仓只读为告警级，**2026-12-23 在 0.24.2 上复测基线为 44,068 issues／120 files**（主要为 MD055 表头/分隔管对齐 28,358、MD056 表格列数 14,183、MD060 1,020 等历史表格式债，登记 R11 专项），不得将其表述为“仅继承表格式告警”，也不得新增问题不计数；0.25.0 升版后基线以首次 CI 日志为准。本地实跑入口：`bun run "$HOME/.bun/install/global/node_modules/markdownlint-cli2/markdownlint-cli2-bin.mjs" --config .markdownlint-cli2.jsonc`（本机 `bunx` 包装损坏，直接用 `bun run`，见 2026-12-18 复核）；联网环境可用 `bun x markdownlint-cli2@0.25.0`。
* 第三方 action 白名单（`rules/05/rust-engineering.md` §7，ADR-0128／ADR-0133）：格式类（markdownlint-cli2）、分析类（dependabot、dependency-review、lychee、CodeQL、Scorecard；`dependency-review` 为 PR 阻断式例外，其余只产报告）、构建支持类（actions/checkout、actions/upload-artifact、dtolnay/rust-toolchain、Swatinem/rust-cache、oven-sh/setup-bun、taiki-e/install-action、github/codeql-action）、PDF（weasyprint／mdconv，本书未用）。构建支持类的理由与替代：checkout／toolchain／cache 为 Rust 构建必需（替代为手工 `git`／`rustup`／`sccache`，维护成本更高），setup-bun 仅用于 markdownlint 运行时（替代为固定本地二进制或 `bun x` 联网下载，前者可复现更好），upload-artifact 用于 SARIF 归档（替代为仅日志，丢失结构化告警）。新增 action 须钉 SHA；分析类不默认阻断。
* `check repo` 不含 `_sources/` 底本哈希（CI 无底本）；本地全量用 `thorndike check all`，`sources` 含 8 底本与 50 对校本（58 本口径；`baseline/alt-sources.json`；2026-12-21 经 D-13／ADR-0138 由 43 扩增、经 ADR-0139／0140 复核更正为 57，2026-12-22 经 D-18／ADR-0144 卷 IV 收口为 58）；术语／人名门禁为 `sep termbase` 六项。CI 工具版本钉（`CARGO_DENY_VERSION`／`CARGO_LLVM_COV_VERSION`／`BUN_VERSION`／`MARKDOWNLINT_CLI2_VERSION`）与残余供应链风险见 ADR-0141、`DEPENDENCIES.md`；`check repo` 自 ADR-0156 起含第 8 项 `check toolchain`。

## 运行时基线

* **Rust**：stable（滚动；`rust-toolchain.toml` 只锁 `channel = "stable"` 与 components `rustfmt`／`clippy`／`llvm-tools`，ADR-0109／ADR-0156）；Windows 宿主为 `x86_64-pc-windows-gnullvm`（仓库可移植，本机以 `rustup override` 选择；CI 的 quality 作业为 `ubuntu-latest` 的 `x86_64-unknown-linux-gnu`，`windows-gnullvm` 作业为 `windows-latest` 的 gnullvm 宿主）；crate 级 `#![forbid(unsafe_code)]`，workspace `unsafe_code = "forbid"`，CI `-D unsafe_code`；`[build] warnings = "deny"`（本地构建 lint 警告即错，与 CI `-D warnings` 对齐）。
* **LLVM 原生构建（ADR-0156；`rules/05/rust-engineering.md` §11）**：`.cargo/config.toml` 入库——Windows `linker = "x86_64-w64-mingw32-clang"`（llvm-mingw 驱动，`llvm-ar` 归档，`CMAKE_GENERATOR = "Ninja"`，`AWS_LC_SYS_PREBUILT_NASM = "1"`）；Linux `linker = "clang"`（rustc 1.90+ 默认 lld）；`[env]` 两目标 `CC`／`CXX`／`AR` 均为 LLVM（clang／clang++／llvm-ar）。CI 的 `ubuntu-latest`（24.04）预装 clang 16／17／18（默认 18）与 PowerShell 7.6.10，故 pwsh 默认 shell 可用。
* **Bun**：仅作 markdownlint 运行时（`markdownlint-cli2@0.25.0`，Bun `1.5.0`）；不是应用运行时。CI 以 `bunx` 联网解析包（残余供应链风险见 ADR-0141）。
* **无 Python / Node.js 应用运行时依赖**：`script/`、`state/` 为本地草稿与运行态（gitignore，不入库、不入 CI）。
* **覆盖率**：CI 行覆盖率门禁分 crate：`thorndike-core` ≥90%（统计命令以 `--ignore-filename-regex 'sep-core'` 排除 path 依赖文件，ADR-0181）；`sep-core` 按其上游 `rust.yml` 口径 ≥60%（`cargo llvm-cov` 两步，见下表）；`llvm-tools` 组件随工具链同版（23.1.8-rust-1.101.0-stable），输出 `target/llvm-cov/{thorndike,sep}.info`（不落根目录、不上传工件；实测数值以 CI 日志为准，不在本表复制）。2026-12-20 起 `sep-core/` 为完全独立副本（ADR-0134）。
* **术语／人名门禁**：六项 `sep termbase`（`check --idempotent`、`render --check`、`check-md`，各 terms／persons）替代旧 `thorndike termbase check`（ADR-0135）；两登记册为渲染装配产物，引号检查豁免（`thorndike check quotes`）。

## 门禁清单（本地复现与 CI 对照）

> 本地与 CI 并非逐项同集：`termbase` 六项已同时纳入；`sources`（8 底本＋50 对校本＝58）只在有 `_sources/` 的本地运行；`dependency-review` 只在 PR 运行；覆盖率分 crate 阈值（thorndike-core 90%／sep-core 60%）；`check toolchain` 的活体宿主判定本地须在 gnullvm 宿主下运行（否则 `E_TOOLCHAIN_HOST`，预期行为）。

| 命令 | 说明 |
| ---- | ---- |
| `cargo fmt --all -- --check` | 格式 |
| `cargo clippy --all-targets --locked -- -D warnings -D unsafe_code` | lint（禁 unsafe） |
| `cargo build --release --locked` | release 构建（含 `thorndike` 与 `sep` 两二进制） |
| `cargo test --locked` | 单元测试与 CLI 集成测试（thorndike-core 含真实仓库 `check repo`；sep-core 59 项 SEP-CN 语料测试 `#[ignore]`） |
| `cargo doc --no-deps --locked`（`RUSTDOCFLAGS=-D warnings`） | 文档 |
| `cargo deny check` | 依赖 advisories / bans / licenses / sources（`deny.toml` targets 仅 linux-gnu 与 windows-gnullvm） |
| `cargo llvm-cov --locked --workspace --exclude sep-core --ignore-filename-regex 'sep-core' --lcov --output-path target/llvm-cov/thorndike.info --fail-under-lines 90` | 行覆盖率（thorndike-core ≥90%） |
| `cargo llvm-cov --locked -p sep-core --lcov --output-path target/llvm-cov/sep.info --fail-under-lines 60` | 行覆盖率（sep-core ≥60%，上游口径） |
| `bun run "$HOME/.bun/install/global/node_modules/markdownlint-cli2/markdownlint-cli2-bin.mjs" --config .markdownlint-cli2.jsonc` | 默认规则面只读（告警基线 44,068/120（0.24.2，2026-12-23）；R11 专项） |
| `bun run "$HOME/.bun/install/global/node_modules/markdownlint-cli2/markdownlint-cli2-bin.mjs" --config .markdownlint-cli2.jsonc --no-globs "en/**/*.md"` | en 只读硬门（9/0；`--no-globs` 忽略配置 globs，位置 glob 仅选 en） |
| `./target/release/sep --json termbase check --kind terms\|persons --idempotent` | TBX 机器载体验证（幂等） |
| `./target/release/sep --json termbase render --kind terms\|persons --check` | 两登记册渲染一致性 |
| `./target/release/sep --json termbase check-md --kind terms\|persons` | 两登记册生成头与渲染一致性 |
| `./target/release/thorndike --json check toolchain` | 工具链铁律门禁（活体宿主＋配置＋工作流＋deny；ADR-0156） |
| `cargo run --locked --release -- check repo` | 仓库门禁（项数以 `check repo --json` 为准，不含底本哈希） |
| `./target/release/sep --json check layout` | `rules/layout.json` ≡ `rules/01` 目录表、入库容器 index／豁免、specs 子项准入（ADR-0172；本地同命令可直接复跑） |
| `./target/release/sep --json clean --cache --json` | 缓存分类预算报告（adr-0111／0173；超预算只告警 `W_CACHE_OVER_BUDGET`） |
| `./target/release/sep --json clean --check --strict` | 临时物与保护件硬门（R6.4；与 `thorndike check junk` 双绿） |
| `cargo run --locked --release -- check all` | 本地全量（需 `_sources/` 底本与对校本在位） |

* 二进制、`target/`、`_sources/`、`state/`、`script/` 不得入库（`.gitignore`）；CI 无 bin 入库断言（可另立）但 `check junk` 以 `rules/layout.json` 为单一源核查根目录。
* 门禁失败定位：按上表命令本地复现；退出码语义见 `thorndike-core/README.md`。CI 与本地差异见上表前注（不是“完全同集”）。
* CI 工作流本身曾因 YAML 语法错误而三次 0 job（2026-12-17，ADR-0128）；修改后须观察一次真实 GitHub run（job 数、每步退出码、pwsh 脚本行为）。YAML 缩进与 PowerShell 语法应在提交前自查（不使用 Python；PowerShell 可用 `[scriptblock]::Create()` 预检脚本块语法），并跑 `thorndike --json check toolchain` 过静态门禁。
