# 本项目特定规则（书籍版覆盖层）

本文件是《魔法与实验科学史》翻译项目的特定规则，优先于从 SEP-CN 继承的规则。未在本文件规定的事项，继续适用 `rules/` 中继承自 SEP-CN 的规则（尤其是 `01-repository-structure.md`、`02-style.md`、`03-terminology.md`、`04-translation-workflow.md`、`06-governance.md`、`07-academic-norms.md`、`08-intent-first.md`、`05/rust-engineering.md`）。

## 1. 项目对象与底本

1.1 对象为 Lynn Thorndike, *A History of Magic and Experimental Science*（8 vols., 1923—1958）之简体中文全译。

1.2 文字基准与默认正确文本（D-16／ADR-0145，2026-12-22 修订 ADR-0130 文字基准部分）：以重印或再版读法为默认正确文本（各卷取已核验的最新订正重印／再版；重印彼此互异时全部登记于 `baseline/errata/errata.jsonl` 并逐条裁定）。第 1、2 卷涉 1929 年 Macmillan “Second Printing with corrections”等，第 3–8 卷涉各卷后印次（1953／1959／1960／1964／1966 等）；初版初印（第 1–2 卷 1923 年 Macmillan，第 3–4 卷 1934 年 Columbia University Press，第 5–6 卷 1941 年初版初印，第 7–8 卷 1958 年初版初印）作为底本扫描记录与页锚基准，其读法逐条保存在 `baseline/errata/` 与 `baseline/witnesses/`。手滑类错误（语法疏忽、重复、漏字、拼写／排印）在译文中直接改正、通常不出注；仅对影响学术理解的实质性差异或残留错误出注；所有差异均须登记（ADR-0145；原 ADR-0130 初印权威序由本款修订）。

  扫描底本与文字基准：2026-12-21 经用户批准升级后，卷 I–III、V–VIII 底本扫描均为初版初印（I 1923 UMich、II 1923 DLI，III 1934 OSU，V 1941 OSU，VII–VIII 1958 OSU）；卷 VI 底本为 1941 初版初印（arlima）。2026-12-22 经 ADR-0144 收口，卷 IV 底本改为 1934 初版初印对开扫描 `vol4_1934_spread.pdf`（原件归档于 `_sources/archive/originals.tar`），原 1960 第三印 `vol4_1960_dli.pdf` 作对校；原 1929 订正二印与各后印底本均作对校。版权页证据见 `_sources/audit/baseline_verification-2026-12-16.md`、`_sources/audit/baseline_replacement-2026-12-21.md`、`_sources/audit/baseline_verification-vol4-2026-12-22.md` 与 `baseline/sources.json`（ADR-0138、ADR-0144）。

1.3 所有底本 PDF 登记于 `baseline/sources.json`，包含卷次、版次、文件名、SHA-256、PDF 页数、印刷页数、来源 URL 与获取日期；对校本（50 本）登记于 `baseline/alt-sources.json`（58 本有效扫描本口径）。**2026-12-28 起（ADR-0158）**：58 本原始正本统一归档于 `_sources/archive/originals.tar`（不压缩、按文件名平铺），散落原件删除，校验用 `check sources` 从归档包核对；58 本活动渲染正本统一为 `_sources/clean/<copy_id>.pdf`（13 本 `wmfree` 清洗＋37 本零载体 `textfree` 剥离＋8 本无文字层原件副本；均无文字层、无水印），为唯一渲染源。原始 PDF 与 `_sources` 均不纳入 Git。

1.4 不得修改 `C:\Users\ykla\Documents\SEP-CN` 内任何文件。SEP-CN 的规则、ADR、模板与代码可只读引用或复制到本仓库，归属依 BSD-2-Clause 与 `NOTICE`。

## 2. 底本转写（`en/`）

2.1 **禁止以任何既有 OCR 或转录文本作底稿**，包括 Project Gutenberg、Internet Archive、Digital Library of India、Google Books 的文本层或既有中文译文。所有 `en/` 文本由当前模型直接读取扫描页图逐页转写。

2.2 第二见证本的范围为 Project Gutenberg 等外部文本，以及**凡有文本层的扫描副本（含底本自身 PDF 文本层与全部对校）**（ADR-0150 条 1.1，2026-12-24）。见证本仅作第二见证使用；与扫描页逐页比对的差异登记在 `baseline/witnesses/`，不得据以静默改写原文。文本层仍不得作底稿（§2.1 维持）；无文本层的副本按 ADR-0150 条 1.5 取对校多本交叉。本仓原件可能已是本地重包件（底本 PDF 的 `sha256` 为派生字节，见 `baseline/sources.json` 各卷 `verification.notes`），上游复现须回原始件（ADR-0150 条 3.5）。

