# Rust 工程治理（070 W6）

- 状态：accepted（2026-12-03）
- 上位：宪法、`rules/`、ADR-0102（全量 Rust）、0104／0111（缓存与产物）、0107（CI 全 Rust）、0108–0111
- 适用：`sep-core`、根 `Cargo.toml`／`Cargo.lock`／`rust-toolchain.toml`／`deny.toml`、`.github/workflows`、本地长期脚本与发布链
- 单一 owner：本文件是 Rust 工程约束的**唯一正文**；其他文件只引用，不复制条文。预算数值的唯一正文是 ADR-0111 表 1；标准登记的唯一正文是 `rules/standards.json`。
- 助动词：应／不应＝要求；宜／不宜＝推荐，偏离须留痕；可＝允许。

> **本书适配注（ADR-0128／ADR-0131，2026-12-19；ADR-0156，2026-12-27）**：本文件正文继承自 SEP-CN（三次再基线 HEAD `46d855e93`）。本书实际工程为 `thorndike-core/`（二进制 `thorndike`）；正文中的 `sep-core`／`sep` 读作对应物；`sep golden`／`sep clean`／`sep sync` 等子命令**已在 `sep-core/` 实现**（2026-12-25 二进制实测），按 `rules/00-book-project.md` §8.3 读作**本书不适用**而非“未实现”。第七条“CI 第三方白名单”按 ADR-0128 增补构建支持四 action；第六条“清理”的 `sep clean` 可用但不入本书门禁。**§11 工具链铁律（ADR-0156）为本书新增，优先于继承正文中与 LLVM 原生冲突的表述**（如 R2.3 的 MSVC `/Brepro` 句已改）。

## 1 结构

**R1.1** `sep-core` 应是根 workspace 成员；根 `Cargo.toml` 统一 `[workspace.dependencies]`、`[workspace.lints]`、`[profile.*]`。
**R1.2** 可执行入口应是薄 `src/bin/sep.rs`；判据与可测 API 应在 `src/lib.rs`；`main.rs` 不应承载命令枚举，行数应 ≤300。
**R1.3** CLI 命令宜按域拆到 `src/cli/{check,fetch,term,catalog,journal,ops}.rs`；命令名、参数、退出码与 JSON envelope 在拆分前后应保持不变。
**R1.4** 公共 API 默认 `pub(crate)`；只有测试、黄金回放与外部调用需要的类型用 `pub`。
- owner：`rules/05/rust-engineering.md` §1；判定器：`cargo metadata --no-deps`、`rg 'pub enum Command'`、`wc -l`；偏离出口：ADR。

## 2 工具链与可复现

**R2.1** 工具链应滚动 latest stable；不应钉具体版本，不应承诺 MSRV。`rust-version` 不应作为兼容承诺。
**R2.2** release note、SBOM 与 provenance 应记录 `rustc -V`、`cargo -V`、host triple。
**R2.3** 可复现口径应限定为同一 `rustc` 版本内两次净构字节一致；跨版本不承诺。Windows 通道链接器为 lld（llvm-mingw 驱动），lld 默认确定性输出、不写时间戳，**不应设 `/Brepro`**（R11）；release 应设 `[profile.release] trim-paths = "object"`（Cargo 1.101，RFC 3127）脱敏内嵌路径；构建宜以 `--remap-path-prefix` 与 `SOURCE_DATE_EPOCH` 辅助复核。
**R2.4** stable 升级导致构建失败时，应按“工具链漂移”事件登记：升级前后 `rustc -V`、失败命令、最小复现、处置；不应静默回退。
- owner：§2；判定器：`rustc -V`、两次净构 SHA-256、`results/t065-reproducibility.md`；偏离出口：漂移事件记录。

## 3 依赖与供应链

**R3.1** 直接依赖应逐项登记在 `DEPENDENCIES.md`：用途、许可证、替代方案、体积／编译影响；新增依赖同提交更新。
**R3.2** `cargo deny check` 应为硬门；`multiple-versions` 应为 `deny`（例外须白名单与理由）；`wildcards`、`unknown-registry`、`unknown-git` 应为 `deny`。
**R3.3** `Cargo.lock` 应入库；CI 应一律 `--locked`；锁文件升级应独立提交，并复跑测试、黄金、clippy、deny。
**R3.4** release 应生成 SPDX 3.0.1 SBOM、GitHub attestation provenance 与 SHA-256 checksums；不应使用 CycloneDX 或 cosign。
**R3.5** 不应声称 SPDX 3.0.x 已获 ISO 编号；ISO/IEC 5962:2021 对应 SPDX 2.2.1，Ed.2（SPDX 3.0）发布后另评。
- owner：§3；判定器：`cargo deny check`、`cargo tree -d`、release 附件、`rules/standards.json` C68／C69；偏离出口：ADR。

