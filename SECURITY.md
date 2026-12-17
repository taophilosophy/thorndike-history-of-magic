# 安全策略

## 支持范围

| 版本 | 状态 |
| ---- | ---- |
| `main` 分支 | 接收安全修复与依赖升级 |

## 报告漏洞

请通过本仓库 GitHub Security Advisories（“Report a vulnerability”）私下报告，不要在公开 issue 中披露未修复细节。报告请尽量包含：

* 受影响的组件（`thorndike-core` 源码、GitHub Actions 工作流或依赖）；
* 复现步骤与影响评估；
* 建议的修复方向（如有）。

维护者将在确认后更新依赖、补充测试并发布修复记录；`cargo deny check` 与 Dependabot 用于持续监控 RustSec 公告与依赖版本漂移。

## 安全基线

* `#![forbid(unsafe_code)]` 与 workspace `unsafe_code = "forbid"`；CI 以 `-D unsafe_code` 复验。
* 检查器为只读操作，不写入仓库；不执行外部下载或脚本。
* 依赖版本由 `Cargo.lock` 锁定，CI 使用 `--locked`；许可证与来源由 `cargo deny check` 强制校验。
* 仓库不含生产用 Node.js / Python / Bun 运行时代码；底本 PDF 仅存本地 `_sources/`，不随仓库分发。