2.3 转写以印刷页为单位，保留：

* 原书拼写、大小写、标点、连字符、变音符号、希腊文、拉丁文、希伯来文等原文书写；
* 章节标题与层级、段落边界、引文、列表、表格、图题；
* 原有脚注及其编号与位置；原书脚注键用 `fn<印刷页码>-<页内编号>`（如 `[^fn1-1]`、`[^fn5-3]`），译文沿用同一键；
* 页边段落小标题（side-head；**不是注释**）：按原书段落归属，转写为对应段落开头的加粗短句（如 `**Aim of this book.**`），不另立标题层级；`layout.jsonl` 记 `margin_headings` 与 `paragraph_anchor`。原书脚注全部在页底 `footnotes`（通常双栏、可跨栏续排），不得称为边注或与页边小标题混同；
* 初版初印读法与默认正确文本：初版初印底本读法逐条登记于 `baseline/errata/errata.jsonl` 与页级见证记录；默认正确文本按重印／再版读法（D-16／ADR-0145），手滑类直接改正不出注，仅实质性差异或残留错误出注；与初印的任何差异必须先登记，不得静默改写；
* 无法辨识处以 `[unclear]` 表示；存疑读法以 `[?]` 标注。

2.4 **原书页码边界**：在页界处插入内联 HTML 注释 `<!-- p.N -->`（N 为原书印刷页码；罗马数字页码写作 `<!-- p.xii -->`；无印刷页码的页写作 `<!-- scan.N -->`，N 为 PDF 页序）。每章/每文件起始页的注释置于该页第一行文字之前；其余页界精确放在上一页最后文字与下一页第一字之间（必要时可置于词内）。

2.5 每页转写完成后，在 `baseline/transcription/<volume>/pages.jsonl` 追加一行记录：`scan_page`、`printed_page`、`status`（`ok`/`unclear`/`missing`/`blank`；`blank` 为原书空白页或扫描封面等无原文文字页）、`notes`、`source_sha256`。模型身份与时间戳记录在批次日志中。

2.6 表格转写为 Markdown 表；跨页表在页界处保留 `<!-- p.N -->` 注释。插图与图版按原位置登记占位与说明；需要裁图时存 `en/assets/<volume>/`，并记录来源页与裁切框。

## 3. GitBook 目录与命名

3.1 目录结构（**唯一事实源**：`baseline/toc.json` 的 `structure`，ADR-0160／0163／0165／0168；计数由 `check_structure_counts` 复算，禁手写）：

```text
zh/ 与 en/ 逐字镜像；下为卷 I 示例：
  Volume_I_The_First_Thirteen_Centuries_of_Our_Era/
    00_Front_Matter.md        # 卷首前置页（题名、版权、原书目录等；非结构条目）
    Contents_Volume_II.md     # 卷一独有：p.vii–viii 合刊目录续页（属卷二；ADR-0160-4）
    Preface.md
    Abbreviations.md
    Designation_of_Manuscripts.md
    List_of_Works_Frequently_Cited_by_Author_and_Date_of_Publication_or_Brief_Title.md
    01_Introduction.md        # 卷级章（在 BOOK I 之前）
    Book_I_The_Roman_Empire/
      00_Foreword.md
      02_Plinys_Natural_History/        # 有节标题的章：章目录＋00_…md＋节 .md（ADR-0163）
        00_Plinys_Natural_History.md
        I_Its_Place_in_the_History_of_Science.md …
    Book_II_Early_Christian_Thought/
      00_Foreword.md
      13_The_Book_of_Enoch.md … 23_Fusion_of_Pagan_and_Christian_Thought.md
    Book_III_The_Early_Middle_Ages/
      24_… … 34_Marbod.md
    Indices/
      General.md
      Bibliographical.md
      Manuscripts.md
  Volume_III_Fourteenth_and_Fifteenth_Centuries/   # 卷三至卷八：无 Book 目录
    01_…md …
    Appendices/
      01_…md …（保持原书编号）
  Volume_VIII_The_Seventeenth_Century/
    24_… … 40_The_Last_Decade.md
    General_Index.md
    Index_of_ManusCripts.md
```

