# 085 工具链铁律与工具链／依赖升级（ADR-0156）

状态：已完成（2026-12-27）：main 推送至 `1bb4ace`，GitHub Actions 四工作流全绿（CI 含 quality 与 windows-gnullvm 两作业）；本机切换与清理已执行，需提权的两项残余登记于下

## 方向声明（`rules/08-intent-first.md` §1）

| 字段 | 内容 |
| -- | ---- |
| 意图复述 | 用户 2026-12-26：“把 Rust 工具链及其所有用到的工具、软件、模块等升级到最新版本，全面修订，引入最新功能，不引入 GNU 工具，尽量 LLVM 原生（加入铁律）”；追加“记得卸载旧版本、全面淘汰 MSVC 工具链，转 LLVM 原生”。 |
| 目标 / 非目标 | 目标：全仓配置与 CI 切到 LLVM 原生（gnullvm 宿主＋llvm-mingw clang／lld／llvm-ar＋Ninja）、淘汰 MSVC 通道与 GNU 命令；依赖与工具版本升到最新；引入稳定新特性；写入铁律并配程序门禁。非目标：不改 `en/`／`zh/`／`ru/` 内容，不改转写与勘误台账，不改 `rules/adr/` 既有条款，不动 SEP-CN 只读仓。 |
| 验收判据 | `cargo fmt --all -- --check` rc=0；`cargo clippy --all-targets --locked -- -D warnings -D unsafe_code` rc=0；`cargo build --release --locked` rc=0；`cargo test --locked` 全绿；`cargo doc --no-deps --locked`（`RUSTDOCFLAGS=-D warnings`）rc=0；`cargo deny check` rc=0；`cargo llvm-cov` 两步阈值（thorndike-core ≥90%／sep-core ≥60%）通过；`thorndike --json check toolchain` rc=0（host=`x86_64-pc-windows-gnullvm`，0 违例）；`thorndike --json check repo` rc=0；`check all` 本机 58 本哈希通过。 |
| 作废条件 | ① 任一门禁红；② 宿主三元组非 LLVM 原生集（如 `*-windows-msvc`）；③ `.cargo/config.toml`／工作流／`deny.toml` 出现 `-windows-msvc`／`-windows-gnu` 目标段或 MSVC／GNU 构建工具；④ `Cargo.lock` 变更未同步 `DEPENDENCIES.md`；⑤ 版本回退或引入 GNU 工具。各维度验收层：机检层（上述命令 + `check toolchain`）与机读层（`DEPENDENCIES.md`、`CHANGELOG.md`、ADR）。 |
| 约束与代价 | 本机须常驻 llvm-mingw `bin` 于 PATH；CI 首次 pwsh 化后须观察真实 run；本机卸载 MSVC 组件为不可逆动作，逐项确认后执行。 |
| 适用规范基线 | `rules/README.md`“规范性引用标准”：`rules/standards.json` 中 Rust 工程／供应链条款（C68／C69 SPDX 章节等）；本轮以官方一手来源核证（见 ADR-0156 §引用）。 |

## 实现与证据（2026-12-26／27，worktree `toolchain-trial`）

