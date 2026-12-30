# 085 执行记录（只追加）

## 2026-12-26／27 工具链切换与门禁

* 安装 `stable-x86_64-pc-windows-gnullvm`（rustc 1.101.0 2026-12-22，LLVM 23.1.8）＋`llvm-tools` 组件。
* 以 llvm-mingw 20261104（试验用；正式 20261215 归档待切换）`bin` 前置 PATH，worktree `toolchain-trial` 上全量门禁：
  * `cargo fmt --all -- --check` rc=0
  * `cargo clippy --all-targets --locked -- -D warnings -D unsafe_code` rc=0
  * `cargo build --release --locked` rc=0
  * `cargo test --locked` rc=0（thorndike-core 库 268 过／1 忽略；CLI 集成 9 过；TEI 集成 2 过；sep-core 1182 过／48 忽略；其余集成组全过）
  * `RUSTDOCFLAGS=-D warnings cargo doc --no-deps --locked` rc=0
  * `cargo deny check` rc=0（advisories／bans／licenses／sources ok）
  * `./target/release/thorndike --json check toolchain` rc=0（host=x86_64-pc-windows-gnullvm，workflows=5，violations=0）
  * `./target/release/thorndike --json check repo` rc=0（8 项）
  * `cargo llvm-cov --locked --workspace --exclude sep-core --lcov --output-path target/llvm-cov/thorndike.info --fail-under-lines 90` rc=0；lcov 复算 91.38%（14,340/15,693）
  * `cargo llvm-cov --locked -p sep-core --lcov --output-path target/llvm-cov/sep.info --fail-under-lines 60` rc=0；lcov 复算 73.52%（47,736/64,926）
* 待批（未执行）：本机卸载 MSVC Build Tools／Windows SDK／msvc 与 1.100.x 工具链／`.llvm-shim`／llvm-mingw 20261104；`rustup default` 与仓库 override 切 gnullvm；llvm-mingw 20261215 切换；winget 升 LLVM 23.1.8、CMake 4.5.2；同步主工作树并提交解析档。

## 2026-12-27 用户批准、合入 main、CI 与清理

* 用户批准：本机清理全部执行；新增 windows-gnullvm CI 作业；只加 `build.warnings = "deny"`（不加依赖冷却期）；立即合入 main 并推送。
* 合并：`toolchain-trial` 7 提交快进落 main 并推送至 `4e9135c`；并发水印会话未提交 29 行保留于工作区未提交（AGENTS.md／RIGHTS.md／rules/adr/README.md 0154–0155 行／rules/layout.json `.markdownlint`／specs/README.md 084 行／cli.rs Wm／lib.rs／util.rs）。
* CI 首轮（`4e9135c`，run 51991775540）：windows-gnullvm 作业成功；quality 作业失败于 attestation `llvm-ar` 不在 PATH（Ubuntu runner）。修复 `ci.yml`：quality 增 “Expose toolchain llvm-tools on PATH” 步（`rustc --print sysroot`/lib/rustlib/x86_64-unknown-linux-gnu/bin）→ 提交 `1bb4ace`。
* CI 二轮（`1bb4ace`）：`CI`（quality＋windows-gnullvm）、`CodeQL`、`Markdown 格式（只读）`、`OpenSSF Scorecard` 全部成功。
* 本机清理（全部执行）：rustup 卸载 `1.100.1-x86_64-pc-windows-msvc`（其余旧工具链此前已不在盘）；现存 `stable-x86_64-pc-windows-gnullvm`（default）与 `1.101.0-x86_64-pc-windows-gnullvm`；override：本仓→stable-gnullvm、WHCode→1.101.0-gnullvm、SEP-CN→stable-gnullvm。`C:\Users\ykla\llvm-mingw` junction 改指 `llvm-toolcache\llvm-mingw-20261215-ucrt-x86_64`（clang 23.1.8／llvm-ar 23.1.8）；20261215 归档 SHA256 `3a8a99a5…a2797`／190,743,735 字节校验通过；20261104 目录、zip、`.part` 与两处残片已删。CMake 4.5.1→4.5.2（winget）。独立 LLVM：winget 源最高 23.1.7，官方 23.1.8 无 Windows x64 安装包 → 保留 23.1.7（Windows x64 最新可得）。Windows SDK 10.0.28000 主包卸载（Windows Kits 2.6 GiB→4.3 MiB），Build Tools 目录此前已不在；`.llvm-shim` 已不存在且 USER PATH 无该条。
* 残余（非管理员，MSI rc=1603）：`Windows SDK AddOn`（`{13D2A7A2-1B42-4C03-8F0F-697991259AEE}`）、`Microsoft Visual Studio Installer`（`setup.exe /uninstall`），及 `C:\Program Files (x86)\Microsoft Visual Studio` 残余 177 MiB、`Windows Kits` 残余 4.3 MiB；待管理员 PowerShell 收尾。
* 本机 20261215 复验：`cargo check --locked --all-targets` rc=0；`checks::toolchain` 19 单测全过。