* 每卷卷根另含 `00_Front_Matter.md`（卷首前置页，非结构条目，不列入 `paths.tsv` 与 SUMMARY 链接）；卷一另含 `Contents_Volume_II.md`（p.vii–p.viii 合刊目录续页，属卷二、不入卷一结构）。两者页锚照原书。
* 结构 `.md` 总数 **337**／语言：章文件 227（4 章为章目录：章文 `00_<English_Title>.md`＋节文件 17）、前置 4、编前言 3、附录 68、索引 17、勘误附页 1（卷四 `Errata_and_Addenda.md`，ADR-0166）；分卷：I 51、II 51、III 78、IV 58、V 33、VI 24、VII 23、VIII 19。目录 **14** 条：5 Book＋4 Appendices＋5 Indices（ADR-0165 增三本）。去重 `path` 351。分析提要（114）不拆文件，保留 `baseline/toc.json` 与章（节）文件内。
* **章下级标题拆文件（ADR-0163）**：SUMMARY 章下有更细粒度标题时，该章改为以章为名的目录 `<NN_English_Title>/`，章文为 `00_<English_Title>.md`；最细粒度标题各为独立 `.md`，文件名＝该标题 SUMMARY 题去页码转 slug（罗马号前缀＋英文题下划线，如 `I_Its_Place_in_the_History_of_Science.md`）；存在多级标题时以最细粒度为准、中间层建子目录镜像层级；SUMMARY 节标题行由注记行改链接行。无下级标题的章仍为单文件 `NN_English_Title.md`。当前 4 章 17 节：I 第 2 章（5）、I 第 4 章（3）、II 第 59 章（5）、II 第 61 章（4）；`ru/` 对应现覆盖的 I 第 2／4 章（8 节）。

3.2 卷文件夹固定英文名：

| 卷 | 文件夹名 |
| -- | -------- |
| I | `Volume_I_The_First_Thirteen_Centuries_of_Our_Era` |
| II | `Volume_II_The_First_Thirteen_Centuries_of_Our_Era` |
| III | `Volume_III_Fourteenth_and_Fifteenth_Centuries` |
| IV | `Volume_IV_Fourteenth_and_Fifteenth_Centuries` |
| V | `Volume_V_The_Sixteenth_Century` |
| VI | `Volume_VI_The_Sixteenth_Century` |
| VII | `Volume_VII_The_Seventeenth_Century` |
| VIII | `Volume_VIII_The_Seventeenth_Century` |

* 仅卷一、二按原书设 Book 目录：卷一 `Book_I_The_Roman_Empire`、`Book_II_Early_Christian_Thought`、`Book_III_The_Early_Middle_Ages`；卷二 `Book_IV_The_Twelfth_Century`、`Book_V_The_Thirteenth_Century`；卷三至卷八无编，章文件直置卷目录。

3.3 层级与命名：章文件 `NN_English_Title.md`，`NN` 为原书连续章号两位（I 1–34、II 35–72、III 1–37、IV 38–67、V 1–30、VI 31–48、VII 1–23、VIII 24–40；卷一第 1–23 章沿用既定 `ru-sources.json`／`ru/` 文件名）；标题为英文 slug（ASCII 字母、数字、下划线，不含空格与冒号）。前置条目、编前言（对应 Book 下 `00_Foreword.md`）、附录（`Appendices/NN_Title.md`，原书编号 III 01–38、IV 39–62、V 01–03、VI 04–06）、索引（I、II `Indices/General.md`／`Bibliographical.md`／`Manuscripts.md`；VIII 卷根 `General_Index.md`、`Index_of_ManusCripts.md`）路径以 `baseline/toc.json` 为准。章下有更细粒度标题（`sections` 及更深）时，按 ADR-0163 拆章目录与节文件（见 §3.1）；目录最深至 `toc.json` 的最细粒度；卷三、四、六卷末未列索引不入本批（ADR-0162）。

3.4 `en/` 与 `zh/` 的卷、编、章、附录、索引相对路径逐字镜像；`ru/` 仅映射卷一 Book I–II（章 1–23，ADR-0160-7）；`zh/SUMMARY.md` 链接文字与对应 `zh/` 文件 H1 逐字一致，中文标题显示于其链接文字。三语 SUMMARY 与单一事实源见 §3.7（宪法第 III 条 v1.3.0）。