1. **工具链**：`rustup toolchain install stable-x86_64-pc-windows-gnullvm`（rustc 1.101.0 2026-12-22／LLVM 23.1.8；与 `channel-rust-stable.toml` date 2026-12-24 一致）；`llvm-tools` 组件已装（`llvm-cov` 23.1.8-rust-1.101.0-stable）。
2. **试金石（≥3 件）**：① `cargo build --locked --workspace` gnullvm 宿主 rc=0（日志 `target/gnullvm-trial-build.log`）；② 产物 `thorndike.exe`／`sep.exe` PE 导入仅系统 DLL 与 UCRT API set（无 vcruntime）；③ aws-lc-sys 0.48.0 自报 `CC_x86_64_pc_windows_gnullvm = Some(x86_64-w64-mingw32-clang)`、`AR_… = Some(llvm-ar)`；④ `cargo test --locked` 全绿（thorndike-core 库 268／CLI 集成 9／sep-core 1182）；⑤ `cargo deny check` 四项 ok；⑥ `check toolchain` rc=0。
3. **依赖升级（`Cargo.lock`）**：fancy-regex 0.21.0→0.22.0、tokio 1.54.2→1.55.0、cc 1.15.0→1.16.0、libc 0.2.191→0.2.192、proc-macro2 1.0.107→1.0.109、rustix 1.1.6→1.1.7；其余直接依赖经 crates.io API 逐一核对已是最新稳定。
4. **配置**：`.cargo/config.toml`（gnullvm linker＝llvm-mingw 驱动；linux-gnu linker＝clang，rustc 默认 lld；`[env]` 两目标 CC／CXX／AR、`AWS_LC_SYS_PREBUILT_NASM=1`、`CMAKE_GENERATOR=Ninja`；`[build] warnings = "deny"`）；`[profile.release] trim-paths = "object"`；`[workspace.lints.cargo] unused_dependencies = "deny"`；`rust-toolchain.toml` 加 `llvm-tools`；`deny.toml` targets 改 gnullvm；`rules/layout.json` 登记 `.cargo`。
5. **CI**：`ci.yml`／`format.yml`／`codeql.yml` 默认 shell `pwsh`，脚本 PowerShell 化；Bun 1.5.0、markdownlint-cli2 0.25.0；`components` 加 `llvm-tools`；新增 Toolchain attestation 与 `check toolchain` 步；`ci.yml` 增 `windows-gnullvm` 作业（windows-latest：gnullvm 工具链＋llvm-mingw 20261215 双因子校验解包＋fmt／clippy／build／test／check toolchain）。
6. **门禁**：`thorndike-core/src/checks/toolchain.rs`（19 项单测；`CheckWhat::Toolchain` 并入 `all`／`repo`；`tests/cli.rs` 增 2 例 + 夹具补 `.cargo`／`.github`／`rust-toolchain.toml`）。
7. **完整门禁实测（2026-12-27 00:49，gnullvm 宿主＋llvm-mingw 20261104）**：`cargo fmt --all -- --check` rc=0；clippy rc=0；`cargo build --release --locked` rc=0；`cargo test --locked` 全绿（库 268／CLI 9／TEI 2／sep-core 1182 等）；doc rc=0；deny 四项 ok；`check toolchain` rc=0（host=`x86_64-pc-windows-gnullvm`，workflows=5，violations=0）；`check repo` rc=0；`cargo llvm-cov` 两步阈值门 rc=0——thorndike-core 行覆盖 **91.38%**（14,340/15,693）、sep-core **73.52%**（47,736/64,926）（lcov 复算）。
8. **日志**：`target/gate-d.log`、`target/gnullvm-trial-build.log`（worktree 本地，不入库）；本文件为摘要凭证。

## 本机清理执行记录（用户 2026-12-27 批准“全部执行”）

