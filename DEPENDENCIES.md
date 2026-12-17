# 直接依赖清单

本文件按 `rules/05/rust-engineering.md` R3.1 登记 `thorndike-core` 的直接依赖、许可证、替代方案与构建影响。版本以 `Cargo.lock` 为准；工具链随 `rust-toolchain.toml` 使用最新 stable。

| 依赖 | 版本 | 用途 | 许可证 | 替代方案 | 构建/体积影响 |
| ---- | ---- | ---- | ---- | ---- | ---- |
| `clap`（`derive`） | 4.6 | 命令行参数解析与子命令 | MIT OR Apache-2.0 | 手写参数解析（可去依赖但易错、缺 `--help`） | 编译期 proc-macro，release 增量很小 |
| `regex` | 1.13 | 页锚点、脚注、SUMMARY 链接、边注粗体行匹配 | MIT OR Apache-2.0 | 手写扫描器（维护成本高） | 有限自动机，无回溯；体积约数百 KB |
| `roxmltree` | 0.21.3 | TBX 术语／人名库的只读、命名空间感知 XML 解析（ADR-0129） | MIT OR Apache-2.0 | 手写 XML 解析器（无法可靠处理命名空间、实体与良构性，且易把坏库判绿） | 纯 Rust、禁止 `unsafe`、默认关闭 DTD／外部实体；仅复用已在树中的 `memchr` |
| `serde_json` | 1.0 | JSON 信封、`sources.json` 与 JSONL 台账解析 | MIT OR Apache-2.0 | 手写 JSON 解析（风险高，不建议） | 保留默认 BTreeMap 顺序，已移除 `preserve_order`（去掉 `indexmap`） |
| `sha2` | 0.11 | 底本 PDF SHA-256 流式校验；TBX 推荐 `id` 的 `SHA-256(key)` 前缀 | MIT OR Apache-2.0 | 系统 `sha256sum`（跨平台不稳、引入外部进程） | 纯 Rust 实现，含 `digest` 生态 |
| `unicode-normalization` | 0.1.26 | TBX 渲染排序键的 NFC 折叠（`(NFC 折叠 key, key, id)`；ADR-0129） | (MIT OR Apache-2.0) AND Unicode-3.0 | 仅 ASCII 折叠（不满足本书剖面 NFC 要求，变音符键排序不可复现） | 纯 Rust；传递依赖 `tinyvec`（Zlib OR Apache-2.0 OR MIT） |

## 供应链约束

* `Cargo.lock` 入库，CI 一律 `--locked`。
* `cargo deny check` 作为硬门：`advisories`、`bans`、`licenses`、`sources` 全部通过；禁止重复版本（当前 `cargo tree -d` 为空）。
* 生产与部署只用 Rust 构建产物；仓库内不存在 Node.js / Python / Bun 运行时代码。`script/` 为本地草稿层（gitignore，不入库），不参与构建、测试、CI 与发布。
* 新增直接依赖须同步更新本表，并重跑 `cargo deny check` 与覆盖率门禁。