3.5 登记册（ADR-0127，承 ADR-0106）：术语与人名的**唯一机器事实源**为 `baseline/termbase/terms.tbx` 与 `baseline/termbase/persons.tbx`（TBX-Core；本书已复用 SEP-CN `9c61660f9` 快照，保留 `sep-cn/term`／`sep-cn/person` 剖面，ADR-0135）；`zh/shu-yu-biao.md` 与 `zh/ren-ming-biao.md` 是 `sep termbase render` 生成的装配产物，**禁手改**；`sep termbase check --kind terms|persons --idempotent`、`sep termbase render --kind terms|persons --check`、`sep termbase check-md --kind terms|persons` 验 TBX 与装配产物一致性。TBX 剖面以 `baseline/termbase/tbx-profile.md`、`tbx-person-profile.md`（SEP-CN 原样）为准。新增术语／人名须先入 TBX，再重渲染。后续 I 组（SEP-CN 073-I）增量待后续按快照同步。

3.6 页面 H1（ADR-0161）：

* `zh/` 章文件：`# 第N章 中文题`；前置页：`# 第N卷 中文卷名`；附录：`# NN. 中文题`；索引：`# 总索引`／`# 书目索引`／`# 手稿索引`。中文题取自 `baseline/toc.json` 的 `zh_title`，**不附带 English Title**（ADR-0161 决策 3）。
* `en/` 章文件：`# English Title`；前置页：`# English Volume Title`。
* `zh/SUMMARY.md` 的链接文字须与对应 `zh/` 文件 H1 完全一致，**允许一个原书印刷页码尾缀**（H1“第二章 …” ↔ 目录“第二章 … 41”；页码限阿拉伯数字或罗马数字；ADR-0161 决策 2）。
* 节文件 H1（ADR-0163）：`#` ＋该语 SUMMARY 节标题（不带页码）——`en/` `# I. Its Place in the History of Science`；`zh/` `# 一、它在科学史上的地位`；`ru/` 按 `ru/SUMMARY.md` 现题（当前为英文原题）。`zh/SUMMARY.md` 节链接文字仍按上项允许页码尾缀。

3.7 SUMMARY 行形态与 1:1 目录（ADR-0161）：

* `en/SUMMARY.md`、`zh/SUMMARY.md`、`ru/SUMMARY.md` 均为原书 CONTENTS 的 1:1 复刻，由 `thorndike summary build` 自 `baseline/toc.json` 确定性生成，禁手改（ADR-0167）。
* 三种行形态：**链接行** `* [题](路径)`（前置、编前言、章、附录、索引）；**分组行** `* \*题`（卷、编、附录组、索引组，须带子条目，ADR-0057）；**注记行** `* 题`（无链接、无 `\*`，承载节标题、分析提要与页码，不自成页面）。
* 节标题（17）与提要在所属章链接行下：有章目录的 4 章，节标题为链接行（指向章目录内节 `.md`）；其余章的节标题与全部分析提要（114，`zh/` 取 `zh_synopsis`）为注记行（提要再缩进一级）；卷首页 `00_Front_Matter.md` 为卷下首个链接行。
* `baseline/toc.json` 为目录结构**唯一事实源**；`.gitbook.yaml` 的 `summary` 指 `zh/SUMMARY.md`，仅表展示入口（宪法 III v1.3.0）。`zh_title`、`zh_synopsis` 为中文题与提要机器事实源，改中文题须改该文件后重生成。

## 4. 中文译文与页码脚注（`zh/`）

4.1 `zh/` 译文以对应 `en/` 转写为唯一底稿，逐段/逐句翻译，不增删命题。

4.2 **原书页码脚注**：在 `en/` 每个 `<!-- p.N -->` 对应的译文位置插入脚注标记 `[^pgN]`（可位于句中；罗马数字页码写作 `[^pgxii]`，必要时使用短横线），并在本章末尾脚注定义区给出：

```markdown
[^pg12]: 原书第 12 页。
```

每章起始页也须以 `[^pgN]` 标记（置于 H1 之后、正文第一个印刷标题之前）；其余页界标记放在对应的词句之间。不标译文页码；不生成译文页码。

4.3 原书脚注译为中文，保留原编号与脚注关系；键名使用 `fn` 前缀，如 `[^fn1]`。页码脚注与原书脚注键名不得冲突。

4.4 内容性译注按 SEP-CN `ADR-0065`：有需才设 `## 译者注释` 节，正文句末标点后紧贴圈号锚点，节内条目与锚点对应；不将译注混入页码脚注。

