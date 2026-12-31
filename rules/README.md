# 规则目录

> **本书适配注（ADR-0127／ADR-0128／ADR-0131，2026-12-19）**：本规则库继承自 SEP-CN（BSD-2-Clause，见 `NOTICE`），历经首轮 `86517e6`、二次 `a1c9a40ac`、三次 `46d855e93` 再基线。本文件及多数继承规则中的 SEP-CN 项目专有路径（`html/`、`zh/mu-lu-s.md`、`zh/<letter>/`、`tools/`、`sep-core/`、`public/` 等）、命令（`sep …`）与规格链接（`specs/NNN-*`，除本仓 `000-book-project-bootstrap`、`001-critical-en-base-text`、`060-six-axis-quality-gates` 外）属 SEP-CN 原项目，本仓未携入，不构成活引用；本书适用映射与豁免以 `rules/00-book-project.md` §8 为准，再基线纪律见其 §9，冲突时以该文件为先。

本目录是本书继承自 SEP-CN（斯坦福哲学百科全书）的规则库存放处（项目覆盖层为 `rules/00-book-project.md`）。任何体例、结构、流程、治理问题，先查这里，并按适配注阅读 SEP-CN 专有条文。

## 规范层级

发生冲突时，按以下优先级裁决（上位覆盖下位）：

1. **项目宪法** `.specify/memory/constitution.md` —— 七项核心原则（零信任、可追溯、单一事实源、流程先行、失败显式化、体例即契约、知难行易）。修订须在提交信息中注明“修订宪法 vX.Y”并说明理由。
2. **本书覆盖层** `rules/00-book-project.md` —— 书籍版特定规则；与继承规则冲突时以本文件为准，并载有适配表（§8）与再基线纪律（§9）。
3. **继承规则** `rules/`（`01`–`11`、`05/` 子目录与 `adr/`）—— 宪法的操作性展开；其中 SEP-CN 专有内容按 `rules/00-book-project.md` §8 读作对应、待建或豁免。修订须走 ADR（见 `rules/adr/`）。
4. **各工程规格** `specs/<NNN>-*/` —— 某项工程的规格、计划与验收清单，只约束该 feature；索引见 `specs/README.md`。
5. **README.md** —— 面向访客的项目说明，不承载规则。

## 规则索引

| 文件 | 内容 | 约束对象 |
| ---- | ---- | -------- |
| [00-book-project.md](00-book-project.md) | **本书覆盖层**：项目对象与底本、转写规则、GitBook 目录与命名、页码脚注、任务与状态机、检查工具、提交发布、继承规则适配与豁免（§8）、再基线与适配纪律（§9） | 全部会话 |
| [01-repository-structure.md](01-repository-structure.md) | 仓库结构、目录职责、命名、SUMMARY 与分类目录、单体文件治理（本书根级表与 `rules/layout.json` 同源） | 全部贡献者 |
| [02-style.md](02-style.md) | 编写体例：引号、空格、代码块、表格、图片 | 译文与说明页 |
| [03-terminology.md](03-terminology.md) | 术语治理：登记流程、落地差异处置（D1–D5、禁机械替换、差异查证；ADR-0036/0048）、审定引用须配对与库名如实（ADR-0088）、GB 标准库同判据（ADR-0089）、机检口径与引证库名如实检查（ADR-0090）、非英语原文查无留“—”为终态且输出为提醒（ADR-0087）；本书以 TBX 为唯一机器源，两 MD 为渲染产物 | 译文 |
| [04-translation-workflow.md](04-translation-workflow.md) | 翻译与三审三校流程、任务联动、重译纪律 | 翻译与校对会话 |
| [05/](05/index.md) | CI 工作流约定、本地工具清单、批量改写纪律、判定权与规则所有权、提交策略、**Rust 工程治理**（`05/rust-engineering.md`；2026-11-19 按 ADR-0004 拆为目录） | 全部会话 |
| [06-governance.md](06-governance.md) | 软件工程治理：单一事实源登记表、变更管理、并发会话纪律、质量门 | 全部会话 |
| [07-academic-norms.md](07-academic-norms.md) | 哲学学术规范：版本事实、引文文献、禁幻觉引文、结构完整、译注、审校挂钩 | 译文与校对会话 |
| [08-intent-first.md](08-intent-first.md) | 任务意图与方向先行（知难行易）：方向声明、先问不猜、手段后置、以验收判据验收、开工前标准文献启发式研读 | 全部会话 |
| [09-process-standard.md](09-process-standard.md) | 流程过程标准（12207 过程架构、15289 信息项五属性、1028 评审体系、1044 异常分类、15939 度量） | 全部会话 |
| [10-standards-clauses.md](10-standards-clauses.md) | 标准条款锚点与判定：CY/T 123 条款落点、CY/T 154 映射与机检子集、转写系统表、ISO 5060 评分卡／抽样／评估者、TBX 导出字段（ADR-0086） | 译文与校对会话 |
| [11-source-side.md](11-source-side.md) | 源侧工序规范（ex-01–ex-05，SEP-CN 网页抓取→转换链；本书按 §8 整篇不适用）：源审计五面与候选定性豁免清单（A–E 类，specs/064 G13）、格式闭合八项 | 源侧与源审计会话 |

