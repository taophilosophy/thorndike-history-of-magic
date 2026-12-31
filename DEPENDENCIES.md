# 直接依赖清单

本文件按 `rules/05/rust-engineering.md` R3.1 登记 `thorndike-core` 与 `sep-core` 的全部直接依赖（含仅测试用依赖）、许可证、替代方案与构建影响。版本以 `Cargo.lock` 为唯一锁定事实源（2026-12-27 锁定值）；工具链随 `rust-toolchain.toml` 使用最新 stable，工具链铁律见 `rules/05/rust-engineering.md` §11（ADR-0156）。

## 工具链与构建环境（ADR-0156）

| 项 | 版本／来源 | 说明 |
| ---- | ---- | ---- |
| Rust stable | rustc 1.101.0（2026-12-22，LLVM 23.1.8）／cargo 1.101.0；`channel-rust-stable.toml` date 2026-12-24 | 滚动 latest stable（ADR-0109）；`rust-toolchain.toml` 只锁 `channel = "stable"` 与 components `rustfmt`／`clippy`／`llvm-tools` |
| Windows 宿主 | `x86_64-pc-windows-gnullvm`（Tier 2 with Host Tools） | 仓库级可移植；本机以 `rustup override` 选择 gnullvm 宿主，不用 MSVC 通道 |
| Linux CI 宿主 | `x86_64-unknown-linux-gnu`（ubuntu-latest，24.04：clang 16／17／18 默认 18、PowerShell 7.6.10） | 链接驱动 `clang`；该目标自 Rust 1.90 起默认 lld；C 依赖 clang／clang++／llvm-ar |
| C／C++ 工具链（Windows） | llvm-mingw（UCRT，x86_64 宿主包）20261215（SHA256 `3a8a99a53ba23f48e8f9c41214e3170a97aeb1b0b7d9dd2eb4e2c514669a2797`，190,743,735 字节）已解包至 `C:\Users\ykla\llvm-toolcache\llvm-mingw-20261215-ucrt-x86_64`；`C:\Users\ykla\llvm-mingw` junction 指向其 `bin`（2026-12-27 起本机生效；20261104 已删） | 提供 `x86_64-w64-mingw32-clang`／`clang++`（LLVM clang 23.1.8）、lld、`llvm-ar` 与 mingw-w64 UCRT 头／导入库；不含 GCC／binutils。rustup 自带 `rust-mingw` 自含组件缺 `advapi32`／`ole32` 等导入库，不足以独立链接 |
| 构建驱动 | CMake 4.5.2（2026-12-27 winget 升级）＋Ninja 1.13.2 | `.cargo/config.toml` 固定 `CMAKE_GENERATOR = "Ninja"`；aws-lc-sys 走 cc 构建器（不调 CMake），Ninja 仅防其他 C 依赖落回 GNU Make／MSBuild |
| aws-lc-sys | 0.48.0（随 `ureq → rustls → aws-lc-rs`） | Windows x86_64 默认找 `nasm.exe`；`.cargo/config.toml` 设 `AWS_LC_SYS_PREBUILT_NASM = "1"` 使用 crate 自带预编译对象（仅未装 NASM 时生效） |
| 独立 LLVM | 23.1.7（Windows x64 最新可得：`winget` 源最高 23.1.7；官方 `llvmorg-23.1.8` 仅发 Linux 与 woa64.msi，无 Windows x64 安装包；2026-12-27 核实） | 仅作通用工具（`C:\Program Files\LLVM\bin`）；Rust 覆盖率工具用工具链自带 `llvm-tools`（LLVM 23.1.8）；llvm-mingw 20261215 亦为 clang 23.1.8 |
| 发布可复现 | `[profile.release] trim-paths = "object"`（Cargo 1.101，RFC 3127） | 脱敏产物内嵌路径；lld 默认确定性、不设 `/Brepro` |

## 数据与工具资源

| 项 | 来源／版本 | 说明 |
| ---- | ---- | ---- |
| `thorndike-core/data/alto-4-4.xsd` | ALTO Editorial Board 官方 ALTO 4.4 XSD（全球放弃版权） | `include_str!` 内置，用于 `rounds alto --validate` 派生校验；NOTICE 已登记归属；ADR-0174 |

## thorndike-core（二进制 `thorndike`）