## 4 构建与测试门

**R4.1** CI 应跑 `cargo fmt --all -- --check`、`cargo build --release --locked`、`cargo test --locked`、`cargo clippy --all-targets --locked -- -D warnings -D unsafe_code`、`cargo doc --no-deps`（`RUSTDOCFLAGS=-D warnings`）。
**R4.2** `unsafe` 应一律禁止；crate 级 `#![forbid(unsafe_code)]`、`[workspace.lints.rust] unsafe_code = "forbid"` 与 CI 的 `-D unsafe_code` 应同时存在。
**R4.3** 行为变更应先有黄金／差分／性质测试；`sep golden --all` 应为 31/31 或在变更说明中逐项登记。
**R4.4** release 二进制按 crate 分档预算（ADR-0173）：`thorndike` ≤10 MB、`sep` ≤16 MB（含完整上游命令面）；超出应以 `cargo bloat` 报告并给出裁剪方案，不应静默放宽预算。
- owner：§4；判定器：Rust CI、`cargo bloat --release --crates`、`specs/089-cache-build-cleanup-optimization/results/2026-12-31-cache-build-metrics.json`；偏离出口：ADR。

## 5 缓存

**R5.1** 缓存应按 ADR-0111 表 1、ADR-0173 本书落点与 `rules/clean-policy.json`（唯一机器事实源，ADR-0174）分类；每类应有路径、所有者、默认动作、预算、保留期、保护级、失效条件；预算按类别去重核算于 `class_budgets`（`rust-build` 合计 4 GiB，含根 `target` 各子目录，保留 `target/release`）。
**R5.2** CI 缓存键应含 OS＋`rustc -V`＋`Cargo.lock` 哈希＋profile／target；不应缓存整仓 `target`；`restore-keys` 不应跨工具链误命中。
**R5.3** 应每周做一次净构复验（无缓存作业清 `target` 跑全门：fmt／clippy／release build／test／doc／deny／覆盖率／`check toolchain`／`sep clean --check --strict`，见 `.github/workflows/ci.yml` 的 `clean-build`）；连续 4 周无“缓存假绿”才可宣称稳定。
**R5.4** 超预算应只告警（`W_CACHE_OVER_BUDGET`）并写报告；不应自动删除；`--go` 应显式。
- owner：§5；判定器：`sep clean --cache --json`、CI job summary、`specs/089-cache-build-cleanup-optimization/spec.md` §3.1；偏离出口：ADR-0111、ADR-0173。

## 6 清理

**R6.1** `sep clean --cache` 应默认干跑；`--go` 才删除；应覆盖构建、测试、运行报告、会话草稿、工具缓存、站点缓存／产物、Python 缓存与 CI 工件；`--include-site` 对站点候选生效；分类、预算、保留期、保护名单以 `rules/clean-policy.json` 为唯一事实源（`sep-core/src/clean_policy.rs` 编译期嵌入，单测校验与磁盘一致）。
**R6.2** `.secrets/`、`.env`、`en/`、`zh/`、`baseline/`、`_sources/`、`.specify/` 应受保护；`REQUIRED_PATHS` 按本书实际存在性核验（不含上游 `html/`）；符号链接目标、仓外路径、未登记目录应拒绝。
**R6.3** 删除前应输出 path／files／bytes／budget／over_budget／retention／eligible／reason；失败应逐项报告，不应静默跳过。
**R6.4** `check junk` 与 `sep clean --check --strict` 应双绿，后者并入 CI 硬门（ADR-0173）；根目录白名单变更应同提交更新 `rules/layout.json` 与 `rules/01` 表。
- owner：§6；判定器：`sep clean --cache --json`、`sep clean --check --strict`、`sep check junk`、`specs/089-cache-build-cleanup-optimization/spec.md` §3.3；偏离出口：ADR-0111、ADR-0173。