## 规则地图（统一规范化存储，2026-10-27 分门别类）

每一类流程规则/文档有唯一存放位置；新增内容先归入对应类别，不散落。

| 类别 | 存放位置 | 内容 | 权属 |
| ---- | ---- | ---- | ---- |
| 宪法 | `.specify/memory/constitution.md` | 最高原则 | 治理会话 |
| 约束性规则 | `rules/00`–`11` + `rules/05/` + `rules/adr/`（决策记录）；单文件超 300 行/30KB 按主题拆为 `rules/0X/` 目录 | 可执行条文 + ADR 决策史 | 治理会话（修订走 ADR） |
| 判据机读件 | `rules/pipeline.json` | 22 作业节点（含 rv-03–rv-08 六轴，ADR-0079）、四类型、三档降级、`criteria_owner`——节点与判据唯一事实源（ADR-0068 W2 转正） | 治理会话（修订走 ADR） |
| 公理登记 | `rules/axioms.json` | P1–P33 公理 + 定理 + 退役映射 + 谓词映射——公理唯一登记册（整合 041/042/043 三套，ADR-0068 W6 转正） | 治理会话（修订走 ADR） |
| 事件模型 | `rules/journal-schema.json` | 六类事件、四节点类型、三档降级语义，`nodes_ref` 指 `pipeline.json`——事件日志模型唯一源（ADR-0068 W6 转正） | 治理会话（修订走 ADR） |
| 参考方法论 | `rules/reference/`（[engineering-doctrine](reference/engineering-doctrine/README.md)：G0-G5 门禁、32 条总纲、知难行易（00b）、FR/NFR、交付清单；[translation-methodology](reference/translation-methodology/README.md)：学术翻译方法论 v3.0.0，同源 Agent Skill 布局，PDF／AsciiDoc／PO→目标语 Markdown） | 方法论基线，**不具约束力**，采纳进 rules/ 才生效 | 全体可读 |
| 站点实现文档 | 本书无站点构建链（`rules/00` §8.2）；SEP-CN `specs/072-zola-site` 未复刻 | Zola 阅读站迁移、构建链与主题契约（**非规则**，冲突以 rules/ 为准） | 站点会话 |
| 工程规格 | `specs/<NNN>-*/spec.md`（+ plan/tasks/checklist）——含 [specs/005 全流程翻译与债务偿还规划书](../specs/005-translation-campaign/spec.md) | 单项工程规格与验收 | 该工程会话 |
| 管线契约 | `specs/<NNN>-*/contracts/cli.md` | 工具职责权属、CLI 行为 | 该工程会话 |
| 执行记录 | `specs/<NNN>-*/execution-log.md`（超限按 ADR-0004 拆为 `execution-log/index.md`；+ demo-log、分析记录） | 干执行凭证与流程修订输入 | 该工程会话 |
| 散页标准 | ~~`zh/fang-fa-lun/`~~ **已折叠收编（2026-11-15）** | 正反误用手册与分档裁定、别名重名 → [03](03-terminology.md)；缺陷分类 A–D → [07](07-academic-norms.md)；提交纪律细节 → [06](06-governance.md)；历史冻结版存 `rules/reference/`；`zh/fang-fa-lun/` 退役留存根 | 治理会话 |
| 任务状态 | `tasks/<slug>.json` | 翻译/更新任务 | 对应会话 |
| 进度汇总 | `zh/PROGRESS.md`（生成物，不手改） | `sep progress` 输出 | 管线 |

