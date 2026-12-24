# 规格：书籍翻译工程立项与启动

**Spec ID**: `000-book-project-bootstrap`｜**日期**: 2026-12-16｜**状态**: 执行中（翻译暂停；原文转写与原文治理阶段）

## 1. 目标

把 SEP-CN 项目的治理与工具链复用到公版学术专著的翻译，建立《A History of Magic and Experimental Science》（Lynn Thorndike，八卷，1923—1958）的 GitBook 中译工程，并完成启动阶段：底本登记、目录骨架、规则继承、首批逐页转写。

## 2. 用户裁定（2026-12-16）

| 项 | 决定 |
| ---- | ---- |
| 范围与公开 | 全 8 卷公开；依据中国法公版基础发布（作者 1965 年逝世，保护期届满）。 |
| 第 1–2 卷文字底本 | 1929 年 Macmillan “Second Printing with corrections”（第二版修订重印本）。（注：此 2026-12-16 裁定已被 ADR-0130〔2026-12-18〕取代：八卷文字基准统一为初版初印；此处保留历史原貌。） |
| 第 3–8 卷底本 | 各卷初版扫描本。 |
| 页码表示 | 中文译本以**逐页界精确脚注**承载原书页码；不标译文页码。 |
| 目录结构 | GitBook；一册一个文件夹，文件夹名用英语卷名；每卷内按章拆文件（`NN_English_Title.md`）；`en/` 与 `zh/` 镜像。 |
| 工程方式 | 完整复用 SEP-CN 治理与工具链：规则/ADR、任务状态机、journal、GitBook、术语与审校流程、Rust CLI 改造为书籍版；保留 SEP-CN 出处与 BSD-2-Clause 声明。 |
| 底本图像 | 八卷扫描 PDF 已获取并登记；优先使用 IGNCA/ASI 与 DLI/ARLIMA 扫描页图。 |
| OCR 纪律 | 禁止离线本地模型 OCR；不得信任既有 OCR 或他人转录。所有原文由当前模型直接读取扫描页图逐页转写；PG 等文本仅作第二见证本。 |
| SEP-CN 目录 | 始终只读，不得修改。 |

## 3. 底本清单

详见 `baseline/sources.json`。摘要：

| 卷 | 版次 | PDF 页数 | 来源 |
| ---- | ---- | ---- | ---- |
| I | Macmillan, 1929（第二版修订重印） | 894 | Internet Archive / DLI（`in.ernet.dli.2015.166236`） |
| II | Macmillan, 1929（第二版修订重印） | 1054 | Internet Archive / ARLIMA（`ahistoryofmagicthorn2ed`） |
| III | 1960 第三印（初版 Columbia University Press, 1934） | 860 | IGNCA ASI 38120（Wayback Machine） |
| IV | 1960 第三印（初版 Columbia University Press, 1934） | 794 | Internet Archive / DLI（`in.ernet.dli.2015.530350`） |
| V | 1959 第三印（初版 Columbia University Press, 1941） | 726 | Internet Archive / DLI（`in.ernet.dli.2015.530351`） |
| VI | Columbia University Press, 1941 | 796 | Internet Archive / ARLIMA（`ahistoryofmagicthorn6`） |
| VII | Columbia University Press, 1958 | 714 | IGNCA ASI 38124（Wayback Machine） |
| VIII | Columbia University Press, 1958 | 822 | IGNCA ASI 38125（Wayback Machine） |

注：卷 III–V 的“1960 第三印／1959 第三印”指扫描底本的实际印次；文字基准依 ADR-0130（2026-12-18）统一为八卷初版初印（此前 2026-12-16 的 `specs/001` D-03 对卷 I–II 采用 1929 订正二印的规定已被取代），版次核验证据见 `_sources/audit/baseline_verification-2026-12-16.md` 与 `baseline/sources.json` 的 `verification.notes`。

## 4. 工程结构

```text
README.md                    项目说明
AGENTS.md                    AI 代理入口指针
RIGHTS.md                    版权与许可说明
NOTICE                       归属与第三方材料
.gitbook.yaml                GitBook 配置（summary: zh/SUMMARY.md）
.specify/memory/constitution.md  项目宪法
rules/                       继承自 SEP-CN 的规则与 ADR + 00-book-project.md 覆盖层
specs/                       工程规格
baseline/sources.json        底本登记与哈希
baseline/witnesses/          第二见证本差异记录
baseline/transcription/      页级转写台账
zh/                          中文译本（GitBook 正文）
en/                          英文忠实转写（与 zh/ 镜像）
tasks/                       章级任务状态记录
journal/                     任务事件日志
thorndike-core/              Rust 检查与任务工具链（禁止 unsafe）
_sources/                    本地扫描底本（gitignore）
```

