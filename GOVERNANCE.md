# 治理

本文件说明本仓库的决策、角色、变更与发布治理。上位文件是 `.specify/memory/constitution.md` 与 `rules/`（覆盖层 `rules/00-book-project.md`）；冲突时以上位为准。

## 角色

| 角色 | 职责 |
| ---- | ---- |
| 维护者（Maintainer） | 合并变更、管理发布、处理安全报告、维护 ADR 与规则 |
| 贡献者（Contributor） | 提交原文转写、译文、校对、工具、文档与缺陷修复 |
| 审查者（Reviewer） | 按 `rules/04`、`rules/07`、`rules/10` 与 `specs/060` 复核译文与工程变更 |
| 安全响应者 | 按根目录 `SECURITY.md` 处理漏洞报告与凭据事件 |

当前维护者与代码所有权见 `.github/CODEOWNERS`；维护者变更须经现有维护者同意并更新该文件。

## 决策

1. **宪法与规则优先**：日常决策按 `rules/README.md` 的规范层级；结构、流程、标准与不可逆动作走 ADR（`rules/adr/`，只追加）。
2. **知难行易**：新任务先写方向声明（目标／非目标／验收判据），再选手段；含糊先问不猜（`rules/08-intent-first.md`）。
3. **单一事实源**：目录结构看 `baseline/toc.json`（三语 `SUMMARY.md` 为 `thorndike summary build` 装配产物、禁手改；宪法 III v1.3.0，ADR-0168）；术语与人名看 `baseline/termbase/terms.tbx`／`persons.tbx`（`zh/shu-yu-biao.md`／`zh/ren-ming-biao.md` 为装配产物）；底本与版本钉看 `baseline/sources.json`／`baseline/alt-sources.json`；任务看 `tasks/`；标准看 `rules/standards.json`；根级布局看 `rules/layout.json`。
4. **可追溯**：变更须有 commit、证据与必要的 ADR／任务记录；不以口头结论替代证据。`_sources/`、`state/`、`script/`、`target/` 不入库。
5. **ADR 编号分界**：`0001`–`0126` 继承 SEP-CN 同号；`0127` 起为本仓自有；上游新 ADR 不按原号继承（`rules/adr/README.md`、`rules/00-book-project.md` §9.2）。

## 变更与评审

* 小步提交，中文一行提交信息；只提交相关文件（`rules/06-governance.md`）。
* 原文转写与译文变更按 `specs/001-critical-en-base-text/`、`rules/04` 的状态与验收执行；工程变更按 `rules/05` 的门禁与 `rules/06` 的并发纪律执行。
* 破坏性动作（结构重排、批量改写、改工作流、改数据格式）逐项前置确认；先干跑、后执行、再复算。
* 评审以 `cargo test --locked`、`cargo clippy --all-targets --locked -- -D warnings -D unsafe_code`、`cargo deny check`、`thorndike check repo`、`sep termbase check --kind terms|persons --idempotent`／`render --check`／`check-md`、markdownlint 只读与 CI 为机器判据；人审负责语义、体例与学术判断。
* 修改 CI 工作流须同步更新 `rules/05/ci-workflows.md`，并以 YAML 解析校验或等价方式验证语法。

## 发布

* 版本遵循 SemVer 2.0.0；变更记录见 `CHANGELOG.md`（Keep a Changelog 1.1.0 体例）。
* 本项目当前无自动发布流水线；任何 tag／发布动作须先经用户批准并留证据。
* 发布前复跑工程门禁与相关检查器，按 `rules/05/ci-workflows.md` 核对。

## 安全

* 漏洞报告走 GitHub 私密漏洞报告（见根目录 `SECURITY.md`）。
* 不在 issue、PR、日志或提交中放置令牌、密码、私钥或个人信息。
* 供应链事件、依赖撤回与工具链漂移按 `rules/06-governance.md` 与 `rules/05/rust-engineering.md` 登记。
* 安全扫描工作流（CodeQL、Scorecard、Dependabot、dependency-review）为分析类或依赖治理，见 `rules/05/ci-workflows.md`。

## 标准与合规

* 标准采用“条款级对标，不认证”（Q3 裁 A）；不声称 ISO／GB 认证或等级保护测评。
* 标准登记只改 `rules/standards.json`；条款落点与研读见 `rules/10-standards-clauses.md` 与 `rules/README.md`。
* 许可与版权：本仓库代码依根目录 `LICENSE` 与 `NOTICE`（含 SEP-CN 规则与工具的 BSD-2-Clause 归属）；译本与原文使用见 `RIGHTS.md`。

## 来源与归属

本仓库规则与部分工具/文档复用自 SEP-CN 项目（BSD-2-Clause，见 `NOTICE`）；对 SEP-CN 目录只读，不得修改（用户 2026-12-16 裁定）。上游基线与再基线记录见 `rules/adr/0127`、`0128`、`0131`。