## 7 CI 第三方白名单

**R7.1** 白名单分四类：格式（markdownlint-cli2／autocorrect／md-padding）、分析（lychee／CodeQL／Scorecard；含 `lycheeverse/lychee-action`、`github/codeql-action`、`ossf/scorecard-action`）、**构建支持（actions/checkout／actions/upload-artifact／dtolnay/rust-toolchain／Swatinem/rust-cache／oven-sh/setup-bun／taiki-e/install-action，ADR-0128／ADR-0133／ADR-0174）**、PDF（weasyprint／mdconv）。每项应在 `rules/05/ci-workflows.md` 注明理由与替代方案。
**R7.2** 白名单外不应出现 `setup-python`、以 `python` 直接调用 `tools/` 下脚本或内联 Python；`create-pdf.yml` 按 2026-12-03 裁定豁免。
**R7.3** `Auto-Assign` 与 GitHub 平台 action 不占白名单名额，但不应承载门禁判据；`cargo-deny-action` 应改直跑 `cargo deny` 或显式钉版并说明。`dependency-review` 的 PR 阻断为 ADR-0128 登记的例外。
**R7.4** 新增第三方 action 应钉 SHA；分析类只产报告，不阻断，除非另立 ADR（`dependency-review` 的 `fail-on-severity: moderate` 例外见 ADR-0128）。
- owner：§7；判定器：`rg 'setup-python|python\s+tools/|python3 -c' .github/workflows`、工作流 diff；偏离出口：ADR。

## 8 脚本分层

**R8.1** 脚本分四层：Tier A＝`rules/05/tools.md` 登记的非废弃长期工具；Tier B＝CI 直接调用脚本；Tier C＝`specs/**/bin` 一次性战役脚本；Tier D＝`script/` 本地草稿。
**R8.2** Tier A＋B 应全部由 `sep` 承担；Tier C 应分类留档，仍被文档调用者升 Tier B；Tier D 不应迁移，按清理策略处置。
**R8.3** 每件迁移应以 Python 为 oracle 做逐字节／逐字段 parity，过 ≥3 件试金石，补 Rust 单测，删 Python，更新 `rules/05/tools.md` 与 `tool-inventory.json`。
**R8.4** 目标态 `git ls-files 'tools/*.py'` 应为空；原 `unittest` 子进程门不应作为门禁（已随 ADR-0126 移除，代以 `sep check python-zero`）；禁止新增 Python 脚本——`tools/**/*.py` 出现即红、`specs/**/*.py` 必须 ⊆ 冻结清单、活跃文档不得出现 Python 调用；冻结清单生成／校验由 Rust `sep audit py-manifest [--write]` 承担；`pyproject.toml`／`uv.lock`／`tools/__init__.py` 应退役（前二者已删）。本书无 `tools/` 目录；新增 Python 工具一律不允许（`script/` 本地草稿不入库、不属仓库工具）。
- owner：§8；判定器：`git ls-files 'tools/*.py'`、`sep check --list-gates`、`results/tool-inventory.json`；偏离出口：ADR。

## 9 标准对标

**R9.1** 标准采用“条款级对标，不认证”（Q3 裁 A）；不应声称 ISO／GB 认证或等级保护测评。
**R9.2** 标准号、版本、现行状态应按 `rules/03` 核证后写入 `rules/standards.json`；未核证只写“候选”。
**R9.3** 软件工程与供应链标准的条款承接、证据与缺口见 `specs/089-cache-build-cleanup-optimization/spec.md` §1 与 `results/2026-12-31-audit-ledger.md`（继承 SEP-CN 的 `specs/070-full-rust-migration/results/*.md` 路径在本书不存在，按 `rules/00` §8 读作参照）；ISO/IEC 25010 仅用于 `sep-core` 工具质量，不用于译文质量。
- owner：§9；判定器：`sep check standards`、`sep check standards-table --check`；偏离出口：`rules/standards.json` 的 `deviations`／`not_adopted`。

## 10 证据与偏离

