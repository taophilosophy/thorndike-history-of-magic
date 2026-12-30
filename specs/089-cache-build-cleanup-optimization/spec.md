# 089 缓存、构建与垃圾清理治理优化（逐项审计与整改）

状态：已批（用户 2026-12-31 逐项裁定 Q1–Q8） | 立项：2026-12-31
关系：承接 ADR-0104／0111（缓存与产物）、ADR-0134（上游冻结副本）、ADR-0156（工具链铁律）、ADR-0170（fb2 门禁）、ADR-0172（2026-12-30 审计整改）；新增 ADR-0173 记录本书适配；既往 48 项＋X 组重审见 `results/2026-12-31-prior-audit-rereview.md`。

## 1 方向声明（`rules/08-intent-first.md` §1）

* **意图复述**：用户原话要求“对当前项目进行全面、逐项、可复核的深入审计，覆盖代码及所有相关文档，逐模块、逐文件核查并交叉验证；对每项问题明确记录位置、证据、严重程度、影响范围与修复建议……按开源规范、行业规范、软件工程理论及国家与国际标准优化 Rust 项目结构与工程管理，重点加强缓存管理、构建管理（依赖与编译产物）与垃圾清理机制，明确各环节的优化目标、适用范围与验收标准。对既往全部相关内容重审，力求完美”。一句话转述：以可复核证据查清全仓与工具链现状，修复实测缺陷，建立缓存、构建产物与垃圾清理的量化治理闭环，并重审既往审计结论。
* **目标**：①修复 HEAD 实测 CI 红灯；②使缓存/清理机制与 ADR-0111、`rules/05` R5/R6 及本项目真实路径一致；③压缩编译产物与 CI 缓存浪费、建立净构复验；④形成逐项问题台账与既往重审台账；⑤全部门禁实跑与 GitHub CI 实绿。
* **非目标**：不改 `en/`/`zh/` 正文与翻译状态机；不做全仓 Markdown 格式归一（尊重 2026-12-30 撤回批量格式归一的裁定）；不修改 `_sources/` 与 `state/` 保留期内证据；不实施 `specs/088` 五门与 C-10 L1 重做等已批准但属其他批次的内容改动；不新增 Python 工具。
* **验收判据**（二值）：
  1. `cargo fmt --all -- --check`、`cargo clippy --all-targets --locked -- -D warnings -D unsafe_code`、`cargo build --release --locked`、`cargo test --locked`、`RUSTDOCFLAGS=-D warnings cargo doc --no-deps --locked`、`cargo deny check` 均 exit 0；
  2. `cargo llvm-cov` 两 crate 覆盖率 ≥90%／≥60%；
  3. `./target/release/thorndike --json check repo`、`./target/release/thorndike --json check toolchain`、`./target/release/sep --json check layout`、`./target/release/sep --json clean --check --strict` 均 exit 0；
  4. 模拟 CI 无 `_sources/1.fb2` 时 `check repo` exit 0 且标记 `fb2.skipped=true`＋warning，`_sources/1.fb2` 在位时 `fb2.matches=true`；
  5. `sep clean --cache --json` 报告根 `target` 预算与全部子目录分类，`--include-site` 生效，超预算产生 `W_CACHE_OVER_BUDGET` 警告；
  6. GitHub `main` 上 `CI` 工作流实际运行 `success`（两个测试作业＋质量作业全绿）。