4.5 译文体例、标点、术语、人名、引文与参考文献规则沿用 SEP-CN `rules/02`、`rules/03`、`rules/07`：中文弯引号（禁止直角引号）、中英文间半角空格、现代汉语学术书面语、反欧化（D-1…D-16 逐轴核对单见 `rules/02` 与 `specs/060/checklists/q3-grammar.md` §3.2）、术语先登记后使用、禁止幻觉引文。LLM 辅助初译的三段提示词、JSONL 分治账本与本书页锚／脚注守恒见 `specs/087-book-llm-prompt-ledger/fan-yi-mu-ban.md`（ADR-0157）。

4.6 原文中的书名、拉丁文与希腊文引文、专名按学术惯例保留原文并可附译名；术语首现可括注原文，后续统一用登记译名。

## 5. 任务与状态机

5.1 任务单元为章文件（或前置页文件）。任务标识（slug）采用 `vol01/01_Introduction` 形式，任务文件存 `tasks/vol01/01_Introduction.json`；`zh_doc` 指向 `zh/<卷文件夹>/<章文件>`，`en_doc` 指向镜像 `en/` 路径。

5.2 状态机沿用 SEP-CN `rules/04` 的 `retranslate` 链：

```text
pending → cleared → ex-04_checked（源审计）→ tr-02_checked（初译）
→ tr-03_checked（准确性一校）→ tr-04_checked（语言二校）
→ rv-01_checked（术语与体例）→ rv-02_checked（全文档审计）
→ rv-03_checked（引文）→ rv-04_checked（逻辑）→ rv-05_checked（语法）
→ rv-06_checked（语域）→ rv-07_checked（计量）→ rv-08_checked（标点）
→ rv-09_checked（体例终校）→ sg-01_checked → sg-02_checked → sg-03_checked → done
```

禁止跳步；每一步的 `actor`、`at`、`evidence` 写入任务记录。`sg-03` 仍需用户显式指定（SEP-CN `ADR-0054`），未指定时停在 `sg-02_checked`。

六轴判据全文：`specs/060-six-axis-quality-gates/checklists/q1-cite.md`（`rv-03`）、`q2-logic.md`（`rv-04`）、`q3-grammar.md`（`rv-05`）、`q4-register.md`（`rv-06`）、`q5-measure.md`（`rv-07`）、`q6-punct.md`（`rv-08`）；规格、计划与任务见 `specs/060-six-axis-quality-gates/spec.md`、`plan.md`、`tasks.md`；试金石制度见 `specs/060-six-axis-quality-gates/trial.md`（当前翻译暂停、无中译文本，试金石尚不可执行）。

5.3 源审计（`ex-04`）在转写前检查：底本 PDF 哈希匹配、页数与页序完整、缺页/重页/遮挡标记、版本与版权页核对。转写后复核页锚点与 `baseline/transcription` 记录。

5.4 译文任务在 `tr-02` 前必须完成 `ex-04`；术语登记表在 `rv-01` 前更新；检查器与人工复核凭证入 `evidence`。

## 6. 检查与工具

6.1 本书 Rust 工具链含两个 crates（ADR-0134）：本书检查与工具内核 `thorndike-core/`（二进制 `thorndike`）与 SEP-CN Rust 内核的完全独立副本 `sep-core/`（二进制 `sep`，全量复用自 SEP-CN `9c61660f9`，无对 SEP-CN 路径的依赖）。二者同 workspace、均禁 `unsafe`，输出遵循同一 JSON 信封与退出码约定（0 成功、1 判据违例、2 输入缺失、3 数据/实现错误）。**工具链铁律（ADR-0156，正文 `rules/05/rust-engineering.md` §11）**：全仓 LLVM 原生——Windows 宿主为 `x86_64-pc-windows-gnullvm`（llvm-mingw 的 clang／lld／llvm-ar 驱动＋Ninja），淘汰 MSVC 工具链通道，禁 GNU 工具；Linux 链接驱动为 clang（默认 lld）；CI 步骤脚本一律 pwsh；判定门禁为 `thorndike check toolchain`（并入 `repo`／`all`）。

6.2 首批检查项：

