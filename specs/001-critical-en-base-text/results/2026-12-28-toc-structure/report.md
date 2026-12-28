# 2026-12-28 目录结构定稿（001 目录任务·第三阶段）

* **状态**：目录结构已确定（`baseline/toc.json` 的 `structure` 与每个条目的 `path` 字段，321 条路径无重名）；尚未迁移 `en/`、`zh/`、`ru/` 文件，未改工具与规则。
* **基准**：`baseline/toc.json`（sha256 `ba3124a52486beeaad1d82e931b99ed97f2a3c33ef2d70d1e845b2f7d8d2df9f`，242,227 B；已含 50 对校交叉复核与逐条页图裁定结果）。

## 1 结构裁定（原 5 项待裁定的确定）

1. **卷一 vii–viii 合刊续页**：不属卷一卷内结构；卷一仅 BOOK I–III（章 1–34）、Indices；BOOK IV–V 与对应索引归卷二（卷二自身目录为准）。卷一目录页锚仍保留在 `toc_pages`。
2. **卷三、四、六卷末未列索引**：不纳入本次目录结构（原书印刷 CONTENTS 未列；保留在 `structural_findings` 与 `crosscheck.structural_findings`，待转写阶段另案）。
3. **附录条目**：最深层结构条目，逐条独立 `.md`，置于各卷 `Appendices/`；编号沿用原书（卷三 01–38、卷四 39–62、卷五 01–03、卷六 04–06）。
4. **索引**：卷一、二原书有 `Indices:` 分组，建 `Indices/` 目录（`General.md`、`Bibliographical.md`、`Manuscripts.md`）；卷八两条索引无分组标题，直置卷根（`General_Index.md`、`Index_of_ManusCripts.md`）。
5. **卷一第 11 章目录误印 `II.`**：`toc.json` 保留原印 heading；章号与文件名按 11（`11_Neo_Platonism_and_Its_Relations_to_Astrology_and_Theurgy.md`）；待登记 errata。

## 2 目录树（模式）

```text
en/
  SUMMARY.md
  Volume_I_The_First_Thirteen_Centuries_of_Our_Era/
    Preface.md
    Abbreviations.md
    Designation_of_Manuscripts.md
    List_of_Works_Frequently_Cited_by_Author_and_Date_of_Publication_or_Brief_Title.md
    01_Introduction.md
    Book_I_The_Roman_Empire/
      00_Foreword.md
      02_Plinys_Natural_History.md … 12_Aelian_Solinus_and_Horapollo.md
    Book_II_Early_Christian_Thought/
      00_Foreword.md
      13_The_Book_of_Enoch.md … 23_Fusion_of_Pagan_and_Christian_Thought.md
    Book_III_The_Early_Middle_Ages/
      24_The_Story_of_Nectanebus_or_the_Alexander_Legend_in_the_Early_Middle_Ages.md … 34_Marbod.md
    Indices/
      General.md
      Bibliographical.md
      Manuscripts.md
  Volume_II_The_First_Thirteen_Centuries_of_Our_Era/
    Book_IV_The_Twelfth_Century/
      35_The_Early_Scholastics.md … 50_Ancient_and_Medieval_Dream_Books.md
    Book_V_The_Thirteenth_Century/
      00_Foreword.md
      51_Michael_Scot.md … 72_Conclusion.md
    Indices/
      General.md
      Bibliographical.md
      Manuscripts.md
  Volume_III_Fourteenth_and_Fifteenth_Centuries/
    01_The_Outlook_at_the_Opening_of_the_Fourteenth_Century.md … 37_Other_Alchemy_of_the_Later_Fourteenth_Century.md
    Appendices/
      01_Magister_Romanus.md … 38_Manuscripts_of_Petrus_de_Zelence.md
  Volume_IV_Fourteenth_and_Fifteenth_Centuries/
    38_The_Lullian_Alchemical_Collection.md … 67_Conclusion.md
    Appendices/
      39_Manuscripts_in_Continental_Libraries_of_Works_in_the_Lullian_Alchemical_Collection.md … 62_Jerome_of_Sancto_Marcho.md
  Volume_V_The_Sixteenth_Century/
    01_Intellectual_Conditions_and_Characteristics_of_the_Sixteenth_Century.md … 30_Thomas_Erastus.md
    Appendices/01_Cocles_on_the_Morbus_Gallicus.md … 03_Alchemical_Bibliography.md
  Volume_VI_The_Sixteenth_Century/
    31_Post_Copernican_Astronomy.md … 48_Summary_and_by_Products.md
    Appendices/04_Genitures_of_Men_of_Learning.md … 06_Printers_of_the_Sixteenth_Century.md
  Volume_VII_The_Seventeenth_Century/
    01_Backward_Glances.md … 23_Physics_and_Astronomy_After_Descartes.md
  Volume_VIII_The_Seventeenth_Century/
    24_Natural_History_Especially_of_Animals.md … 40_The_Last_Decade.md
    General_Index.md
    Index_of_ManusCripts.md
```

* 逐条完整路径表：`paths.tsv`（321 条；所有路径均相对语言根，最大长度 186 字符）。
* 一个生成长文件名示例：`Volume_V_The_Sixteenth_Century/Appendices/02_Works_on_Chiromancy_in_Manuscripts_and_Incunabula_Arranged_Alphabetically_by_Their_Incipits_with_Some_Further_Notes.md`。

## 3 命名与层级规则

