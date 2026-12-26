# 085 执行记录（只追加）

## 2026-12-26／27 工具链切换与门禁

- 安装 `stable-x86_64-pc-windows-gnullvm`（rustc 1.101.0 2026-12-22，LLVM 23.1.8）＋`llvm-tools` 组件。
- 以 llvm-mingw 20261104（试验用；正式 20261215 归档待切换）`bin` 前置 PATH，worktree `toolchain-trial` 上全量门禁：
  - `cargo fmt --all -- --check` rc=0
  - `cargo clippy --all-targets --locked -- -D warnings -D unsafe_code` rc=0
  - `cargo build --release --locked` rc=0
  - `cargo test --locked` rc=0（thorndike-core 库 268 过／1 忽略；CLI 集成 9 过；TEI 集成 2 过；sep-core 1182 过／48 忽略；其余集成组全过）
  - `RUSTDOCFLAGS=-D warnings cargo doc --no-deps --locked` rc=0
  - `cargo deny check` rc=0（advisories／bans／licenses／sources ok）
  - `./target/release/thorndike --json check toolchain` rc=0（host=x86_64-pc-windows-gnullvm，workflows=5，violations=0）
  - `./target/release/thorndike --json check repo` rc=0（8 项）
  - `cargo llvm-cov --locked --workspace --exclude sep-core --lcov --output-path target/llvm-cov/thorndike.info --fail-under-lines 90` rc=0；lcov 复算 91.38%（14,340/15,693）
  - `cargo llvm-cov --locked -p sep-core --lcov --output-path target/llvm-cov/sep.info --fail-under-lines 60` rc=0；lcov 复算 73.52%（47,736/64,926）
- 待批（未执行）：本机卸载 MSVC Build Tools／Windows SDK／msvc 与 1.100.x 工具链／`.llvm-shim`／llvm-mingw 20261104；`rustup default` 与仓库 override 切 gnullvm；llvm-mingw 20261215 切换；winget 升 LLVM 23.1.8、CMake 4.5.2；同步主工作树并提交解析档。
