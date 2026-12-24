## 变更

<!-- 说明改了什么、为什么改；关联任务号、规格号或 ADR。 -->

## 影响面

- [ ] 原文转写／页级与版式台账
- [ ] 译文／体例／术语
- [ ] Rust 工具或门禁
- [ ] CI／发布／供应链
- [ ] 文档／治理／规则／ADR

## 证据

- [ ] `cargo test --locked`
- [ ] `cargo clippy --all-targets --locked -- -D warnings -D unsafe_code`
- [ ] `cargo deny check`
- [ ] `thorndike check repo`（本地全量用 `check all`）
- [ ] `sep termbase check --kind terms|persons --idempotent`、`sep termbase render --kind terms|persons --check`、`sep termbase check-md --kind terms|persons`（如涉及 TBX／登记册）
- [ ] markdownlint 只读（`en/` 硬门 0 issue；默认面记录基线）
- [ ] 如涉及标准：`rules/standards.json` 与 `rules/README.md` 是否同步

## 约束确认

- [ ] 未修改 `C:\Users\ykla\Documents\SEP-CN`（只读）
- [ ] 未提交 `_sources/`、`state/`、`script/`、`target/` 或临时物
- [ ] 未以既有 OCR／本地模型输出作转写底稿
- [ ] 未写“未核证即符合某标准”
- [ ] 破坏性动作已先干跑并留证据