> 生成物不承载规则：`zh/PROGRESS.md`、Qoder 仓库 Wiki（`.qoder/repowiki`，2026-10-28 折叠退役，ADR-0015）均非事实源；与它们冲突时以本目录与 `specs/` 为准。

## 规范性引用标准（ADR-0041，2026-11-14 登记）

本仓库体例与流程条款的外部基准（机器事实源 `rules/standards.json` 的 `cited` 层，本表由其生成）。引用时以登记版本与检索日为准；标准修订须先核对代替关系再改登记册（ADR-0083）。研读凭证与官方扫描件存档 `specs/025-standards-alignment/bin/`。开工筛查即从本清单起查（命中即引条款号，不重读全集）；筛查→吃透→落地的约束性条文见 [08](08-intent-first.md) §13（ADR-0042）。

> 本书适配注（ADR-0131，2026-12-19）：本表继承自 SEP-CN 的 `rules/standards.json`；“落点”列中的 SEP-CN 路径与工具名（如 `sep-core/SUPPLY-CHAIN.md`、`rules/09` 中的 SEP-CN 节点）为继承原貌，本书按 `rules/00-book-project.md` §8 读作参照或待补映射；标准号、版本与状态对本书同样有效。联网复核记录见 `specs/000-book-project-bootstrap/results/2026-12-19-sep-cn-reuse-and-rules-revision.md`。