| 项 | 动作 | 结果（2026-12-27） |
| -- | ---- | ---- |
| rustup msvc 工具链 | `rustup toolchain uninstall` msvc 三套 | 已执行：`stable-x86_64-pc-windows-msvc`／`1.100-x86_64-pc-windows-msvc` 执行前已不在盘（先前已卸），`1.100.1-x86_64-pc-windows-msvc` 已卸载；现存仅 `stable-x86_64-pc-windows-gnullvm` 与 `1.101.0-x86_64-pc-windows-gnullvm`。 |
| rustup 旧 gnullvm | 卸载 1.100.0／1.100.1 gnullvm | 执行前已不在盘（已清）。 |
| rustup 默认与 override | default 与仓库 override → gnullvm；WHCode → `1.101.0-x86_64-pc-windows-gnullvm`；SEP-CN → `stable-x86_64-pc-windows-gnullvm`（只写 rustup 状态，不改 SEP-CN 文件） | 已执行；`rustup override list` 三条在案。 |
| llvm-mingw | 20261215 解包至 `C:\Users\ykla\llvm-toolcache\`；`C:\Users\ykla\llvm-mingw` junction 指向 20261215；删 20261104 与残片 | 已执行：归档 SHA256 `3a8a99a5…a2797`＋190,743,735 字节校验通过；clang 23.1.8／llvm-ar 23.1.8；20261104 目录、zip、`.part` 与两处残片已删。 |
| 独立 LLVM | winget 升 23.1.8 | `winget upgrade LLVM.LLVM` 报“找不到可用的升级”（winget 源最高 23.1.7）；官方 `llvmorg-23.1.8` 发布资产无 Windows x64 安装包（仅 Linux 与 woa64.msi）→ 保留 23.1.7（Windows x64 最新可得）。 |
| CMake | `winget upgrade Kitware.CMake` | 已升 4.5.1→4.5.2。 |
| MSVC Build Tools／Windows SDK／`.llvm-shim` | winget 卸载；删 `.llvm-shim` 与 PATH 条目 | Build Tools 2026 目录执行前已不存在；`Microsoft.WindowsSDK.10.0.28000` 主包已卸（`Windows Kits\10` 2.6 GiB→4.3 MiB）；`.llvm-shim` 已不存在且 USER PATH 已无该条；USER PATH 含 `C:\Users\ykla\llvm-mingw\bin`。**残余（需提权）**：`Windows SDK AddOn`（MSI `{13D2A7A2-1B42-4C03-8F0F-697991259AEE}`，msiexec 非管理员 rc=1603）、`Microsoft Visual Studio Installer`（`C:\Program Files (x86)\Microsoft Visual Studio\Installer\setup.exe /uninstall`）、`C:\Program Files (x86)\Microsoft Visual Studio` 残余 177 MiB 与 `Windows Kits` 残余 4.3 MiB；在管理员 PowerShell 执行即可收尾。 |

## 未引入的新功能（用户 2026-12-27 裁定暂不启用）

* `registry.global-min-publish-age`（依赖冷却期，RFC 3923；1.100+）——可防新发布恶意版本，代价是升级滞后 N 天；用户选择“只加 warnings=deny”，冷却期不启用。

已引入：`[workspace.lints.cargo] unused_dependencies = "deny"`（Cargo 1.100；`cargo check --locked --all-targets` 零未用依赖，2026-12-27 实测）；`[build] warnings = "deny"`（Cargo 1.97；2026-12-27 用户批准）；`windows-gnullvm` CI 作业（2026-12-27 用户批准）。

## 批准记录

用户 2026-12-27 逐项批准：本机清理全部执行（卸载 MSVC Build Tools／Windows SDK／msvc 与 1.100.x 工具链／`.llvm-shim`／llvm-mingw 20261104；切 `rustup default` 与仓库 override 到 gnullvm；llvm-mingw 20261215 校验启用；winget 升 LLVM 23.1.8、CMake 4.5.2）；新增 windows-gnullvm CI 作业；Cargo 新特性“只加 `build.warnings = "deny"`”（不设冷却期）；worktree 成果立即合入 main 并推送。

## 推送与 CI 实跑（2026-12-27）

合并方式：用户批准“立即合入 main 并推送”。`toolchain-trial` 7 提交（`d00b436`…`4e9135c`）以快进方式落到 main；主工作树并发水印会话未提交的 29 行新增（AGENTS.md／RIGHTS.md／rules/adr/README.md／rules/layout.json 的 `.markdownlint`／specs/README.md／cli.rs／lib.rs／util.rs 与 `wm.rs` 等）在合并后原样保留在工作区未提交。

* 首轮 CI（`4e9135c`，run 51991775540）：**windows-gnullvm 作业成功**（llvm-mingw 20261215 在真实 CI 构建／测试通过）；quality 作业失败于 attestation 步骤——Ubuntu runner 无 unversioned `llvm-ar`。修复：`ci.yml` quality 作业新增 “Expose toolchain llvm-tools on PATH” 步（`rustc --print sysroot`/`lib/rustlib/x86_64-unknown-linux-gnu/bin` 的 `llvm-ar` 加入 `GITHUB_PATH`），提交 `1bb4ace`。
* 二轮 CI（`1bb4ace`，2026-12-27）：`CI`（quality＋windows-gnullvm）、`CodeQL`、`Markdown 格式（只读）`、`OpenSSF Scorecard` **全部成功**。
* 本机 20261215 复验：`cargo check --locked --all-targets` rc=0；`checks::toolchain` 19 单测全过（llvm-mingw 20261215／clang 23.1.8 驱动）。