| 依赖 | 锁定版本（声明） | 用途 | 许可证 | 替代方案 | 构建/体积影响 |
| ---- | ---- | ---- | ---- | ---- | ---- |
| `clap`（`derive`） | 4.6.10（`^4.6`） | 命令行参数解析与子命令 | MIT OR Apache-2.0 | 手写参数解析（可去依赖但易错、缺 `--help`） | 编译期 proc-macro，release 增量很小 |
| `lopdf` | 0.48.0（`=0.48.0`，`default-features = false`） | PDF 页面树／内容流／Form XObject 的只读解析与剥离副本重写；页数、页框、图像指纹守恒核对（001-K1） | MIT | 外部 `qpdf`／`mutool`（不在 CI 内、需钉版本与哈希）；`pdfium`／PyMuPDF（非 Rust，绑定原生库） | 纯 Rust；随锁文件带入 `flate2`／`encoding_rs`／`aes`／`cbc` 等（加密 PDF 解密路径），release 体积增加 |
| `regex` | 1.13.2（`^1.13`） | 页锚点、脚注、SUMMARY 链接、边注粗体行匹配 | MIT OR Apache-2.0 | 手写扫描器（维护成本高） | 有限自动机，无回溯；体积约数百 KB |
| `roxmltree` | 0.21.3（`=0.21.3`） | TBX 术语／人名库的只读、命名空间感知 XML 解析（ADR-0129） | MIT OR Apache-2.0 | 手写 XML 解析器（无法可靠处理命名空间、实体与良构性，且易把坏库判绿） | 纯 Rust、禁止 `unsafe`、默认关闭 DTD／外部实体；仅复用已在树中的 `memchr` |
| `serde_json`（含 `preserve_order`） | 1.0.157（`^1.0`） | JSON 信封、`sources.json`、台账与任务 JSON 解析；保持键序（`indexmap` 2.15.0） | MIT OR Apache-2.0 | 手写 JSON 解析（风险高，不建议） | 启用 `preserve_order` 以维持键序／字节 parity；传递依赖 `indexmap`（Apache-2.0 OR MIT） |
| `sha2` | 0.11.3（`^0.11`） | 底本 PDF SHA-256 流式校验；TBX 推荐 `id` 的 `SHA-256(key)` 前缀 | MIT OR Apache-2.0 | 系统 `sha256sum`（跨平台不稳、引入外部进程） | 纯 Rust 实现，含 `digest` 生态 |
| `unicode-normalization` | 0.1.26（`^0.1`） | TBX 渲染排序键的 NFC 折叠（`(NFC 折叠 key, key, id)`；ADR-0129）；witness 抽取文本的 NFC 归一化（001-K1） | (MIT OR Apache-2.0) AND Unicode-3.0 | 仅 ASCII 折叠（不满足本书剖面 NFC 要求，变音符键排序不可复现） | 纯 Rust；传递依赖 `tinyvec`（Zlib OR Apache-2.0 OR MIT） |

## sep-core（二进制 `sep`，SEP-CN `9c61660f9` 独立副本）

| 依赖 | 锁定版本（声明） | 用途 | 许可证 | 替代方案 | 构建/体积影响 |
| ---- | ---- | ---- | ---- | ---- | ---- |
| `base64` | 0.23.1（`=0.23.1`） | 编码/解码工具与测试夹具 | MIT OR Apache-2.0 | 手写 base64（易错，不推荐） | 纯 Rust，体积小 |
| `clap`（`derive`） | 4.6.10（`^4.6`） | CLI 解析与子命令 | MIT OR Apache-2.0 | 同 thorndike-core | 已共享同一版本，无额外树 |
| `fancy-regex` | 0.22.0（`=0.22.0`；2026-12-26 由 0.21.0 升，Oniguruma 八进制转义等新增，无破坏性 API 变更） | 需要回溯/反向引用的检查器模式 | MIT | 改写为线性 `regex`（部分模式不可表达） | 体积增加；对不可信输入须限制规模或改线性 |
| `flate2` | 1.1.11（`^1.1`） | 抓取内容压缩解码（gzip 等） | MIT OR Apache-2.0 | 不自动解压（会破坏目标站点兼容） | 传递依赖 miniz_oxide 等；纯 Rust 配置可用 |
| `pyipaddress-rs` | 0.1.0（`=0.1.0`） | `net_guard` 公网地址判定（IPv4/IPv6 global） | MIT | 自写 `Ipv4Addr::is_global` 判定（需跟随标准地址表） | 纯 Rust，体积小；版本问题见 `deny.toml` |
| `rayon` | 1.12.0（`^1.12`） | 文件/词条级数据并行（保持原序） | MIT OR Apache-2.0 | 标准库线程/串行（性能下降） | 传递依赖 crossbeam/rayon-core |
| `regex` | 1.13.2（`^1.13`） | 多数解析与检查模式 | MIT OR Apache-2.0 | 同 thorndike-core | 与 thorndike-core 共享 |
| `roxmltree` | 0.21.3（`=0.21.3`） | 术语/人名 TBX 只读 XML 解析 | MIT OR Apache-2.0 | 同 thorndike-core | 与 thorndike-core 共享 |
| `serde`（`derive`） | 1.0.230（`^1.0`） | JSON/结构体序列化 | MIT OR Apache-2.0 | 手写序列化（不推荐） | 编译期 proc-macro |
| `serde_json`（含 `preserve_order`） | 1.0.157（`^1.0`） | JSON 输出与状态读写 | MIT OR Apache-2.0 | 同 thorndike-core | 与 thorndike-core 共享；`indexmap` 同在树中 |
| `sha1` | 0.11.0（`=0.11.0`） | 上游快照/历史哈希兼容 | MIT OR Apache-2.0 | 仅新算法时可去（需迁移既有夹具） | 纯 Rust，体积小；与 `sha2` 共享 `cpufeatures` 部分版本 |
| `sha2` | 0.11.3（`^0.11`） | 哈希与摘要校验 | MIT OR Apache-2.0 | 同 thorndike-core | 与 thorndike-core 共享 |
| `tokio`（`rt-multi-thread`、`macros`、`time`、`fs`、`process`、`io-util`） | 1.55.0（`^1.54`；2026-12-26 由 1.54.2 升） | 网络抓取与异步 I/O | MIT | `async-std`/标准线程（生态与行为需重验） | 依赖 mio/windows-sys；release 体积较大 |
| `unicode-casefold` | 0.2.0（`^0.2`） | 大小写折叠（排序/去重键） | MIT/Apache-2.0 | 仅 ASCII 折叠（不满足 Unicode 要求） | 纯 Rust，体积小 |
| `unicode-normalization` | 0.1.26（`^0.1`） | NFC 规范化与排序键 | (MIT OR Apache-2.0) AND Unicode-3.0 | 同 thorndike-core | 与 thorndike-core 共享 |
| `ureq` | 3.6.0（`=3.6.0`） | 同步 HTTP 客户端（rustls TLS；默认 10MB 响应体上限） | MIT OR Apache-2.0 | `reqwest`（异步/重依赖）或 `curl`（系统依赖） | 传递依赖 rustls/aws-lc-rs 等，体积增加 |
| `proptest`（仅 dev-dependencies） | 1.12.0（`^1`） | 性质测试（termbase/Merkle） | MIT OR Apache-2.0 | 手写随机用例（覆盖稳定性下降） | 仅测试构建；引入 bit-set/bit-vec/cpufeatures/getrandom 等测试期重复版本 |