* `thorndike check sources`：核对 `baseline/sources.json` 8 底本与 `baseline/alt-sources.json` 50 对校本的 SHA-256、字节数、必填字段与数量（58 本口径）；正本散落明文不在盘时按 `originals_archive` 从 `_sources/archive/originals.tar` 成员核对（`archive_verified`）；`pdf_pages` 只校验字段，实际 PDF 页数由 2026-12-16／2026-12-21 审计（`_sources/audit/`）另核；
* `thorndike check summary`：核对三语 `SUMMARY.md` 的链接文件、路径安全与 H1 一致（`zh` 必查，`en`／`ru` 存在即查）；`thorndike summary build --check` 拦手改（ADR-0167）；
* `thorndike check quotes`：检查 `zh/` 中的直角引号、直引号与引号配对；
* `thorndike check doc-size`：叙事/规则/规格文件超限检查；
* `thorndike check junk`：根目录白名单与临时物检查；
* `thorndike check pages`：`en/` 页锚点与 `zh/` 页脚注配对检查；
* `thorndike check toolchain`：工具链铁律门禁（ADR-0156）：活体宿主三元组属 LLVM 原生宿主集、`.cargo/config.toml`／`rust-toolchain.toml`／`deny.toml`／`.github/workflows/*.yml` 无 MSVC／GNU 目标与工具、action 钉 SHA、默认 shell 为 pwsh；违例 `E_TOOLCHAIN_*`／`E_ACTION_UNPINNED`；
* `thorndike check transcription`：页级台账与版式台账检查；
* `thorndike errata check|render [--check]`：全局勘误表校验与生成（I 组，D-16／ADR-0145）；机器源 `baseline/errata/errata.jsonl`，人读册 `baseline/errata/errata.md` 由工具生成、禁手改；
* `thorndike fb2 check|render [--check]`：俄语 FB2 → `ru/` GitBook 转换与 1:1 段落守恒（J 组，D-17／ADR-0146）；`rounds check|compare|alto`：多轮独立直读记录与 ALTO 4.4 导出（B0，D-14／ADR-0143）；
* `thorndike check repo`／`all`：仓库门禁聚合（`repo` 含 8 项、`all` 含 `sources` 共 8 底本与 50 对校本哈希校验，58 本口径）；
* `sep termbase check|render|check-md`（及 `sep termbase` 其余子命令）：术语／人名 TBX 机器载体验证与 Markdown 装配（`sep-cn/term`／`sep-cn/person` 剖面；见 §3.6、§8；ADR-0135）；旧 `thorndike termbase` 仅留作旧 `thorndike/term` 剖面的过渡，不入本书门禁；
* `sep-core/` 移植的其余检查与六轴工具（`axis`、`qchain`、`checks/*`）按本书数据适配与沙盘验证进度启用，清单与迁移矩阵见 `specs/081-sep-cn-full-reuse-and-flow-rehearsal/`（ADR-0134）；
* `thorndike check junk` 的白名单由 `rules/layout.json` 单源生成（见 §8）。

6.3 所有机检仅为初筛；语义、学术与体例判断由人工复核，不以机检全绿代替审校。

## 7. 提交与发布

7.1 小步提交，中文一行提交信息，只提交相关文件；提交即推送（如远程可用）。

7.2 `zh/SUMMARY.md` 保持首行 `# Table of contents`；GitBook 显示标题与 H1 同步。

7.3 新卷或新章节首次公开前，确认 `baseline/sources.json` 已登记、`en/` 转写已完成 `ex-04`、检查器通过。

## 8. 继承规则适配与豁免（ADR-0127，2026-12-17）

8.1 规则再基线与层次：`rules/` 除本文件与 `layout.json` 外先于 2026-12-17 升级至 SEP-CN `86517e62b68b7cd89c7188f86c5111c8e82ea467`（ADR-0127），再于 2026-12-18 二次升级至 `a1c9a40ac65a0fd3d07a2ecd478a4166c179ea7b`（ADR-0128），于 2026-12-19 三次升级至 `46d855e93083781e8c52f83de1255623381377b8`（ADR-0131）；本文件是本书覆盖层，与继承规则冲突时以本文件为准；其余继承规则中的 SEP-CN 专有内容按本节读作对应或豁免。

8.2 目录与对象映射：

