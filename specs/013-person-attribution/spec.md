# 013 人名归属遗留证据容器

- 状态：legacy（非活任务；SEP-CN `specs/013` 未随本书复刻，本文件为 2026-12-30 全仓审计 D-04 补建的最小容器说明）。
- 本目录 `results/` 保存 `sep check terms` 的人名报表基线：`person-missing.txt`、`person-dangling-first.txt`、`person-terminal-2026-11-26.tsv`（历史日期快照，不应被无声覆盖）。
- 写入纪律：`sep check` 默认只读；仅显式 `sep check terms --write` 会刷新这些报告，刷新须单独提交并说明基线变更（`rules/06-governance.md`）。
- 上游参照：SEP-CN 同名规格（未复刻）；本书人名规范见 `rules/03-terminology.md`、`baseline/termbase/persons.tbx`。