1. **语言各自 SUMMARY**：`en/SUMMARY.md`、`zh/SUMMARY.md`、`ru/SUMMARY.md`；不设跨语言共用 summary 目录。根 `.gitbook.yaml` 仍指 `zh/SUMMARY.md`，`ru/.gitbook.yaml` 维持 ru 空间。
2. **卷文件夹**：沿用既定英文卷名（`Volume_I_The_First_Thirteen_Centuries_of_Our_Era` 等 8 个）。
3. **编目录**：仅卷一、二设 `Book_I…`–`Book_V…`（卷一 Book I–III，卷二 Book IV–V）；卷三至卷八原书无编，不造 Book。
4. **章文件**：`NN_English_Title.md`；`NN` 为原书章号两位（罗马章号折为阿拉伯）：卷一 1–34、卷二 35–72、卷三 1–37、卷四 38–67、卷五 1–30、卷六 31–48、卷七 1–23、卷八 24–40。标题取章题冒号前主标题，ASCII slug，Title_case（`and/of/the/…` 小写；罗马数字保留大写，如 `John_XXII`、`Magic_in_Dispute_II`）。卷一第 1–23 章沿用已有 `baseline/ru-sources.json`／`ru/` 文件名（`01_Introduction.md` … `23_Fusion_of_Pagan_and_Christian_Thought.md`）。
5. **前置条目**：卷一原书目录顶层的前置条目各为卷根独立 `.md`（无 `Front_Matter/` 目录）：`Preface.md`、`Abbreviations.md`、`Designation_of_Manuscripts.md`、`List_of_Works_Frequently_Cited_by_Author_and_Date_of_Publication_or_Brief_Title.md`。
6. **Foreword**：编内独立 `00_Foreword.md`（置对应 Book 目录下）。
7. **节标题与分析提要**：不拆 `.md`；保留在 `toc.json` 的 `sections` 与 `synopsis`。
8. **附录**：`Appendices/` 目录；每条 `NN_…md` 保持原书编号（卷二 39–62 不改为本地 01–24）。
9. **索引**：卷一、二 `Indices/`（无编号 `General.md` 等）；卷八卷根 `General_Index.md`、`Index_of_ManusCripts.md`（保留原题拼写 `ManusCripts`）。
10. **`zh/` 与 `ru/` 重排**：卷/编/章/附录/索引相对路径与 `en/` 逐字镜像；`zh/` 的装配产物 `shu-yu-biao.md`、`ren-ming-biao.md` 暂留 `zh/` 根（不属卷结构）；`ru/` 仅映射原书卷 I 的 Book I–II（章 1–23）：`01_Introduction.md` 置卷根、`02–12` 在 `Book_I_The_Roman_Empire/`、`13–23` 在 `Book_II_Early_Christian_Thought/`，两篇 Foreword 改名 `00_Foreword.md` 置对应 Book 下；其余卷/编无俄文不造空目录。`ru/` 自有 `00_Front_Matter.md` 参考资料初拟暂留卷根，待 `thorndike fb2 render` 改路径时再定。

## 4 数量

| 卷 | 编目录 | 章文件 | 节（不建文件） | 提要（不建文件） | 前置 | 编前言 | 附录 | 索引 | 结构文件数 |
| -- | ---: | --: | --: | --: | --: | --: | --: | --: | --: |
| I | 3 | 34 | 8 | 0 | 4 | 2 | 0 | 3 | 43 |
| II | 2 | 38 | 9 | 0 | 0 | 1 | 0 | 3 | 42 |
| III | 0 | 37 | 0 | 37 | 0 | 0 | 38 | 0 | 75 |
| IV | 0 | 30 | 0 | 29 | 0 | 0 | 24 | 0 | 54 |
| V | 0 | 30 | 0 | 30 | 0 | 0 | 3 | 0 | 33 |
| VI | 0 | 18 | 0 | 18 | 0 | 0 | 3 | 0 | 21 |
| VII | 0 | 23 | 0 | 0 | 0 | 0 | 0 | 0 | 23 |
| VIII | 0 | 17 | 0 | 0 | 0 | 0 | 0 | 2 | 19 |
| **合计** | **5** | **227** | **17** | **114** | **4** | **3** | **68** | **8** | **310** |

（`paths.tsv` 共 321 条 `path`＝310 个结构文件＋5 个 Book 目录＋4 个 Appendices 目录＋2 个 Indices 目录。）

## 5 回退与下一步

* 回退：本阶段只改 `baseline/toc.json`（增 `structure` 与每个条目的 `path`）并新增本目录证据；删这两个字段与 `results/2026-12-28-toc-structure/` 即撤回结构定稿。
* 下一步（待指示执行）：写 ADR；修订 `rules/00-book-project.md` §3、`rules/01-repository-structure.md`、`baseline/README.md`；按 `paths.tsv` 迁移 `en/`、`zh/`、`ru/`（保留 git 历史）；生成三语 `SUMMARY.md`；同步 `thorndike check summary` 与 `fb2 render` 及测试。当前未动任何正文、工具、规则。

## 6 三语 SUMMARY 更新（2026-12-28）

* 已按 `baseline/toc.json` 的 `structure`／`path` 生成 `en/SUMMARY.md`（356 行）、重排 `zh/SUMMARY.md`（356 行）、重排 `ru/SUMMARY.md`（35 行，仅卷 I Book I–II 章 1–23）。
* 三语均保持首行 `# Table of contents`；卷为 `##` 标题，卷/编/附录/索引组行用无链接分组行，条目相对路径与 `toc.json` 一致；`zh` 标题未译者暂以“第N章 + 英文题”占位；`ru` 用现有俄文 H1 题。
* **注意**：目标 `.md` 文件多数尚未迁移/建立，因此当前 `thorndike check summary` 会对缺失目标报错；待执行目录迁移并生成目标页后再转绿。