<!-- standards:begin -->
| 域 | 标准 | 版本/状态 | 落点 |
| ---- | ---- | ---- | ---- |
| 笔译服务 | ISO 17100:2015（+Amd 1:2017） | 修订中（90.92，2025-08-04；AWI 在研） | rules/04 |
| 笔译服务 | GB/T 19363.1-2022 | 现行（2023-07-01 实施） | rules/04 |
| 翻译质量评估 | ISO 5060:2024 | 现行（2024-02 发布） | rules/04 |
| 译后编辑 | ISO 18587:2017 | 现行；DIS 第2版（非人类译文输出）在票，预计 2026 年底 | rules/04 |
| 译后编辑 | GB/T 40036-2021 | 现行（2021-11-01 实施） | rules/04 |
| 翻译项目规格 | ISO 11669:2024 | 现行（2024-03） | rules/04 |
| 术语工作 | ISO 704:2022 | 现行 | rules/03 |
| 术语工作 | ISO 1087:2019 | 现行（2025 确认） | rules/03 |
| 术语工作 | ISO 10241-1:2011 | 现行（2022 确认） | rules/03 |
| 术语工作 | ISO 860:2007 | 现行（2021-11-16 确认，90.93；Edition 3） | rules/03 |
| 术语工作 | GB/T 10112-2019 | 现行；复审 2025-12-02 结论“修订” | rules/03 |
| 术语数据 | ISO 30042:2019 | 现行；第 3 版 CD 已通过转 DIS（30.99，2026-09-09） | rules/03 |
| 术语数据 | GB/T 44227-2024 | 现行（2025-02-01 实施）；MOD 采用 ISO 30042:2019 | rules/03 |
| 引文与参考文献 | ISO 690:2021 | 现行 | rules/07 |
| 引文与参考文献 | GB/T 7714-2025 | 现行（2026-07-01 实施） | rules/07 |
| 引文转写 | ISO 24229:2022 | 现行（2022-11） | rules/07 |
| 引文转写 | ISO 9:1995／233:1984（-3:2023）／259:1984／843:1997／3602:1989／7098:2015／15919:2001 | ISO 9:1995（+Amd 1:2024）90.92 修订中、ISO/FDIS 9 在研；ISO 233:1984 90.92、ISO/FDIS 233-1 在研，233-2:1993／233-3:2023 现行；ISO 259:1984 90.93（2022-06-29 确认）；ISO 843:1997 90.93（2026-04-27 确认）；ISO 3602:1989 90.93（2024-09-05 确认）；ISO 7098:2015 90.93（2026-06-16 确认）；ISO 15919:2001 现行，第 2 版 DIS 已通过转 FDIS（40.99，2026-07-01） | rules/07 |
| 量和单位 | ISO 80000-1:2022 | 现行（2022-12） | rules/02 |
| 量和单位 | SI Brochure 第9版 | 现行 | rules/02 |
| 量和单位 | GB 3100-1993 | 现行 | rules/02 |
| 量和单位 | GB/T 3101-1993 | 现行；复审 2026-03-02 结论“修订” | rules/02 |
| 量和单位 | GB/T 3102.1-13-1993 | 现行（推荐性；2017-03-23 起由 GB 转为 GB/T）；GB/T 3102.2–6、8–10-2026 等 9 项新版 2026-09-28／10-30 发布，2028-01-01 实施并代替对应 1993 分册 | rules/02 |
| 量和单位 | GB/T 8170-2008 | 现行 | rules/02 |
| 标点 | GB/T 15834-2011 | 现行；修订计划 20240034-T-360 暂缓 | rules/02 |
| 数字 | GB/T 15835-2011 | 现行（复审 2025-09-05 继续有效） | rules/02 |
| 拼音 | GB/T 16159-2012 | 现行 | rules/01 |
| 人名 | GB/T 28039-2011 | 现行 | rules/03 |
| 地名 | GB/T 17693.1-2008 | 现行 | rules/03 |
| 中英混排 | CY/T 154-2017 | 现行（2017-04-17 发布并实施；NPPA 标准全文封面与全国标准信息公共服务平台一致；部分转载页列 2017-11-03／2018-02-01，以标准原文为准） | rules/02 |
| 引文 | CY/T 122-2015 | 现行 | rules/07 |
| 中文译著 | CY/T 123-2015 | 现行（2015-01-29 发布并实施） | rules/04 |
| 学术出版 | CY/T 118-2015 | 现行 | rules/02 |
| 注释 | CY/T 121-2015 | 现行 | rules/07 |
| 表格 | CY/T 170-2019 | 现行（2019-07-01 实施） | rules/02 |
| 插图 | CY/T 171-2019 | 现行（2019-07-01 实施） | rules/02 |
| 校对 | CY/T 266-2023 | 现行 | rules/04 |
| 出版制度 | 图书质量保障体系（1997，署令第8号） | 现行 | rules/04 |
| 出版制度 | 图书质量管理规定（2004，署令第26号） | 现行有效（2004-12-24 公布，2005-03-01 施行；1997 版停止执行） | rules/04 |
| 记录管理 | ISO 15489-1:2016 | 现行；2026-11-06 转 90.92 修订中 | rules/09 |
| 记录管理 | GB/T 26162-2021 | 现行（2022-07-01 实施） | rules/09 |
| 记录管理 | GB/T 18894-2016 | 现行 | rules/09 |
| 记录管理 | DA/T 22-2015 | 现行 | rules/09 |
| 标识命名 | ISO/IEC 11179-5:2015 | 现行；DIS 第4版在票（2026-09-17） | rules/naming.json |
| 标识命名 | GB/T 18391.5-2009 | 现行 | rules/naming.json |
| 工程过程 | ISO/IEC/IEEE 12207:2026 | 现行（2026-04；2017 版 2026-04-29 废止） | rules/09 |
| 叙词表 | ISO 25964-1:2011 | 第2版在版（60.00，2026-10）；第2部分 2013 版现行 | rules/03 |
| 规则起草 | GB/T 1.1-2020 | 现行 | rules/README.md |
| 工程过程 | ISO/IEC/IEEE 29148:2018 | 现行（2018 版；2024 复审确认；DIS 在研） | specs 模板 |
| 工程过程 | ISO/IEC/IEEE 26514:2022 | 现行（2022 版） | specs 模板 |
| 工程过程 | ISO/IEC/IEEE 15289:2019 | 现行（2019 版；2025 确认；2026-06-11 转 90.92 修订） | specs 模板 |
| 语义标注 | ISO 24617-8:2016／-11:2021／-12:2025 | 现行：-8:2016 于 2022-05-08 确认（90.93）；-11:2021 发布（2026-07-15 进入系统复审 90.20）；-12:2025 发布（2025-01-08） | rules/04 |
| 日期时间 | GB/T 7408.1-2023 | 现行（2023-12-28 发布，2024-04-01 实施；全部代替 GB/T 7408-2005；IDT 采 ISO 8601-1:2019） | tasks/ |
| 日期时间 | ISO 8601-1:2019 | 现行（2019-02 发布；2024-06-05 确认；现 90.92 修订中；含 Amd 1:2022；ISO/CD 8601-1 在研） | tasks/ |
| 用字 | 通用规范汉字表（2013） | 现行 | rules/02 |
| 人名 | 《世界人名翻译大辞典》（新华社译名室，2007 修订） | 工具书 | rules/03 |
| 译文质量 | GB/T 19682-2005 | 现行（复审 2023-12-28 继续有效） | rules/04 |
| 学术出版 | CY/T 174-2019 | 现行 | rules/07 |
| 工程过程 | GB/T 32424-2015 | 现行（2015-12-31 发布，2016-07-01 实施；2022-01-10 复审继续有效） | rules/09 |
| 工程过程 | ISO/IEC/IEEE 15939:2017 | 现行（2017-05 发布；2022-12-21 确认；2026-08-05 转 90.92 修订中；DIS 在研）；ISO/IEC 15939:2007 已废止（2017-05-18，95.99） | rules/09 |
| 引文转写 | ISO 15924:2022 | 现行 | rules/10 |
| AI 治理 | ISO/IEC 42001:2023 | 现行 | rules/09 |
| AI 治理 | ISO/IEC 23894:2023 | 现行 | rules/09 |
| 术语 | CY/T 119-2015 | 现行（2014-07-16 发布／实施） | rules/03 |
| 索引 | GB/T 22466-2023 | 现行（2023-12-01 实施；代替 GB/T 22466-2008） | rules/04 |
| 索引 | ISO 999:1996 | 现行（ISO/FDIS 999 在研，发布后重评） | rules/04 |
| 供应链安全 | SPDX 3.0.1 | 现行（2024-12 维护版；ISO/IEC 5962:2021 对应 SPDX 2.2.1；SPDX 3.0.x 非 ISO 编号） | sep-core/SUPPLY-CHAIN.md（T065 转正）；rules/05/rust-engineering.md（T070 建） |
| 供应链安全 | ISO/IEC 5962:2021 | 现行（2021；对应 SPDX 2.2.1；Ed.2 对应 SPDX 3.0，2026-12 处 60.00 付印） | sep-core/SUPPLY-CHAIN.md（T065 转正） |
| 软件工程 | ISO/IEC 25010:2023 | 现行（Ed.2，2023-11，60.60；仅工具质量域） | rules/10-standards-clauses.md（T070 迁 rules/05/rust-engineering.md） |
| 软件工程 | ISO/IEC 25040:2024 | 现行（Ed.2，2024-09；2011 版已撤销 95.99） | rules/09-process-standard.md |
| 软件工程 | ISO/IEC/IEEE 29119-1:2022 | 现行（Ed.2，2022） | rules/09-process-standard.md |
| 软件工程 | ISO/IEC/IEEE 29119-2:2021 | 现行（Ed.2，2021） | rules/09-process-standard.md |
| 软件工程 | ISO/IEC/IEEE 29119-3:2021 | 现行（Ed.2，2021） | rules/09-process-standard.md |
| 软件工程 | ISO/IEC/IEEE 29119-4:2021 | 现行（Ed.2，2021） | rules/09-process-standard.md |
| 软件工程 | ISO/IEC/IEEE 29119-5:2024 | 现行（Ed.2，2024） | rules/09-process-standard.md |
| 软件工程 | ISO/IEC 5055:2021 | 现行（Ed.1，2021-03） | rules/10-standards-clauses.md |
| 供应链安全 | ISO/IEC 27001:2022 | 现行（2022；含 Amd 1:2024；参考，不认证） | .github/SECURITY.md |
| 供应链安全 | ISO/IEC 27002:2022 | 现行（Ed.3，2022；参考，不认证） | .github/SECURITY.md |
| 供应链安全 | ISO/IEC 5230:2020 | 现行（Ed.1，2020-12） | rules/06-governance.md |
| 软件工程 | GB/T 8567-2006 | 现行（2006-07-01 实施） | rules/10-standards-clauses.md |
| 软件工程 | GB/T 25000.51-2016 | 现行（2016；采 ISO/IEC 25051:2014） | rules/10-standards-clauses.md |
| 软件工程 | GB/T 38674-2020 | 现行（2020-04-28 发布，2020-11-01 实施；2025-12-08 复审结论：继续有效） | rules/10-standards-clauses.md |
| 供应链安全 | SLSA v1.0 | 行业框架（2023-04-19 稳定；非 ISO/GB 标准） | sep-core/SUPPLY-CHAIN.md |
| 供应链安全 | NIST SP 800-218 | 行业框架（2022-02-03 SSDF v1.1 终稿；SP 800-218 Rev. 1／SSDF v1.2 初始公开草案 2025-12-17 发布，评论期 2026-01-30 截止，尚无终稿；非 ISO/GB 标准） | .github/SECURITY.md |
| 供应链安全 | OpenSSF Scorecard | 行业工具（持续更新，无固定版；非 ISO/GB 标准） | rules/06-governance.md |
| 供应链安全 | REUSE 3.3 | 行业规范（2024-11-14；非 ISO/GB 标准） | rules/06-governance.md |
| 供应链安全 | SemVer 2.0.0 | 行业规范（非 ISO/GB 标准） | rules/06-governance.md |
| 供应链安全 | Keep a Changelog 1.1.0 | 行业规范（非 ISO/GB 标准） | rules/06-governance.md |
| 供应链安全 | Conventional Commits 1.0.0 | 行业规范（非 ISO/GB 标准；与现行中文一行提交并存，不强制改写历史） | rules/06-governance.md |
| 软件工程 | ISO/IEC 25051:2014 | 现行（Ed.2，2014-02；被 GB/T 25000.51-2016 采用） | rules/10-standards-clauses.md |
| 软件工程 | ISO/IEC/IEEE 29119 | 系列；分册 -1:2022、-2:2021、-3:2021、-4:2021、-5:2024 均现行 | rules/09-process-standard.md |
| 字符编码与归一化 | ISO/IEC 10646:2020 | 待核（2026-12-20 ISO 官方页不可达 403；001 任务书引 2020 版，待复检） | specs/001-critical-en-base-text/spec.md |
| 字符编码与归一化 | Unicode UAX #15（Unicode 18.0.0） | 现行（Unicode 18.0.0，Revision 58，2026-08-12） | specs/001-critical-en-base-text/spec.md |
| 字符串排序 | ISO/IEC 14651:2025 | 待核（2026-12-20 ISO 官方页不可达 403；001 任务书引 2025 版，待复检） | specs/001-critical-en-base-text/spec.md |
| 字符串排序 | Unicode UTS #10（Unicode 18.0.0） | 现行（Unicode 18.0.0，Revision 55，2026-08-31） | specs/001-critical-en-base-text/spec.md |
| 学术编辑 | MLA Guidelines for Editors of Scholarly Editions | 未核（2026-12-20 官方页未达；学术规范参考，非 ISO/GB） | specs/001-critical-en-base-text/spec.md |
| 数字出版审校 | CY/T 158-2017 | 待核（2026-12-20 全国标准信息平台检索未得；001 任务书列为参照） | specs/001-critical-en-base-text/spec.md |
| 古籍整理 | CY/T 124-2015 | 待核（2026-12-20 全国标准信息平台检索未得；001 任务书列为参照） | specs/001-critical-en-base-text/spec.md |
| 语言与文字代码 | ISO 639:2023（含 ISO 639-3 代码） | 现行（2023-11 发布，60.60；ISO 639-1:2002／639-2:1998／639-3:2007／639-4:2010／639-5:2008 均已撤销） | specs/001-critical-en-base-text/spec.md |
| 版面结构与转写 | ALTO XML 4.4 | 现行（4.4，2023-04-07 发布；新增 Page LANG／OTHERLANGS／ROTATION；4.3 起 BASEDIRECTION 与 ReadingOrder） | specs/001-critical-en-base-text/spec.md |
| 语言与文字代码 | BCP 47（RFC 5646／RFC 4647） | 现行（RFC 5646，2009-09；RFC 4647，2006-09；BCP 47 现行） | specs/001-critical-en-base-text/spec.md |
| 多文字处理 | Unicode UAX #29（Unicode 18.0.0） | 现行（Unicode 18.0.0，Revision 49，2026-09-01） | specs/001-critical-en-base-text/spec.md |
| 多文字处理 | Unicode UAX #9（Unicode 18.0.0） | 现行（Unicode 18.0.0，Revision 52，2026-09-01） | specs/001-critical-en-base-text/spec.md |
| 机器可读存储 | ISO/IEC 21778:2017 | 现行（Edition 1，2017-11；2023-03-06 系统性复审确认 90.93） | specs/001-critical-en-base-text/spec.md |
| AI 治理 | OWASP AISVS 1.01 | 现行（stable 1.01；1.02-dev 开发中） | rules/06 |
<!-- standards:end -->

