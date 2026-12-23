# 081 任务清单

| 号 | 任务 | 判据 | 状态 |
| ---- | ---- | ---- | ---- |
| 081-01 | 四次再基线与上游新增 ADR 处置 | ADR-0134；0116／0118 增补；0128／0129／0130 分类 | 完成 |
| 081-02 | sep-core 161 文件完全独立复制与 workspace 接入 | 构建绿；`cargo test` 绿（59 ignored）；`clippy`／`deny` 绿 | 完成 |
| 081-03 | 术语／人名库快照与 termbase 流程复刻 | `check --idempotent` 两库绿；`render --check`、`check-md` 两册绿 | 完成 |
| 081-04 | 六轴数据表 `tools/data/` 复用 | 8 件入库；六轴审计沙盘 exit 0 | 完成 |
| 081-05 | 流程规格 7 份复刻与 11 技能迁移 | 文件就位；doc-size 0 issue；适配注齐备 | 完成 |
| 081-06 | CI／门禁／规则／布局同步 | `rules/00` §6／§8／§9、`rules/01`、layout、`ci.yml`、`rules/05/ci-workflows.md` | 完成（CI 实测待远端） |
| 081-07 | 只读沙盘 | `results/sandbox-2026-12-20.md`＋`results/sandbox/*.json` | 完成 |
| 081-08 | 门禁复跑与证据 | `results/evidence-2026-12-20.md` | 完成 |
| 081-09 | 翻译试金石（≥3 件） | 用户另批 | 待批 |
| 081-10 | 双内核去重与 sep layout／stages 适配 | 另立任务卡 | 待批 |
