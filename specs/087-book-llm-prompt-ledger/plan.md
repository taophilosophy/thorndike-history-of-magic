# 087 实施计划

1. 立卡与范围（本目录 `spec.md`）：明确书籍版提示词、账本字段与守恒判据。
2. 规则再基线（ADR-0157）：`rules/02-style.md`、`rules/04-translation-workflow.md`、`specs/060/checklists/q3-grammar.md`、`rules/reference/translation-methodology/` 同步 SEP-CN 新版并保留本书适配注。
3. 提示词模板：`fan-yi-mu-ban.md`（ST1／ST2／ST3、D-1…D-16、书籍版不可改清单、账本字段）。
4. 工具对接：`sep-core/` 移植 `ledger.rs` 与 `tr-02` 账本硬门、`grammar.rs` 强校验、`prose.rs` 表格与脚注覆盖；`cargo fmt`／`clippy`／`test` 全绿。
5. 只读预演：对现有 `en/` 任选一章跑 `sep ledger init`（不写 `zh/`），核对页锚与脚注键抽取口径；结果留 `results/`。
6. 收口：`thorndike check repo`、`sep termbase check`、markdownlint 只读、`cargo test --locked`；提交并推送；远端 CI 复核。
