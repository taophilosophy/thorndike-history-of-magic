# 2026-12-29 章下细粒度标题独立文件与章目录（ADR-0163 落地）

* **用户裁定**（2026-12-29）：“如果 summary 章下有更细粒度的标题，则为其设置独立 `.md`；其上级为以章为名的目录；存在不同细粒度时，以最细粒度的为准。”逐项问答确认：章目录内 `00_章题.md`；节文件名＝SUMMARY 标题去页码（转 slug）；多级标题时嵌套镜像层级；规则＋立即迁移。
* **触发范围**：`baseline/toc.json` 中带 `sections` 的章 4 个、节 17 个——I 第 2 章（5）、I 第 4 章（3）、II 第 59 章（5）、II 第 61 章（4）；`ru/` 覆盖卷一第 2／4 章（8 节）。其余 223 章保持单文件。

## 迁移映射

| 章原路径 | 章目录／章文 | 节数 |
| ---- | ---- | ---: |
| `…/Book_I_The_Roman_Empire/02_Plinys_Natural_History.md` | `…/02_Plinys_Natural_History/00_Plinys_Natural_History.md` | 5 |
| `…/Book_I_The_Roman_Empire/04_Galen.md` | `…/04_Galen/00_Galen.md` | 3 |
| `…/Book_V_The_Thirteenth_Century/59_Albertus_Magnus.md` | `…/59_Albertus_Magnus/00_Albertus_Magnus.md` | 5 |
| `…/Book_V_The_Thirteenth_Century/61_Roger_Bacon.md` | `…/61_Roger_Bacon/00_Roger_Bacon.md` | 4 |

* 节文件：`<罗马号>_<英文题 slug>.md`（如 `I_Its_Place_in_the_History_of_Science.md`）；`en/`、`zh/` 各 17 节，`ru/` 8 节，三语路径逐字镜像。
* H1：`en/` `# I. …`（原题）；`zh/` `# 一、…`（`zh_title`）；`ru/` 按 ru SUMMARY 现题。
* `zh/SUMMARY.md`、`en/SUMMARY.md` 各 336 链接（原 319＋17 节，含 README）；`ru/SUMMARY.md` 35 链接；节标题注记行已改链接行并保留页码尾缀。
* `baseline/toc.json`：4 章 `path`／`chapter_dir`／`file` 与 17 节 `path`／`file` 更新；`structure.paths_count=342`、`section_files_count=17`、`structure.rules` 补条。
* `baseline/ru-sources.json`：第 2／4 章 `dir`／`file` 更新；`thorndike fb2 render` 重渲 26 文件／1,372 段。

## 门禁

| 门禁 | 结果 |
| ---- | ---- |
| `thorndike check summary` | ok，links 336／checked 336 |
| `thorndike check repo` | ok（quotes 337 文件 0 issue、doc-size 0 issue） |
| `thorndike check pages`／`check transcription` | ok |
| `thorndike fb2 render --check` | ok（26 文件、1,372 段、`matches=true`） |
| markdownlint：`en/**`／`zh/**`／`ru/**`（`--no-globs`） | 各 0 issues |
| SUMMARY 链接可达性 | en 336／zh 336／ru 35，miss 0 |

## 规则落点

* `rules/adr/0163-章下细粒度标题独立文件与章目录.md`（新 ADR）；`rules/adr/README.md` 补 0162／0163 行
* `rules/00-book-project.md` §3.1／3.3／3.6（327 结构 `.md`、15 目录、342 路径；章目录规则；节 H1）
* 回退：`git revert` 本批；章文件 `git mv` 反向，删 42 节文件（en 17／zh 17／ru 8），复原 `toc.json` 与三语 SUMMARY。
