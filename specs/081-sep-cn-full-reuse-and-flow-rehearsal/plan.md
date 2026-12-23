# 081 实施计划

## 阶段

| 阶段 | 内容 | 状态 |
| ---- | ---- | ---- |
| 批 1 规范与布局 | ADR-0134／0135／0136；layout／rules/01／rules/00／ADR README；四次再基线增补（0116／0118） | 完成 |
| 批 2 sep-core | 161 文件独立副本；workspace 依赖并集；`deny.toml`；构建；`#[ignore]` 59 项语料测试；`BOOK-ADAPTATION.md` | 完成 |
| 批 3 术语人名库 | 10 件 TBX 附属件＋2 登记册快照；`sep termbase` check／render／check-md 验证 | 完成 |
| 批 4 数据表与规格／技能 | `tools/data/` 8 件；7 份流程规格核心文本复刻；11 技能迁 `.specify/skills/`；`specs/README.md` | 完成 |
| 批 5 CI 与文档 | `ci.yml` termbase 六项与覆盖率分 crate；`rules/05/ci-workflows.md`；`AGENTS.md` 当前阶段；`CHANGELOG.md`；`NOTICE` | 完成（CI 实测待远端） |
| 批 6 沙盘与门禁 | 六轴／qchain／exam checks／repo 检查；证据落 `results/` | 完成 |
| 后续 | 翻译试金石（用户另批）；双内核去重与 sep layout／stages 适配；上游同步；旧 `thorndike termbase` 清理 | 待批 |

## 回退

* 整批可按提交组 `git revert`；回退后恢复至 `c10ae19` 状态（单 crate、空术语库、无复刻规格与技能）。
* 各子批亦相对独立：术语库快照提交、sep-core 提交、规范提交可分别回退。