**R10.1** 每个 Rust 任务开工应钉 commit、`rustc -V`、`cargo -V`、`Cargo.lock` SHA-256、target triple、日期；完成应独立复算。
**R10.2** 新工具、新缓存、新发布链应先过 ≥3 件试金石；样本不过即停，记录替代方案。
**R10.3** 返工应按 R1 验收缺口／R2 手段先行／R3 基准漂移／R4 写入路径脱核／R5 证据推演登记；同一成因二次发案应升级防线。
**R10.4** 本文件的修订应经 ADR；新增 `rules/12` 须 ADR；不应在多个文件复制同一约束正文。
- owner：§10；判定器：`results/<task>-baseline.md`、ADR、独立复算记录；偏离出口：ADR。

## 11 工具链铁律（LLVM 原生、淘汰 MSVC 通道、禁 GNU；ADR-0156）

**R11.1（LLVM 原生）** Windows 构建链全部环节应只用 LLVM 系列工具：rustc 宿主与目标为 `x86_64-pc-windows-gnullvm`（宿主三元组应属 LLVM 原生宿主集：`*-windows-gnullvm`、`*-linux-gnu`、`*-linux-musl`、`*-apple-darwin`）；C／C++ 依赖编译器应取 llvm-mingw 带前缀驱动（`x86_64-w64-mingw32-clang`／`clang++`），链接器应取 llvm-mingw 驱动（lld），归档器应为 `llvm-ar`，构建驱动应为 `Ninja`。不应引入任何 GNU 构建工具（gcc／g++／ld／binutils／GNU Make）。
**R11.2（淘汰 MSVC 工具链通道）** `.cargo/config.toml` 不应设 `*-windows-msvc`／`*-windows-gnu` 目标段；不应出现 `cl.exe`／`link.exe`／`lib.exe`／`MSBuild`／`nmake`／`vcvars*`／`dumpbin`／`clang-cl`／`lld-link` 或无歧义的 GNU 工具名。**库不是工具链**：取值含路径分隔符的载荷标识（如厂商预编译库目录名 `*-msvc`）不是目标配置，应放过。
**R11.3（Linux 通道）** `[target.x86_64-unknown-linux-gnu] linker` 应为 `clang`（LLVM 驱动，不应为 `cc`／`gcc`）；该目标自 Rust 1.90 起默认 lld，不应写 `-C linker-features=-lld`；C 依赖 `CC`／`CXX`／`AR` 应为 `clang`／`clang++`／`llvm-ar`。
**R11.4（工作流）** `.github/workflows/*.yml` 应声明 `defaults.run.shell: pwsh`（不以 GNU Bash 为默认 shell）；第三方 action 应钉 40 位提交 SHA（`docker://` 与本仓 `./` 动作豁免）；工具链安装／选择不应引用 msvc／gnu 宿主；`run:` 命令位置不应调用 MSVC／GNU 工具（GNU coreutils 别名在 pwsh 下是内建命令，仅在非 pwsh 时计违例；`grep`／`wc`／`sed`／`xargs` 等外部 GNU 程序在任何 shell 下均禁）。
**R11.5（声明与依赖面）** `rust-toolchain.toml` `channel` 应为滚动 `stable`（R2.1 不变；gnullvm 宿主由机器级 `rustup override` 选择以保持可移植），`components` 应含 `rustfmt`／`clippy`／`llvm-tools`；`deny.toml` `[graph].targets` 应只列 `x86_64-unknown-linux-gnu` 与 `x86_64-pc-windows-gnullvm`。
**R11.6（程序门禁）** `thorndike check toolchain` 应校验活体宿主与上述配置、工作流、`deny.toml`，并应并入 `check all`／`check repo`；违例码 `E_TOOLCHAIN_*`／`E_ACTION_UNPINNED`；不应以人工目测替代。
**R11.7（本机清理）** 卸载 MSVC 构建工具（Build Tools／Windows SDK）、MSVC 与旧版本工具链、`llvm-shim` 兜底及旧 llvm-mingw 属机器级不可逆动作，应逐项取得用户确认后执行；执行后机器只保留 LLVM 原生工具链（`stable` 宿主为 `x86_64-pc-windows-gnullvm`、llvm-mingw `bin` 常驻 PATH）。
- owner：§11；判定器：`thorndike --json check toolchain`、`cargo deny check`、`cargo clippy --all-targets --locked -- -D warnings -D unsafe_code`、两步 `cargo llvm-cov`、工作流 diff；偏离出口：ADR（须新号，注明承本铁律）。
