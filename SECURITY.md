# 安全策略

## 支持范围

| 版本 | 状态 |
| ---- | ---- |
| `main` 分支 | 接收安全修复与依赖升级 |

## 报告漏洞

请通过本仓库 GitHub Security Advisories（“Report a vulnerability”）私下报告，不要在公开 issue 中披露未修复细节。报告请尽量包含：

* 受影响的组件（`thorndike-core`／`sep-core` 源码、GitHub Actions 工作流或依赖）；
* 复现步骤与影响评估；
* 建议的修复方向（如有）。

维护者将在确认后更新依赖、补充测试并发布修复记录；`cargo deny check` 与 Dependabot 用于持续监控 RustSec 公告与依赖版本漂移。

## 安全基线

* `#![forbid(unsafe_code)]` 与 workspace `unsafe_code = "forbid"`；CI 以 `-D unsafe_code` 复验。
* **只读与写盘边界**：`thorndike check *` 与 `thorndike tei check` 只读，不修改仓库；`thorndike tei project --out <FILE>` 只写入显式输出目标；`thorndike termbase render` 无 `--out` 且直接原子替换 `zh/shu-yu-biao.md`、`zh/ren-ming-biao.md`（当前靠 `E_TB_HEADER` 剖面门 fail-closed，不得在本书仓库运行）。`sep-core/` 为 SEP-CN 全量独立复用的完整工具内核：`sep fetch`（联网下载并写盘）、`sep clean`（删除未跟踪垃圾/缓存）、`sep task`（清空/写入任务与文档）、`sep termbase`（写 TBX 与 Markdown 登记册）、`sep check terms --write`（仅在显式 `--write` 时刷新入库报告）等命令具有写盘或网络能力；`sep check --all` 默认只读（2026-12-30 修复）。上述命令均不属于本书 CI 门禁；调用前须遵守 `rules/06-governance.md` 的破坏性动作前置确认与干跑要求。
* 不执行仓库内任意脚本；仓库不以既有 OCR／本地 LLM 输出作转写底稿，材料获取仅按项目规则由受控命令完成。
* 依赖版本由 `Cargo.lock` 锁定，CI 使用 `--locked`；许可证与来源由 `cargo deny check` 强制校验；直接依赖清单见 `DEPENDENCIES.md`。
* **工具链铁律（ADR-0156）**：构建链只用 LLVM 系列工具（Windows 宿主 `x86_64-pc-windows-gnullvm`＋llvm-mingw 的 clang／lld／llvm-ar＋Ninja；Linux 链接驱动 clang／默认 lld），淘汰 MSVC 通道、禁 GNU 构建工具；`deny.toml` 目标仅 `x86_64-unknown-linux-gnu` 与 `x86_64-pc-windows-gnullvm`；`thorndike check toolchain` 为硬门。
* 仓库跟踪内容不含生产用 Node.js / Python / Bun 运行时代码；CI 仅以 Bun 运行 markdownlint；`script/`、`state/`、`_sources/` 为 gitignore 本地层；底本 PDF 仅存本地 `_sources/`，不随仓库分发。
* 漏洞处置与安全扫描遵循 `rules/05/rust-engineering.md`、`rules/06-governance.md` 与 `GOVERNANCE.md`；CI 工作流固定第三方 action 提交，权限最小化并关闭 checkout 凭据持久化（`.github/workflows/`）。