* **作废条件**：任一受跟踪文件误删或 `_sources/` 被改动；新引入 CI 红灯；清理器误删保护件；批量改写 Markdown 形态；出现新增 Python 工具或 `unsafe`。
* **约束与代价**：`sep-core` 为 ADR-0134 上游冻结副本，仅对 `checks/clean.rs` 做最小适配并逐条登记 ADR-0173；删除本地 `target/` 可重建缓存与 38 项未跟踪日志／`__pycache__` 经用户 2026-12-31 逐项复核确认，代价是首次重建约 4 分钟；`state/` 30 天内文件与 `_sources/` 不删。
* **适用规范基线（§13 标准筛查）**：命中 `rules/README.md` 已登记 ISO/IEC/IEEE 12207:2026（配置项与构建过程）、ISO/IEC/IEEE 15289:2019（信息项五属性）、ISO/IEC/IEEE 15939:2017 与 GB/T 32424-2015（度量口径）、ISO 15489-1:2016 与 GB/T 26162-2021（记录可追溯与保留期）、ISO/IEC 25010:2023 与 25040:2024（工具质量与评价，仅工具域）、ISO/IEC 5962:2021／SPDX 3.0.1、SLSA v1.0、SemVer 2.0.0、Keep a Changelog 1.1.0；工程实现另依 Cargo Book（profiles、cache、workspace lints）与 Rust Edition 2024 官方文档。本批无新增未登记标准域，按启发式边界不重读全集。

## 2 审计基线（钉基线，ADR-0039／R10.1）

| 项                    | 值                                                                                                                                                                                         |
| -------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| HEAD                 | `989283e605eaeeb65d6608588a6c0c3711d969fe`                                                                                                                                                |
| 受跟踪文件                | 2,088（`.rs` 180，约 114,036 行；`thorndike-core` 27／27,702 行，`sep-core` 153／86,334 行）                                                                                                         |
| `Cargo.lock` SHA-256 | `bf7ecbba7d2dddd052d87e702e14c3d4839b75f5ed0dbfec520596fe3a68de6e`（171 包）                                                                                                                 |
| 工具链                  | `rustc 1.101.0` / `cargo 1.101.0`，宿主 `x86_64-pc-windows-gnullvm`，LLVM 23.1.8                                                                                                              |
| 覆盖率实测                | `thorndike-core` 91.07%（18,802/20,646）；`sep-core` 73.48%（48,435/65,914）                                                                                                                   |
| 二进制实测                | `thorndike.exe` 5,550,592 B；`sep.exe` 14,342,656 B                                                                                                                                        |
| CI 实测                | run `52793821672`（HEAD `989283e`）**failure**：两测试作业 `real_repository_governance_checks_pass` 报 `E_INPUT: fb2: 无法读取 _sources/1.fb2`；前一 green run `52728136660`（`fab382d`）                   |
| 本地大件                 | `target/` 51.6 GiB（74,559 文件）、`_sources/` 18 GiB、`state/` 4.1 GiB、`script/` 24 MiB、`.mimosa/` 97 MiB、`~/.cargo/registry` 2.5 GiB                                                          |

## 3 逐环节优化目标、适用范围与验收标准

### 3.1 缓存管理

* **目标**：按 ADR-0111 分类表使所有缓存／运行态目录可见、可度量、可干跑、可保留期清理；超预算只告警并写报告，绝不自动删除保护件。
* **适用范围**：根 `target/` 及其子目录、`sep-core/target`、`.sccache`、`~/.cargo/registry`（CI 侧）、`.mimosa`／`en/.mimosa`、`state/`、`script/`、`__pycache__`、站点缓存与产物（`.vitepress/cache`、`dist`、`public/mathjax`、`node_modules/.cache`）。
* **预算与保留期**（ADR-0111 表 1 本书落点）：

