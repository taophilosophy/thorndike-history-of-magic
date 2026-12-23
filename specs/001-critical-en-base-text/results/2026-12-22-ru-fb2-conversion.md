# 2026-12-22 俄语出版译本 `ru/` 转换（J1–J3）完成报告

* **任务**：001-J1（契约与 Rust 工具）、J2（卷 I 第 1–12 章／Книга I）、J3（卷 II 第 13–23 章／Книга II）
* **日期**：2026-12-22
* **状态**：J1–J3 完成；J4 待翻译阶段执行
* **用户裁定**：D-17（2026-12-22）；`ru/` 入库公开、镜像 en/zh 卷结构并独立 `ru/SUMMARY.md`、转换保真 1:1＋可扩展对齐账、新增 J 组与 Rust `thorndike fb2` 工具（ADR-0146）。

## 输入与版权

| 源文件 | 内容 | 字节 | SHA-256 |
| ------ | ---- | ---- | ------- |
| `_sources/1.fb2` | Книга I《Римская империя》，第 1–12 章 | 1,846,603 | `a7bc00b893a7d11bf46dad217a7a020831699c07e0fd4e2f245638a89c64ce79` |
| `_sources/2.fb2` | Книга II《Ранняя христианская мысль》，第 13–23 章 | 1,462,118 | `7bd588ea3f6b0855d649e9b928f9f78aae133520aefe562968e25ade1027d352` |

* 译本：Елена Ламанова 译，Клуб Касталия（Москва），2018；`2.fb2` ISBN 978-5-519-60640-0，`1.fb2` ISBN 空。
* 权利：俄译本不适用 BSD-2-Clause；已在 `RIGHTS.md` 明示权利归属与处理方式；`ru/` 依用户 D-17 入库公开。
* 覆盖缺口：俄译本仅含原书卷 I 第 1–23 章；第 24–34 章与卷 II–VIII 无俄译，已在 `ru/README.md` 与任务书登记。

## 产物与哈希

| 文件 | 字节 | SHA-256 |
| ---- | ---- | ------- |
| `baseline/ru-sources.json` | 5,163 | `f17bf4475be18d5e942f51b74c3c0e210ed066540a0999abfdf6a4a057a6875b` |
| `baseline/ru-paragraphs.jsonl` | 563,128 | `86a891e535867b38d2338a6bfb8ccdd5cfbea8021e58104598f09ea87388e3de` |
| `baseline/ru-en-alignment.schema.json` | 1,508 | `20bd13f7b06b0f7365d2efcb53dd1cf5f967dea12671a46e295335b444621c2f` |
| `baseline/ru-en-alignment.jsonl` | 0 | `e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855`（空骨架） |
| `ru/SUMMARY.md` | 4,128 | `04e1ac195529a15d016daec98d9bea02cc53ab3c60cda0318ba0fcc3ea3d2972` |
| `ru/Volume_I_The_First_Thirteen_Centuries_of_Our_Era/00_Front_Matter.md` | 1,807 | `cccc55e6782ba6a8326ceb1191d876f53e352f541160df2bbbe3ff86c7e41a05` |
| `specs/001-critical-en-base-text/contracts/ru-fb2.md` | 6,109 | `ef805445b7a07d982e06fd407b2275a75bfd7d0d2c91e2d436437ef857db7ba1` |
| `thorndike-core/src/fb2.rs` | 48,971 | `f06b3976a5f9daafea751d3af8c4ba8d2fe15f4ecedd3fdf77a6d3bbd7d0007f` |

目录：`ru/Volume_I_The_First_Thirteen_Centuries_of_Our_Era/` 共 27 个 Markdown 文件（`00_Front_Matter.md`、`Book_I_Foreword.md`、`Book_II_Foreword.md`、章 01–23）＋`ru/README.md`、`ru/SUMMARY.md`、`ru/.gitbook.yaml`。

## 命令与结果

| 命令 | 结果 |
| ---- | ---- |
| `cargo build --release --locked -p thorndike-core` | 成功 |
| `thorndike fb2 check _sources/1.fb2` | `ok`，exit 0 |
| `thorndike fb2 check _sources/2.fb2` | `ok`，exit 0 |
| `thorndike fb2 render --check` | `ok`，exit 0（生成物与重渲染一致） |
| `cargo test --locked -p thorndike-core --lib fb2::` | 5 通过（FB2 解析、渲染、脚注、1:1 守恒、转义等） |
| markdownlint 只读（`ru/**/*.md`、契约、`RIGHTS.md` 等 33 文件） | 0 issue |
| `thorndike check junk` | `ok` |

## 1:1 段落守恒（`baseline/ru-paragraphs.jsonl`）

* 总计 **1,372** 条记录：正文段 1,235、脚注 127、题词 8、诗歌 2；边注并入 695 段。
* 书 1（Книга I，第 1–12 章＋前言）：**865** 块＝正文 786／题词 6／诗歌 1／脚注 72；边注 431。
* 书 2（Книга II，第 13–23 章＋前言）：**507** 块＝正文 449／题词 2／诗歌 1／脚注 55；边注 264。
* 内容文件 **25** 个（23 章＋2 篇前言）；每章源内容 `<p>` 数与渲染段数守恒，脚注段数守恒；不守恒即 `E_FB2_DRIFT` 失败。
* 记录字段：`para_id`（`ru-b<book>-c<chapter or 0>-p<seq>`）、`book`、`chapter`、`kind`、`margin_note`、`note_id`、`text_sha256`、`chars`、`file`、`file_sha256` 等。

## 转换规则与结构

* 标题 `#`（章）／`##`／`###`（节）；`<subtitle>` 并入紧邻正文段首 `**边注** 正文`；`<epigraph>`／`<poem>` 引用块（连续引用间插入 `>` 防 MD028）；`<emphasis>`→`*…*`；`<a type="note">`→`[^id]` 并于章末输出脚注定义；源 Markdown 特殊字符 ``\ * _ ` [ ]`` 转义；`myheader`／`myfooter`／`empty-line`／`image` 不入正文；标题内 `<p>` 不计入段落数。
* 目录：镜像卷结构，独立 `ru/SUMMARY.md`；`ru/.gitbook.yaml` 指向 `ru/README.md`／`ru/SUMMARY.md`；`rules/layout.json` 与 `rules/01-repository-structure.md` 增 `ru` 条目；`thorndike-core` 新命令 `fb2 check|render`。
* 对齐账：`baseline/ru-en-alignment.schema.json` 定义 `one_to_one`／`split`／`merged`／`ru_only`／`en_only`／`unresolved`，`baseline/ru-en-alignment.jsonl` 为空骨架，J4 随翻译阶段补录。

## 边界与后续

* 俄译本仅作翻译阶段交叉参考，不作文字基准、异文裁定依据或译文底稿；不得据以静默改写 `en/`。
* 未改 `en/`、`zh/`、`baseline/transcription/` 既有台账、A4 `copy-registry.json`、`sep-core/`、SEP-CN；工具纯 Rust、禁 `unsafe`、无新增 Python；`_sources/` 未入库。
* 余项：J4 翻译阶段英俄对齐账；俄译本覆盖缺口（第 24–34 章与卷 II–VIII）保持登记。