**偏离登记**（单一事实源 `rules/standards.json` 的 `deviations`）：①引号与西文/数字间保留半角空格（偏离 CY/T 154-2017 8.2）；②着重号以加粗替代、中文不用斜体；③参考文献骨架、数学定界符与单位照录（豁免 GB/T 7714、GB 3100、GB/T 15834 连接号）；④三审前两审与初译同人的偏离已撤销（ADR-0093：译者≠初审≠复审≠终审，无补偿）；⑤2026-11-25 之前的 journal 与 steps 历史已按用户授权清空（ADR-0082／0084 D4=B，此后恢复只追加）；⑥全项目双审豁免（ADR-0103，2026-12-01）：四审 actor 分离与双评强制取消，单审须记录方法与局限，偏离 ISO 17100 5.3.3／GB/T 19363.1／ISO 5060 §4。

**规则起草约定（GB/T 1.1-2020 助动词分级，ADR-0041）**：新写规则条文以“应/不应”表要求（不满足即违规）、“宜/不宜”表推荐（有理由可偏离但须留痕）、“可”表允许（选择自由）；“禁止”仅用于 NON-NEGOTIABLE 层（宪法/零信任级）。存量条文不追溯改写，随修订逐步归一。

## 快速判例

* 新任务或需求含糊 → 先写方向声明（用户到底要什么、目标/非目标、验收判据），再选手段（[08](08-intent-first.md)）。
* 动笔前 → 先筛查适用标准：已登记清单（本文件“规范性引用标准”节）命中即引条款号；未登记域先检索 ISO/IEEE/国标/官方文档，吃透到条款级并落地；判“无适用”也留筛查结论（[08](08-intent-first.md) §13，ADR-0042）。
* 批量批次（波次/战役）开工 → 先立卡钉基准、列作废条件；新手段先小样本试金石；自报完成须独立复算；返工先按四元组归因登记（specs/004 §五）再返工，同一缺口二次发案必须升级防线（[08](08-intent-first.md) §9–12，ADR-0039）。
* 想用子代理（`Agent`／`Task`／workflow 扇出）跑任务 → 默认不许：主代理单干；仅当用户本轮提示词显式批准（写明范围、不继承）或落在 `rules/06` §子代理禁用“现行期间性授权”表内（OCR／三读一读二读／只读探测／F1：实例数、并发数、波次数不设上限，只读、禁写仓库文件，期限以 `specs/001-critical-en-base-text/results/lane-phase.json` 为准且 ≤ 2027-03-31）才可派发；台账 `batch-log.jsonl`，`batch-log.md` 为 `thorndike lane log render` 生成物（[06](06-governance.md) §子代理禁用，ADR-0034／ADR-0176）。
* 改标题 → **只改 `baseline/toc.json`**（`zh_title` 等），再跑 `thorndike summary build` 重生成三语 SUMMARY（生成物禁手改，ADR-0167／0168）；各文件 H1 须与目录条目文字一致，`thorndike check summary` 只读校验三语（本书无 `--sync-headers` 入口；SEP-CN 的 `sep check summary --sync-headers` 按 §8 不适用），CI 不写回（[01](01-repository-structure.md)、ADR-0024）。
* 新术语／新人名 → 先入 `baseline/termbase/terms.tbx`／`persons.tbx`（TBX 唯一机器源；`sep-cn` 剖面快照，ADR-0135），再 `sep termbase render --kind terms|persons` 重渲染 `zh/shu-yu-biao.md`／`zh/ren-ming-biao.md`；两 MD 禁手改（[00](00-book-project.md) §3.5、[03](03-terminology.md)、ADR-0127／ADR-0129／ADR-0135）。
* 登记译法与正文不一致 / `sep check terms --docs` 告警 → 先按 D1–D5 定性再处置（修复／登记／豁免），**不得机械替换**；涉译法抉择或登记改动须联网查证留凭证（[03](03-terminology.md)、[ADR-0048](adr/0048-术语落地差异处置标准.md)）。本书术语／人名门禁当前以 `sep termbase check --kind terms|persons --idempotent`、`sep termbase render --kind terms|persons --check`、`sep termbase check-md --kind terms|persons` 承担（ADR-0135）。
* 动手翻译 → 先建/查任务 `tasks/`，按状态机推进，禁止跳步（[04](04-translation-workflow.md)）。
* 发现 `html/` 文字缺陷（typo、年份、人名、条目重复、缺空格）→ **不改 html/**（绝对冻结，与原始钉逐字节一致）：文字层入全局勘误表（`baseline/en-errata/en-errata.md`）＋中文译注承载；格式层入 `baseline/en-patches/` 补丁池（一补丁一文件，转换层应用，命中计数硬校验）；`en/` 忠实于 HTML 文字（[ADR-0062](adr/0062-en原始物文字冻结与全局勘误表.md)、[ADR-0076](adr/0076-英文侧审计产物三类目制.md)）。
* 想推进终审（sg-03）→ 仅用户显式指定的会话执行并记录凭证；未指定时任务停 `sg-02_checked`（[04](04-translation-workflow.md)、[ADR-0054](adr/0054-终审须用户显式指定会话.md)）。本书无 `thorndike task advance` 入口，状态推进按 `tasks/README.md` 人工受控记录。
* 引号、空格、表格格式 → 按 [02](02-style.md)，机器可判部分用 `sep check style` 预检。
* 学术规范（参考文献/译注/版本事实）→ 按 [07](07-academic-norms.md)，定点 `sep check academic --docs <路径> --strict`；收工前只读全量 `sep check --all`（默认不写盘；仅显式 `sep check terms --write` 会刷新入库报告，刷新后须按治理单独提交）。
* 推送 → 先 `git pull --rebase`，被拒不硬推；force push 属用户授权期专属（[06](06-governance.md)）。
* 批量或破坏性动作 → 先满足宪法附加约束（可信基线 + 可回溯），见 [06](06-governance.md)。
* 批次/阶段符合性自检、信息项凭证规格、评审与度量口径 → 按 [09](09-process-standard.md) 三张自检单与字段表（ADR-0044）。
* 单体文档超 1000 行或 100KB → 按文件夹拆分（登记册与生成物豁免），见 [01](01-repository-structure.md) 与 ADR-0004。
* 根目录出现散件/未知目录 → 迁 `script/`（本地草稿）、`state/`（运行态）或 `specs/<NNN>-*/bin|results/`（入库凭证）；根目录白名单见 [01](01-repository-structure.md) 与 ADR-0023，门禁 `sep check junk`。
* 改 Rust 结构 / 工具链 / 依赖 / 构建 / 缓存 / 发布 / 脚本迁移 / CI 白名单 → 先读 [05/rust-engineering.md](05/rust-engineering.md)；预算数值以 ADR-0111 表 1 为准，标准登记以 `rules/standards.json` 为准。
* 改站点构建 / 主题 / 搜索 → 本书无站点构建链（[05/site.md](05/site.md) 按 §8 不适用；`specs/072-zola-site` 属 SEP-CN 原项目）。
* 标准化中文 markdown / 尾序·编号·H1·脚注位次 / 回退重走体例校 → 按 [04](04-translation-workflow.md) rv-01 双轴与 ADR-0063；体例判定表在 04，判定权与规则所有权在 [05](05/index.md)。
* 改 `en/` 原文疑点 → 原书错字照录并登记 `baseline/errata/`；版本异文逐条裁定并入 `baseline/witnesses/`（`specs/001-critical-en-base-text/`）；不得静默改字，不适用 SEP-CN 的 `html/`／`baseline/en-patches/` 转换链（§8）。
* 本书原文文字基准 → **默认正确文本取各卷最新订正重印／再版读法**（ADR-0145）；初版初印为底本扫描记录与页锚基准，`en/` 页锚 `<!-- p.N -->` 以初版初印印刷页为准（[00](00-book-project.md) §1.2、§2.4）。
* 引入六轴／试金石 → 判据见 `specs/060-six-axis-quality-gates/checklists/`，制度见同目录 `trial.md`；六轴工具已随 `sep-core/` 就位（ADR-0134），本书有效门禁以 `thorndike check repo` 与 `sep termbase` 六项为准，试金石待中译恢复后另批。
* 规则再基线或修改继承规则 → 先读 [00](00-book-project.md) §8–§9 与 [adr/README.md](adr/README.md) 的编号分界；保留本书覆盖与适配注，上游新 ADR 不直接复制原号（ADR-0131）。
