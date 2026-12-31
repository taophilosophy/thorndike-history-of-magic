# 方法论 v3.0.0 对齐：开工询问、证据四件套与采纳登记（ADR-0174）

本文件是 `translation-methodology` v3.0.0 在本书的落地记录；流程正文见 [04-translation-workflow.md](../04-translation-workflow.md)，阶段映射见 [09-process-standard.md](../09-process-standard.md) §2.3。

## 1. 开工询问（方法论第 0 步，硬性）

任何新卷、新章节、新批次或重译战役开工前，必须先完成询问并留记录；不得用“项目默认值”代填核心项（`project_spec` 默认值只作草案，须经委托方确认）：

* **核心 6 项**：读者与用途、范围与对应程度、质量等级与验收判据、语域与风格、许可／保密／AI／署名、审校配置与独立性（定义见 `rules/reference/translation-methodology/SKILL.md` 第 0 步）。
* **其他必问**：术语与专名政策（两登记册／TBX 剖面）、引文与译注政策（页锚、脚注、译者注释圈号）、交付格式与技术处理、样本与批次、既有中文译文使用边界、时间／预算／责任人与批准人。
* **记录**：写入 `.work/brief/inquiry.md`（模板 `rules/reference/translation-methodology/assets/templates/11-inquiry-record.md`）或任务 JSON 的 `evidence` 首条；未答项标 `[待确认]` 并阻塞相关阶段；核心 6 项不得以 `[假设]` 代替。
* **与项目规格的关系**：`project_spec` 16 字段是强制机检面；询问记录是其来源证据，两者不一致时以询问记录为准并补正 `project_spec`。

## 2. 证据四件套（完成判据）

本书完成判定除任务 JSON `steps`、`journal` 与 CI 外，须能回答方法论“四件套”：

1. **源审计与版本钉**：`baseline/sources.json`／`alt-sources.json` 58 本版本钉、源审计结论与缺陷处置（勘误表／补丁池）。
2. **术语与风格基线**：两登记册／TBX 剖面、术语快照哈希、风格表与关键决策。
3. **审校与质量评估**：`rv-*`／`sg-*` 凭证、评分卡、Critical 数、阈值与残余风险。
4. **交付签收**：交付物哈希、签收记录、清理确认。

四件套原始记录按本书保留策略存 `state/`、`tasks/`、`specs/` 与受控档案；`rules/08-intent-first.md` §14 的“可判性四件套”用于规则与门禁设计，两者不得混称。

## 3. 方法论采纳与裁剪登记

本书采纳 `translation-methodology` v3.0.0 作为参考基线（`rules/reference/translation-methodology/`，同源 Agent Skill 布局）。采纳范围：P0–P10 流程、七维错误分类、指标编号 M-01…M-33、去欧化 D-1…D-16、LLM 账本与工程治理、TBX／XLIFF／TMX、统计与 MQM 对齐。裁剪与偏离：本书以 `ex-04`＋`tr-*`＋`rv-*`＋`sg-*` 状态机执行（P0–P10 映射见 [09-process-standard.md](../09-process-standard.md) §2.3）；本书无 `html/` 冻结面，`ex-04` 按 `rules/00-book-project.md` §8.3 改读 `en/` 与 `baseline/`；全项目双审豁免（V06）沿用 SEP-CN；不采用 Q-A／Q-B／Q-C 命名而用 `project_spec.qa_level`；不采用方法论默认权重而用 `rules/qa-scorecard.json`。变更须走 ADR（见 ADR-0174）。