| 继承规则所称（SEP-CN） | 本书对应／处置 |
| ---------------------- | -------------- |
| `html/<slug>/index.html`（原文网页钉） | **不适用**：本书原文零信任来自 `_sources/` 扫描页图直读，`en/` 为转写底本 |
| `yuanwen`（转换镜像） | **不适用**；对应 `en/` 转写 |
| `zh/<letter>/<slug>.md` 词条字母目录、`en/<letter>/<slug>.md` | **不适用**；本书为 `zh/Volume_<卷>/<章>.md`、`en/Volume_<卷>/<章>.md` |
| `zh/mu-lu-s.md`（分类目录）、`zh/qian-yan/`、`zh/guan-yu/`、`zh/fang-fa-lun/` | **不适用**（本书未建；如未来需要另立 ADR） |
| `baseline/entries.json`、`baseline/en-errata/`、`baseline/en-patches/` | **不适用**；本书为 `baseline/sources.json`、`baseline/alt-sources.json`、`baseline/transcription/`、`baseline/witnesses/`、`baseline/errata/` |
| `zh/shu-yu-biao.md`、`zh/ren-ming-biao.md` 作为手改事实源 | **覆盖**：TBX 机器源为 `baseline/termbase/terms.tbx`、`persons.tbx`；两 MD 为装配产物（§3.6） |
| `baseline/termbase/` 外的 `baseline/term-concepts.md` 等 | 本书暂缺，按需另立 |
| `tools/*.py`、`tools/data/*.json` | `tools/data/*.json` **已复用**（8 件六轴数据表，无 Python，ADR-0134 补记）；`tools/*.py` **不适用**：新增 Python 工具一律不允许；其他数据表落点随 `sep-core` 数据或另立 |
| `public/`、站点 `specs/072-zola-site/`、`pyproject.toml`、`uv.lock`、`.venv/`、`package.json`、`node_modules/` | **不适用**（未携入／未建） |
| `sep-core/`、`sep` 命令 | **已全量独立复用**（ADR-0134）：`sep-core/` 为 SEP-CN `sep-core` 的完全独立副本，二进制 `sep`，命令面随移植可用；涉及 SEP-CN 专有数据路径／转换链者按本表其余行读作不适用或待适配 |
| `baseline/termbase/` 剖面与渲染 | **复用 SEP-CN 剖面**（ADR-0135）：`sep-cn/term`、`sep-cn/person`、`sep-cn/quotation` 与 `sortProfile v1` 原样保留；`zh/shu-yu-biao.md`、`zh/ren-ming-biao.md` 为 `sep termbase render` 装配产物；本书旧 `thorndike/term` 空库剖面退役 |
| `public/`、站点 `specs/072-zola-site/`、`rules/05/site.md` | **不适用**：本书无站点构建链（GitBook 静态骨架） |
| `tools/`、`tools/**/*.py` | **不适用**：本书无 `tools/`；本地草稿在 `script/`（不入库）；新增 Python 工具一律不允许 |
| `rules/11`（ex-01–ex-05 源侧工序） | **不适用**：本书无 `html/` 与转换链；源侧规范见本文件 §2 与 `specs/001-critical-en-base-text/` |
| `rules/standards.json` 落点中的 SEP-CN 路径与工具 | 标准号、版本与状态适用；落点按映射读作本书对应或待建 |
| 继承 ADR 0001–0126 | 继承同号；SEP-CN 0127 及以后不按原号继承（见 §9.2） |
| `checks.yml`、`rust.yml` 等工作流（`rules/05/ci-workflows.md` 旧表） | 本书为 `.github/workflows/ci.yml` 及安全/质量工作流（`codeql.yml`、`scorecard.yml`、`links.yml`、`format.yml`）＋`.github/dependabot.yml`（`rules/05/ci-workflows.md` 已重写） |

8.3 命令映射与豁免：继承规则中 `sep check <项>` 的命令面，本书分两路：书籍门禁读作 `thorndike check <项>`（`sources`、`summary`、`quotes`、`doc-size`、`junk`、`pages`、`transcription`、`all`、`repo`）；SEP-CN 移植命令读作 `sep ...`（`sep-core/` 已全量独立复用，ADR-0134）。其中依赖本书没有的数据（`html/`、`yuanwen`、`entries.json`、`mulu`、`tools/`）或 SEP-CN 专有转换链者（`fetch`、`compare`、`assemble`、`campaign`、`sync`、`clean`、`golden` 的 SEP 夹具等）**本书不适用／待适配**，仅作语义参照。术语／人名登记册以 `sep termbase check|render|check-md` 为门禁命令（ADR-0135）。六轴与学术／格式类检查器已在 `sep-core/src/{axis,qchain}.rs` 与 `sep-core/src/checks/` 全量就位（`style`、`terms`、`academic`、`pairs`、`prose`、`math-zh`、`en-lint`、`stages`、`taskfile`、`layout`、`doc-shape` 等），按 `specs/081-sep-cn-full-reuse-and-flow-rehearsal/` 的适配与沙盘验证进度启用；`thorndike check quotes` 保留为本书引号结构门，六轴 q6 落地时按其迁移原则收口。

