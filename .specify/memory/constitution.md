# 魔法与实验科学史翻译项目宪法

> 本宪法沿用 SEP-CN 项目宪法（BSD-2-Clause）的七项核心原则，并按本项目对象（公版学术专著及其扫描底本）作适配。

## Core Principles

### I. 零信任（Zero Trust, NON-NEGOTIABLE）

任何来源在使用前必须核验。八卷扫描底本登记 SHA-256、页数与来源；**既有 OCR、他人转录与机器输出一律不作为底稿或修改依据**；英文原文必须由当前模型直接读取扫描页图逐页转写；可疑处回到扫描页图核对。每件成品必须可回溯到具体底本（卷、版次、PDF 哈希、扫描页序、原书页码）。八卷**默认正确文本取各卷已核验的最新订正重印／再版读法**（ADR-0145）；初版初印为底本扫描记录与页锚基准；后印次与 1929 订正二印的异文逐条登记于 `baseline/errata/` 并裁定，不得自动取代默认读法。

### II. 可追溯与不可变原始物

底本 PDF 与页图不可变；一切转写、翻译与校勘产物必须能由底本复算复核。每次转写、翻译与修改留下凭证（哈希、时间、页码、原文锚点或 diff）。来源清单入版本库作审计索引；底本文件存本地 `_sources/`，不入公开仓库。

### III. 单一事实源

目录结构以 `baseline/toc.json` 为唯一结构事实源，`en/SUMMARY.md`、`zh/SUMMARY.md`、`ru/SUMMARY.md` 为 `thorndike summary build` 自该文件确定性生成的装配产物、**禁手改**（ADR-0160／ADR-0161／ADR-0167）；根 `.gitbook.yaml` 的 `summary` 仍指 `zh/SUMMARY.md`，仅表 GitBook 展示入口，不构成第二事实源。术语与人名以 `baseline/termbase/terms.tbx`、`baseline/termbase/persons.tbx` 为唯一机器事实源（TBX-Core；SEP-CN `sep-cn` 剖面快照），`zh/shu-yu-biao.md`、`zh/ren-ming-biao.md` 为 `sep termbase render` 的装配产物、禁手改（ADR-0106／ADR-0127／ADR-0129／ADR-0135）；底本与版本钉以 `baseline/sources.json`、`baseline/alt-sources.json` 为准；任务状态以 `tasks/` 下的任务记录为准；根级布局以 `rules/layout.json` 为准。任何地方出现两个说法，以登记在案的单一源为准并修正另一处。

### IV. 流程先行、高频小步提交

先有流程文档与验收清单，再执行；执行暴露的问题回流修订流程文档。每完成一个单元立即提交，提交信息中文一行简述；与本次工作无关的文件不入提交。

### V. 失败显式化

缺页、模糊、裁切、无法辨识、源文错字、版本疑点必须显式登记（`[unclear]`、`[?]`、勘误表或任务 blocker），禁止静默跳过或猜补。转写不得静默改正原书文字；原文错字照录并在勘误表登记，译文以译注承载。

### VI. 体例即契约

译文必须通过仓库既有检查（引号、空格、标点、Markdown 体例、页码脚注配对、术语一致性）；代码块与公式内容禁止篡改；术语先登记后使用。英文原文转写保留原书拼写、标点与页码边界，不按中文体例规范化。

### VII. 知难行易（先明方向，后择手段）

任何任务开工前，必须先弄清楚“用户到底要什么”：任务方向、目标、非目标、验收判据、边界与代价承担者。需求含糊时必须先问、先复述、先求证，禁止猜测性实施；完成与否以验收判据与证据判定，不以工具使用、流程走完、文档篇幅或工时判定。可逆决策允许快速试错；不可逆决策（结构重排、批量改写、数据格式、权限、对外发布）必须方向先行并留证据。操作性展开见 `rules/08-intent-first.md`。

## 附加约束

* 本项目译文依据中华人民共和国著作权法对公有领域作品的规定公开传播；版权说明见 `RIGHTS.md`。
* 复用 SEP-CN 的规则、ADR 与工具链代码依 BSD-2-Clause 许可，归属见 `NOTICE`。
* 全库级破坏性动作必须先满足：底本与转写基线已登记且可由版本历史回溯。
* `C:\Users\ykla\Documents\SEP-CN` 目录只读；任何会话不得改写。
* **工具链铁律（ADR-0156）**：全仓 LLVM 原生、淘汰 MSVC 工具链通道、禁 GNU 构建工具；Windows 宿主为 `x86_64-pc-windows-gnullvm`，C 依赖与链接取 llvm-mingw 的 clang／lld／llvm-ar，构建驱动 Ninja；CI 步骤脚本一律 pwsh；程序门禁为 `thorndike check toolchain`（并入 `check repo`／`all`）。

## Governance

宪法优先于其他一切实践规范；修订须在提交信息中注明“修订宪法 vX.Y”并说明理由。运行期开发指引见 `AGENTS.md`、`rules/00-book-project.md` 与各工程规格。

**Version**: 1.3.0 | **Ratified**: 2026-12-16 | **Last Amended**: 2026-12-29

修订记录：v1.1.0（2026-12-19，ADR-0131）：第 I 条补八卷初版初印文字基准与扫描底本分离（ADR-0130）；第 III 条改为 TBX 唯一机器源、两 Markdown 登记册为渲染装配产物。v1.1.1（2026-12-20，ADR-0135）：第 III 条登记册渲染命令改为 `sep termbase render`（术语人名库为 SEP-CN `sep-cn` 剖面快照，两 MD 禁手改不变）。v1.1.2（2026-12-25，ADR-0154）：第 I 条文字基准部分同步 ADR-0145（默认正确文本改为各卷最新订正重印／再版读法，初版初印保留为底本扫描记录与页锚基准；所有差异登记并逐条裁定）。v1.2.0（2026-12-27，ADR-0156）：附加约束增工具链铁律条（全仓 LLVM 原生、淘汰 MSVC 工具链通道、禁 GNU 构建工具；正文见 `rules/05/rust-engineering.md` §11）。v1.3.0（2026-12-29，ADR-0168）：第 III 条目录结构单一事实源由 `zh/SUMMARY.md` 改为 `baseline/toc.json`，三语 SUMMARY 明确为 `thorndike summary build` 装配产物且禁手改，`.gitbook.yaml` 只作 GitBook 展示入口（同步 ADR-0160／0161／0167）。
