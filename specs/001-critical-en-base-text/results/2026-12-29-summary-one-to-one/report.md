# 2026-12-29 SUMMARY 1:1 复刻原书目录（ADR-0161）落地报告

* **用户裁定**（2026-12-29）：①“1:1 复刻物理书籍目录”落点在 **SUMMARY 及其具体结构**；②节标题与提要“**为章下级标题，以此类推**”；③中文目录**删英文题，H1 一并去英**；④ru 的 Book 子目录迁移与 fb2 链修复**本批一并做**。
* **依据**：`rules/adr/0161-SUMMARY一比一复刻原书目录与行形态三分.md`；`rules/00-book-project.md` §3.6／§3.7（已改写）；`baseline/toc.json` 为唯一生成源。

## 1 缺口修复（对照印刷目录）

| 项 | 印刷目录 | 修复前 | 修复后 |
| -- | -------: | -----: | -----: |
| 编（BOOK） | 5 | 5（分组行） | 5 |
| 章 | 227 | 227 | 227 |
| **节标题** | **17** | **0** | **17**（注记行，附页码） |
| **分析提要** | **114** | **0** | **114**（中文 114 条，注记行） |
| 前置条目 | 4 | 4（但有孤儿） | 4 |
| 编前言 | 3 | 3 | 3 |
| 附录 | 68 | 68 | 68 |
| 索引 | 8 | 8 | 8 |
| **卷首页** | 8 | **0（孤儿文件）** | **8**（卷下首个链接行） |
| **页码** | 327 项 | **0** | 链接行与注记行均带原书页码 |
| 行形态 | — | 只有链接行＋分组行 | 链接行／分组行／注记行三分 |

## 2 三语 SUMMARY 现状

| 语言 | 行数 | 链接行 | 分组行 | 注记行 |
| ---- | ---: | -----: | -----: | -----: |
| `en/SUMMARY.md` | 503 | 319 | 19 | 150 |
| `zh/SUMMARY.md` | 503 | 319 | 19 | 150 |
| `ru/SUMMARY.md` | 45 | 27 | 4 | 12 |

* `zh/SUMMARY.md` 链接文字**全中文**（含页码尾缀；模态检查见 §4），`en/` 为英文原题，`ru/` 为俄文原题（限卷 I 章 1–23）。
* 三语均由 `script/build_summaries.py` 从 `baseline/toc.json` 生成（禁手改）；生成后三语链接全部可达（miss 0）。

## 3 落地改动

1. **`baseline/toc.json`**：新增逐项 `zh_title`（310 项）与 `zh_synopsis`（114 条，卷三–卷六）；`zh_title` 是中文题的唯一机器源。
2. **`zh/` H1 去英**：244 个 zh 文件的 H1 改为纯中文（如 `# 第一章 导论`、`# 第1卷 公元最初十三个世纪（上）`），与 `toc.json` 的 `zh_title` 逐字一致。
3. **节标题中文**：17 条（卷一 ch2 的 I–V、ch4 的 I–III，卷二 ch59 的 I–V、ch61 的 I–IV）译作“一、…”，随章下注记行排入。
4. **提要中译**：卷三 37、卷四 29、卷五 30、卷六 18，共 114 条，逐条按原书破折号分段译作“——”分隔的提要串，入 `zh_synopsis`。
5. **`ru/` 迁移**：15 个 Book I 章、9 个 Book II 章 `git mv` 入 `Book_I_The_Roman_Empire/`、`Book_II_Early_Christian_Thought/`；两篇 Foreword 改名 `00_Foreword.md` 入对应编目录；`01_Introduction.md` 留卷根（原书卷级章）。`baseline/ru-sources.json` 增 `chapters[].dir`；`thorndike fb2` 支持章文件子目录与前言随编目录，`fb2 render` 27 文件、1,372 段重渲染，`render --check` 通过。
6. **`fb2` 不再写 SUMMARY**：`ru/SUMMARY.md` 改由 `script/build_summaries.py` 生成（原 `render_summary` 删除，测试同步改写），避免每次 `fb2 render` 覆盖 1:1 目录。
7. **检查器放宽**（`thorndike-core/src/checks/summary.rs`）：链接文字允许 `H1 + 空格 + 页码`（阿拉伯或罗马数字），其余仍严格比对；新增 2 项单测。

## 4 门禁

| 门禁 | 结果 |
| ---- | ---- |
| `thorndike --json check summary` | ok，links 319／checked 319，errors 0 |
| `thorndike --json check all` | ok，exit 0 |
| `thorndike --json fb2 render` / `render --check` | ok（27 文件、1,372 段） |
| `cargo test --locked -p thorndike-core` | 303 passed／0 failed（lib）＋9（CLI）＋2（TEI） |
| markdownlint（`en/`、`zh/` 目录级剖面各 319 文件） | 0 issues |
| `sep termbase render --kind terms | persons --check` | 均 ok |

## 5 未做／待办

* **卷七、卷八提要**：原书印刷目录这两卷**无分析提要**（`toc.json` 中两卷 `synopses=0`），故无译文；此前误加的 23 条虚构提要已清除。
* **`zh/` 正文**仍是骨架（只有 H1＋页码锚），本批只改 H1 与目录，未推进翻译。
* **ADR-0161 落点条文**已写入 `rules/00` §3.6／§3.7；`rules/01` 的 SUMMARY 规则节待补同口径（下一批）。
* 撤回方式：`git revert` 本批；`ru/` 迁移可 `git mv` 反向还原，`fb2` 改动以 `render_summary` 恢复旧行为。
