# 082 — 质量债专项治理（Markdown 表格式与 sep-core 重复逻辑／路径适配）

* 编号：`specs/082-quality-debt-remediation`；立项日期：2026-12-21；状态：planned（仅立项与边界，执行另批）
* 上位：`rules/00-book-project.md`、`rules/08-intent-first.md`、`rules/05/rust-engineering.md`、`rules/06-governance.md`；ADR-0142
* 关联：`specs/081-sep-cn-full-reuse-and-flow-rehearsal/`、`thorndike-core/README.md`、`sep-core/BOOK-ADAPTATION.md`

## 0 方向声明（`rules/08-intent-first.md` §1）

| 字段 | 内容 |
| ---- | ---- |
| 意图复述 | 用户要求对整个项目做安全审计与质量审查、避免手动 hack、提出改进建议并全局复核落地；R11 批准将长期质量债单独立项治理，不在安全整改中机械改写 `en/`／`zh/`。 |
| 目标 | ① 建立 Markdown 表格式债的分类清单与可审阅清理路径；② 消除 `sep-core` 中重复且已漂移的实现（如 `rebuild_catalog`／`catalog`、`gen_en_summary`／`catalog`、`summary_sync` 与路径常量）；③ 明确本书布局（`Volume_*` 卷目录）与 SEP-CN 单字母目录假定的适配边界，防止未适配门禁假绿。 |
| 非目标 | 不自动 `--fix` 任何 `en/`／`zh/` 文档；不重写历史 ADR；不在本专项中修改译文或正文内容；不以本专项替代 `thorndike check repo` 门禁。 |
| 验收判据 | ① 生成 markdownlint 按规则/目录的可复核清单（命令＋基线数字＋抽样复核记录）；② 重复逻辑有唯一实现或明确上游归属，旧实现删除前有 parity 证据；③ `sep-core` 未适配方检查器在 `BOOK-ADAPTATION.md` 与检查器清单中有明确“不适用／待适配／有效”标记，无“空跑绿”；④ 全部改动通过 `fmt`／`clippy`／`test`／`deny`／`thorndike check repo` 及 082 专项验收。 |
| 作废条件 | ① 发现机械改写导致语义变化或未经人审的 `en/`／`zh/` 改写；② 基线数字无命令复算；③ 以关闭规则代替修债；④ 未登记上游归属的重复实现。 |
| 约束与代价 | 中文/英文文档禁止直角引号；不新增 Python 工具（工具用 Rust，禁 `unsafe`）；只改任务相关文件；破坏性/批量动作先干跑并取得用户批准；成本由本专项承担，不影响 D-13/001 转写进度。 |
| 适用规范基线 | `rules/standards.json`：ISO/IEC 5055:2021（自动源码质量度量）、ISO/IEC 25010:2023（仅工具质量）、GB/T 8567-2006、GB/T 38674-2020；Markdown/排版：`rules/02-style.md`、ADR-0121；质量债登记：`rules/08-intent-first.md` §10、ADR-0033。未作认证声明。 |

## 1 当前基线（2026-12-21 实测）

* 默认 markdownlint 面（`bun "$HOME/.bun/.../markdownlint-cli2-bin.mjs" --config .markdownlint-cli2.jsonc`）：2026-12-23 复测 **44,068 issues／120 files**（2026-12-21 首测 44,063／120）；主要 `MD055` 表头／分隔管对齐、`MD056` 表格列数、`MD060` 表格对齐；`en/` 硬门（`--no-globs "en/**/*.md"`）9 文件 0 issue。
* `sep-core` 独立副本基于 SEP-CN `9c61660f9`，2026-12-21 安全整改已回移 `bff50fc1d` 并加本地补丁（ADR-0141）；`BOOK-ADAPTATION.md` §3 已列明大量依赖 SEP-CN 语料／布局的门禁在本书不适用或待适配。
* 重复逻辑已知：`rebuild_catalog.rs` 的简化 HTML4 字符表 vs `checks/catalog.rs` 全表；`checks/gen_en_summary.rs` 与 `checks/catalog.rs` 的标题/摘要；`summary_sync.rs` 与 `checks/catalog.rs` 的 `find_zh_doc` 等。

## 2 工作项（执行批次待另批）

1. **表格式债清理**：按目录/规则分类，优先规则/规格文档（`rules/`、`specs/`）逐文件评审；引号/空白/表格分隔线分离；不得对 `en/`、`zh/` 跑 `--fix`；清理前后保存基线命令与数字。
2. **sep-core 去重**：为 `rebuild_catalog`/`catalog`、`gen_en_summary`/`catalog`、`summary_sync`/`catalog` 建 parity 夹具，先统一到单实现（Rust，禁 `unsafe`）；若上游已实现，优先回移或提交上游；不得再增第三份实现。
3. **路径适配**：明确 `sep-core` 各检查器适用的目录模型；本书布局（`Volume_*`）下的门禁要么适配为可选 root 发现，要么在 `BOOK-ADAPTATION.md` 标为“不适用／待适配”，并确保 `sep check --all` 不被误用为本书门禁。
4. **CI 与文档**：`rules/05/ci-workflows.md` 记录基线；CI 仅对 `en/` 设硬门、默认面保持告警级；不为通过而关规则（ADR-0121）。

## 3 证据与门禁

* 执行时每条命令、输出摘要、前后基线、抽样文件清单写入 `specs/082-quality-debt-remediation/results/`；
* 收工门禁：`cargo fmt --all -- --check`、`cargo clippy --all-targets --locked -- -D warnings -D unsafe_code`、`cargo test --locked`、`cargo deny check`、`thorndike check repo`／`all`、`sep termbase` 六项；表格式专项另附复测数字与人工抽样记录；
* 不改写 `rules/adr/` 历史条目；规则/门禁变更须另立 ADR 并更新规则索引。