## 5. 转写与翻译流程

1. **ex-04 源审计**：核对 PDF 哈希、页数与版本页；建立扫描页序与原书印刷页码的映射；标记缺页、重页、裁切与模糊页。
2. **逐页转写**：当前模型直接读取每页图像，按 `rules/00-book-project.md` §2 输出 `en/` 文本与 `<!-- p.N -->` 页界标记；记录 `baseline/transcription/<volume>/pages.jsonl`。
3. **第二见证比对**：第 1–2 卷用 PG HTML 文本作辅助见证，差异入 `baseline/witnesses/`；不据以静默改写。
4. **翻译**：按 SEP-CN 状态机 `tr-02` 初译、`tr-03` 准确性一校、`tr-04` 语言二校、`rv-01` 术语与体例、`rv-02` 全文档审计、`rv-03` 至 `rv-08` 六轴、`rv-09` 体例终校、`sg-01` 至 `sg-03` 审核。原书页码在对应位置转为 `[^pgN]` 脚注。
5. **放行**：机检全绿 + 人工复核凭证入任务 JSON；`sg-03` 仅在用户显式指定时推进。

## 6. 待决事项

* 书末总索引、书目索引与手稿索引是否全译，或在译本中保留原索引并按原书页码锚点加链接，待专章裁定。
* 插图与图版的原样重印、裁切与说明翻译方式，待遇到具体图版时裁定。
* 中文译文的内容许可（是否采用 CC BY-SA 4.0）待定。

## 7. 验收判据（启动阶段）

1. `baseline/sources.json` 登记八卷 PDF 的 SHA-256、页数与来源；`thorndike check sources` 通过。
2. GitBook 目录 `zh/SUMMARY.md` 与八卷文件夹、前置页骨架文件存在且链接可解析。
3. `rules/00-book-project.md` 与继承规则库就位；`AGENTS.md` 指针可用。
4. 第 1 卷前置页与第 1 章至少完成首批页的逐页转写与页码锚点记录。
5. `C:\Users\ykla\Documents\SEP-CN` 未被修改。

## 8. 阶段调整与复核（2026-12-16）

用户裁定：**翻译流程暂停**，`zh/` 退出试点内容、仅保留骨架；全部精力转向 `en/` 原文逐页转写与原文治理。页面结构须逐页分析（页眉、边注折行与侧别、底部脚注分栏与跨页续接），不得以正文文字转写代替版式核对。

本阶段落实：

* `zh/` 试点回退：`zh/Volume_I_.../01_Introduction.md` 仅留 H1 骨架；`zh/shu-yu-biao.md`、`zh/ren-ming-biao.md` 清空试点条目，只留标题骨架。
* 页级台账补齐印刷页 8–11（`baseline/transcription/vol1/pages.jsonl`，11 条），核对两处细节：`fn10-7` 自 p.10 右栏续至 p.11 左栏并跨入右栏、随后为 `fn11-1..3`；p.11 页末止于句中（“dominate all the”），两条边注分别锚定第 2、3 段。
* 新增逐页版式台账 `baseline/transcription/vol1/layout.jsonl`（11 条）：页眉三段、边注侧别/原折行/段落锚点、脚注分栏与跨页续接；`en/` 脚注定义按页面次序整理。
* 检查内核重构为 `lib.rs` 模块化 + 薄二进制入口；新增 `check repo`（CI 全仓门禁）与 `check transcription` 的版式台账判据；测试 102 项单元 + 6 项 CLI 集成，行覆盖率 93.17%（2026-12-18 代码定稿后复测）；CI（Rust 构建 + Bun markdownlint；含覆盖率 ≥90%、cargo-deny、termbase check）、Dependabot、`DEPENDENCIES.md`、`CONTRIBUTING.md`、`SECURITY.md`、`CITATION.cff` 就位。
* 详细复核见 `specs/000-book-project-bootstrap/results/2026-12-17-full-review.md`。