| 类别                     | 路径                                                                                                                                                               | 预算            | 保留期             | 默认动作                                                              |
| ---------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------- | -------------: | ---------------: | ----------------------------------------------------------------- |
| rust-build             | `target/`（合计核算）／`target/debug`、`target/llvm-cov-target`、`target/gnullvm-trial`、`target/audit-work`、`target/doc`、`target/llvm-cov`、`sep-core/target`              | 4 GiB（合计）     | 7 天             | 干跑；`--go --include-target` 显式删子目录，保留 `target/release`             |
| build-accel            | `.sccache`                                                                                                                                                       | 2 GiB         | 7 天             | 干跑；`--include-target`                                             |
| tool-cache             | `.mimosa`、`en/.mimosa`                                                                                                                                           | 1 GiB         | 7 天             | 干跑；`--include-mimosa`                                             |
| run-report             | `state/`                                                                                                                                                         | 1 GiB         | 30 天（逐文件）       | 干跑；`--include-state`，逐文件过期保留新件                                    |
| session-draft          | `script/`                                                                                                                                                        | 1 GiB         | 7 天（逐文件）        | 干跑；`--include-script`                                             |
| python-cache           | `__pycache__` 等                                                                                                                                                  | 100 MiB       | 7 天             | 干跑；`--go` 显式                                                      |
| site-cache／site-build  | `.vitepress/cache`、`dist`、`public/mathjax`、`node_modules/.cache`                                                                                                 | 1 GiB         | 7 天             | 干跑；`--include-site`                                               |
| 受保护                    | `_sources/`、`en/`、`zh/`、`baseline/`、`rules/`、`specs/`、`tasks/`、`journal/`、`.specify/`、`Cargo.toml`、`Cargo.lock`、`.secrets/`、`.env`                               | 不适用           | 永久              | **禁止删除**                                                          |

* **验收标准**：`sep --json clean --cache --json` 报告上述类别与 `over_budget`；超预算时 envelope 含 `W_CACHE_OVER_BUDGET` 警告；`--include-site` 使站点候选 `eligible`；`--go` 幂等且 `never_deleted` 不含 `_sources`；`sep --json clean --check --strict` exit 0。

### 3.2 构建管理（依赖与编译产物）

* **目标**：锁定依赖可复现、CI 缓存不跨工具链误命中、编译产物体积可控、每周净构复验防“缓存假绿”。
* **适用范围**：`Cargo.toml`／`Cargo.lock`／`deny.toml`／`DEPENDENCIES.md`／`.cargo/config.toml`／`rust-toolchain.toml`／`.github/workflows/ci.yml`。
* **具体策略**：
  * 依赖：`Cargo.lock` 入库、CI 一律 `--locked`；`cargo deny check` 硬门；`unused_dependencies = "deny"`；`deny.toml` 既有 `windows-link 0.2.1`／`windows-sys 0.61.2` 精确豁免保持；本批不改依赖版本。
  * 编译产物：`[profile.dev] debug = "line-tables-only"` 与 `[profile.dev.package."*"] debug = 0`，压降 `target/debug`／`target/debug/build` 体积，保留本仓行号调试；`[profile.release]` 维持 `lto="thin"`、`codegen-units=1`、`strip="symbols"`、`panic="abort"`、`trim-paths="object"`。
  * 模块化体积预算（用户 Q5 裁定）：`thorndike` ≤10 MB、`sep` ≤16 MB（含完整上游命令面），按 crate 分档登记，附 `cargo bloat` 成分说明；不裁剪功能与依赖。
  * CI 缓存：键显式含 OS、`rustc -V`、`rust-toolchain.toml`＋`Cargo.lock` 哈希，restore-keys 不跨工具链；每周定时触发无缓存净构复验作业。
* **验收标准**：`cargo build --release --locked` 两二进制体积在各自预算内；CI 缓存键命中不跨工具链；定时净构复验可独立跑全门；`cargo deny check` 0。

### 3.3 垃圾清理机制