8.4 规则地图引用：`rules/README.md` 与继承规则指向 `specs/NNN-*` 的链接，本书实际存在者才构成活引用。本仓规格索引见 `specs/README.md`（现有 000、001、060、081，以及经 ADR-0136 复刻的 SEP-CN 流程规格；以索引为准）。未复刻的 SEP-CN 规格号不构成活引用；继承规则引用的 SEP-CN 规格号为 001–080，本书新建规格编号宜用 ≥081 或经 ADR 另定，避免与继承引用混淆。

8.5 机器可读规则表：`rules/pipeline.json`、`rules/naming.json`、`rules/axioms.json`、`rules/standards.json` 为继承参照（文件内 `book_project_note` 已注明）；标准以 `standards.json` 引用，状态机以本文件 §5.2 为准。`pipeline.json` 中 rv-03–rv-08 的 `gate_owner=true`／六器 `level=hard` 是 SEP-CN T1 的参照值，不表示本书已启用六轴硬门（本书见 `specs/060-six-axis-quality-gates/trial.md` §5）。`rules/layout.json` 为本书版（`thorndike check junk` 唯一白名单源）；`rules/01` 的根级表以该文件为准。

8.6 校验单一源：新增根级条目先登记 `rules/layout.json` 并走 ADR；`thorndike check junk` 直接读取之。任务记录协议见 `tasks/README.md`。

8.7 试金石与六轴：本仓六轴判据表与试金石制度复刻自 SEP-CN `specs/060-six-axis-quality-gates/`（2026-12-17，2026-12-19 同步上游 T1 修订）；本书不沿用 SEP-CN 试金石条目，试金石名单待中文翻译恢复后自制。六轴工具已随 `sep-core/` 全量就位（ADR-0134；`sep audit {cite,logic,grammar,register,measure,punct}` 与 `sep qchain` 沙盘见 `specs/081` results），本书有效门禁仍以 `thorndike check repo` 与 `sep termbase` 六项为准；试金石待中译恢复后另批（ADR-0154 同步口径）。

## 9 再基线与适配纪律（ADR-0131，2026-12-19）

9.1 **基线历史**：继承规则历经五次再基线——首轮 2026-12-17 → SEP-CN `86517e6`（ADR-0127）；二次 2026-12-18 → `a1c9a40ac`（ADR-0128）；三次 2026-12-19 → `46d855e93`（ADR-0131）；四次 2026-12-20 → `9c61660f9`（ADR-0134）；五次 2026-12-28 → `8428aacd`（ADR-0157：去欧化核对单、JSONL 分治账本、参考方法论 v2.1.0、书籍版提示词与账本规范）。每次再基线须记录上游提交号、同步文件清单、保留的本书覆盖文件与合并口径。

9.2 **ADR 编号分界**：`rules/adr/0001`–`0126` 为继承 SEP-CN 的同号 ADR；`0127` 起为本书自有 ADR，不得与上游同号文件混用。SEP-CN 自 `0127` 起新增的 ADR（如上游 `0127-B3.1判官复刻写盘链与引块空行规范形`）不按原号继承；若其内容与本书相关，须先做适配审查，再以本书新号登记并注明“承 SEP-CN ADR-xxxx”，否则仅在规则映射中作语义参照。

9.3 **适配注**：凡继承规则含 SEP-CN 专有路径、命令、工具或规格链接者，应在文件顶部保留“本书适配注”块（格式见 `rules/05/judgment-rights.md` 顶部），指向本节与 §8。适配注不替代正文，也不改变正文含义；冲突时以本文件为准。

9.4 **再基线流程**：①读 SEP-CN 相对上次基线的 `git log`／`git diff`（仅 `rules/`、`.specify/`、`.github/` 等规范面）；②逐文件分类为“直同步／合并（保留本书覆盖）／不适用／需新 ADR”；③合并后复跑 `thorndike check repo`、`sep termbase check --kind terms|persons --idempotent`、`sep termbase render --kind terms|persons --check`、markdownlint 只读与 `cargo test --locked`；④在 `rules/adr/` 新增 ADR 记录基线 commit、文件清单、未继承项与回退点；⑤回退以整批 `git revert` 为准。

9.5 **规则修订**：新增或修改 `rules/` 须走 ADR（只追加，取代链完整）；修改宪法须在提交信息注明“修订宪法 vX.Y”；`rules/layout.json` 根级条目新增须同步 `rules/01` 根级表与 `thorndike check junk`；`specs/` 新规格按 §8.4 编号。