## 供应链约束

* `Cargo.lock` 入库，CI 一律 `--locked`；新增直接依赖须同步更新本表并复跑 `cargo deny check` 与两 crate 覆盖率门禁。
* `cargo deny check` 为硬门：`advisories`、`bans`、`licenses`、`sources` 全部通过；`deny.toml` `[graph].targets` 仅 `x86_64-unknown-linux-gnu` 与 `x86_64-pc-windows-gnullvm`（ADR-0156）。
* 重复版本现状：normal 依赖树存在两组 `windows-link`/`windows-sys` 传递版本（`windows-link 0.2.1` 经 `windows-sys 0.61.2`，`windows-link 0.101.0` 经 `windows-sys 0.101.0`；`anstream` 与 `tokio`/`mio` 链），旧版在 `deny.toml` 以精确版本 `skip` 登记；dev-dependencies 的 `proptest` 另带来 `bit-set`/`bit-vec`/`cpufeatures`/`getrandom` 测试期双版本，不进入发布二进制；锁文件另含 `windows-sys 0.52.0`（未进入所检目标的构建图）。
* 生产与部署只用 Rust 构建产物；跟踪代码不含 Node.js / Python 运行时，CI 仅以 Bun 运行 markdownlint 工具；`script/`、`state/`、`_sources/` 为 gitignore 本地草稿/运行态/底本，不参与构建、测试与发布。
* 构建产物策略（ADR-0173）：`[profile.dev] debug = "line-tables-only"` 与 `[profile.dev.package."*"] debug = 0`（压降开发／测试产物体积，保留本仓行号调试）；release 按 crate 分档预算 `thorndike` ≤10 MB、`sep` ≤16 MB（含完整上游命令面，体积实测见 `specs/089-cache-build-cleanup-optimization/results/2026-12-31-cache-build-metrics.json`）；`[profile.release]` 维持 `lto = "thin"`、`codegen-units = 1`、`strip = "symbols"`、`panic = "abort"`、`trim-paths = "object"`。
* `[workspace.lints.cargo] unused_dependencies = "deny"`（Cargo 1.100 内建 lint；2026-12-27 `cargo check --locked --all-targets` 零未用依赖）；`[build] warnings = "deny"`（Cargo 1.97，本地 lint 警告即失败）。CI 的 `windows-gnullvm` 作业在 windows-latest 上以 SHA256＋字节数双因子校验 llvm-mingw 20261215 后 `Expand-Archive` 解包（PowerShell，无 GNU 工具）。
* 工具版本固定：`cargo-deny 0.22.3`、`cargo-llvm-cov 0.9.4`、`markdownlint-cli2 0.25.0`、Bun `1.5.0`（`ci.yml` env：`CARGO_DENY_VERSION`／`CARGO_LLVM_COV_VERSION`／`MARKDOWNLINT_CLI2_VERSION`／`BUN_VERSION`）；`bunx` 每次解析传递依赖与 `cargo install` 每次从注册表编译的残余供应链风险见 ADR-0141，后续以锁文件/校验和或固定 action 加固。