* **目标**：根目录白名单、受保护件、临时物识别与清理器口径单一，strict 硬门与 `check junk` 双绿。
* **适用范围**：`rules/layout.json`（唯一白名单源）、`thorndike-core/src/checks/junk.rs`、`sep-core/src/checks/clean.rs`、`ci.yml`、本地 `_sources/` 外全部工作区。
* **具体策略**：`PROTECTED_PATHS` 改为本书存在且必需的保护件（去上游 `html`）；`SKIP_DIRS` 增 `_sources`；`collect()` 仍检出 `state/` 与 `specs/` 下未跟踪 `.log`／`__pycache__`，逐项报告不静默跳过；`sep clean --check --strict` 作为 CI 硬门步骤；`junk.rs` 的 `git_ls_files` 补齐 `GIT_*` 环境变量隔离，与 `clean.rs::tracked_set` 同源。
* **验收标准**：`thorndike --json check junk` 与 `sep --json clean --check --strict` 双 exit 0；`sep clean --check --strict` 在故意放置 `.tmp` 文件时 exit 1 并报出精确路径；`_sources` 不进入清理候选。

## 4 规则可判性四件套与试金石（`rules/08-intent-first.md` §10、§14）

| 件          | 内容                                                                                                                                                                                                                                                                                                                                           |
| ---------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| 机检谓词       | P1 `sep clean --check --strict` 的 `issues == []`；P2 `sep clean --cache --json` 的 `targets` 含根 `target` 且 `over_budget` 为真时 `warnings` 含 `W_CACHE_OVER_BUDGET`；P3 `check repo` 在无 `_sources/1.fb2` 时 `fb2.skipped == true` 且 `ok == true`；P4 `ci.yml` 含缓存键 `rustc` 与无缓存净构作业；P5 两二进制体积分别 ≤10 MB／≤16 MB。                                        |
| 预期命中数      | P1 修复前 1 项保护件缺失＋38 项垃圾，修复后 0；P2 修复前 4 个候选、0 警告，修复后 ≥12 个候选、超预算告警 ≥1；P3 修复前 exit 2，修复后 exit 0；P4 修复前 0 项，修复后 2 处；P5 修复前 1 项超分档预算，修复后 0。                                                                                                                                                                                                       |
| 幂等证明       | `sep clean --cache --go` 二次运行 `deleted == []`；`sep clean --check --strict` 二次运行 diff 为空；`fb2 render --check` 两次运行 `skipped=true` 且无写盘。                                                                                                                                                                                                       |
| 一行回退       | `git revert <本批提交区间>`；或单独 `git checkout HEAD~N -- sep-core/src/checks/clean.rs thorndike-core/src/fb2.rs Cargo.toml .github/workflows/ci.yml`。                                                                                                                                                                                               |

**试金石（≥3 件，先于铺量）**：① `sep clean --check --strict` 在含 `_sources`、无 `html` 的临时夹具中须 0 问题；② 放入 `state/x.tmp` 与 `specs/.../__pycache__` 后须精确报出两项且不触碰 `_sources`；③ `fb2 render --check` 在仅含 `baseline/ru-sources.json`、无 `_sources/1.fb2` 的夹具中须 `skipped=true`，补入合法 FB2 后须完整比对。三件全部通过后才并入 CI 硬门。

## 5 审计台账与既往重审

* 逐项问题（位置／证据／严重程度／影响范围／修复建议）：`results/2026-12-31-audit-ledger.md`。
* 既往 083 的 48 项＋X 组、001 审计、085／086／087／088、ADR-0111／0104／0156／0172 与 `rules/05` R5/R6 逐条重审：`results/2026-12-31-prior-audit-rereview.md`。
* 基线度量与整改后复算：`results/2026-12-31-cache-build-metrics.json`；执行留痕：`execution-log.md`。

## 6 相关

* 规则与标准：`rules/05/rust-engineering.md`（§3、§4、§5、§6、§11）、`rules/05/ci-workflows.md`、`rules/standards.json`
* 决策：`rules/adr/0111-缓存与产物治理.md`、`rules/adr/0173-缓存构建与清理治理的本书适配.md`
* 前序审计：`specs/083-full-audit-and-remediation/results/2026-12-30/audit/00-INDEX.md`、`specs/001-critical-en-base-text/results/2026-12-30-001-full-audit.md`
