# 俄语译本 FB2 转换契约（ru-fb2，001-J1）

* 状态：生效（2026-12-22，001-J1；用户 D-17 裁定；ADR-0146）
* 上位：`specs/001-critical-en-base-text/spec.md` §0.2（D-17）、J 组任务；`ru/README.md`
* 工具：`thorndike fb2 check <FILE>`、`thorndike fb2 render [--check]`（`thorndike-core/src/fb2.rs`，纯 Rust，禁 `unsafe`）

## 1 目的与边界

本契约固定俄语出版译本的源登记（`baseline/ru-sources.json`）、FB2 → GitBook Markdown（`ru/`）的转换约定、段落清单（`baseline/ru-paragraphs.jsonl`）字段与英俄对齐账（`baseline/ru-en-alignment.jsonl`）Schema。俄译本仅作翻译阶段交叉对照参考，不作为文字基准或异文裁定依据；转换工具只做机械转换与计数守恒校验。

## 2 源登记 `baseline/ru-sources.json`

* `schema` 固定 `thorndike-ru-sources/v1`；`books[]` 中每本含 `book`、`volume`、`source`（相对仓库根的 `_sources/*.fb2`）、`sha256`、`bytes`、`author`、`book_title`、`translator`、`publisher`、`place`、`year`、`isbn`、`foreword_file`、`foreword_label`、`chapters[]`（`chapter`、`file`、`title_en`）。
* `render` 前逐一校验源文件字节数与 SHA-256；不符即数据错误（exit 3）。
* 当前登记：book 1＝`_sources/1.fb2`（Книга I，第 1–12 章），book 2＝`_sources/2.fb2`（Книга II，第 13–23 章）；两本均映射卷 I 文件夹。俄译本仅覆盖原书卷 I 的 Book I／Book II（第 1–23 章），卷 I 第 24–34 章与卷 II–VIII 无俄译文本。

## 3 输出结构与转换映射

* 目录：`ru/SUMMARY.md`、`ru/Volume_I_The_First_Thirteen_Centuries_of_Our_Era/`（镜像 `en/`／`zh/` 卷文件夹名）；章文件 `NN_English_Title.md`（章英文题 slug 见登记）；前置页 `00_Front_Matter.md`；书前 ПРЕДИСЛОВИЕ 独立为 `Book_I_Foreword.md`、`Book_II_Foreword.md`；`ru/README.md` 为静态说明，不属生成物。
* 章节识别：无编号标题的容器节递归；标题形如 `<数字>.` 的节为章；标题含 `ПРЕДИСЛОВИЕ` 的节为前言。登记的章号集合须与 FB2 实得集合一致。
* 标题：章标题 → `#`；嵌套子节标题 → `##`／`###`；标题文本取 `<title>` 各 `<p>` 拼接。
* 正文 `<p>` → 段落；`<subtitle>`（边注）并入紧邻正文段首为 `**边注** 正文`；`<emphasis>` → `*…*`；`<strong>` → `**…**`；`<a type="note" l:href="#id">` → `[^id]`；其他 `<a>`（http/https）→ `[文](url)`；`<code>` → `` `…` ``；源文本中的 Markdown 保留字符（`\`、`*`、`_`、`` ` ``、`[`、`]`）转义。
* `<epigraph>` → 引用块（`<p>` 与 `<text-author>` 分行）；连续引用块以 `>` 分隔行相接。`<poem>`／`<stanza>`／`<v>` → 逐节引用块，`<v>` 每行一行。
* `<notes>` 体（`body@name="notes"`）的节按 `id` 建表；本文件引用的脚注按首现顺序在文件末输出 `[^id]: …`，多段脚注续段缩进 4 空格。正文引用的脚注 id 必须全部有定义，未定义即渲染失败。
* `myheader`／`myfooter`（OOoFBTools 非原文封装）与 `<empty-line>`／`<image>` 不入正文；`<title>` 内的 `<p>` 不作文本段。
* 文本规范化：空白（含 NBSP、换行）折叠为单空格并去首尾；NFC 按 UTF-8 输出；不改正俄文原书拼写与标点。

## 4 段落 1:1 守恒与清单 `baseline/ru-paragraphs.jsonl`

* 守恒判据：每一章／前言的源内容 `<p>` 数（排除 `<title>` 内 `<p>` 与 `myheader`／`myfooter`）＝渲染清单中该文件 `kind` 为 `paragraph` 或 `epigraph` 的块数；脚注正文 `<p>` 数＝该文件 `kind=note` 块数。任一不等即渲染失败。
* 清单每行字段：`para_id`（`ru-b<book>-c<章或 0>-p<四位序>`，文件内顺序）、`book`、`chapter`（0 为前言）、`file`、`ordinal`、`kind`（`paragraph`／`epigraph`／`poem`／`note`）、`margin_note`（可空）、`note_id`（可空）、`text_sha256`（纯文本 SHA-256）、`chars`、`file_sha256`（整文件 SHA-256）。清单按 `para_id` 排序，确定性输出。
* 当前实测（2026-12-22）：1,372 条＝正文段 1,235＋题词 8＋诗歌 2＋脚注 127；边注并入正文段 695 条；25 个正文文件。
* 英俄对齐账 `baseline/ru-en-alignment.jsonl` 使用 `baseline/ru-en-alignment.schema.json`：`ru_para_id`、可选 `ru_para_ids`、可选 `en_para_id`／`en_locator`、`alignment`（`one_to_one`／`split`／`merged`／`ru_only`／`en_only`／`unresolved`）、`status`（`aligned`／`pending`／`unresolved`）、`evidence`、`notes`。当前 `en/` 仅卷 I p.1–11，对齐账为空，随 B／C 组转写推进补录。

## 5 命令与退出码

| 命令 | 行为 | 通过 `data` 字段 |
| ---- | ---- | ---------------- |
| `thorndike fb2 check <FILE>` | 校验单本 FB2 良构、命名空间、结构统计 | `file`、`chapters`、`content_paragraphs`、`notes` |
| `thorndike fb2 render [--registry <JSON>]` | 校验源哈希后写出 `ru/` 与段落清单 | `registry`、`files`、`paragraphs`、`written` |
| `thorndike fb2 render --check` | 只读比对既有 `ru/`、`ru/SUMMARY.md` 与段落清单 | `registry`、`files`、`paragraphs`、`matches`（不一致时附 `mismatches`） |

| 退出码 | 含义 |
| -----: | ---- |
| 0 | 通过 |
| 1 | 判据违例：`E_FB2_ROOT`、`E_FB2_STRUCT`、`E_FB2_DRIFT` |
| 2 | 输入缺失（`E_INPUT`，含 `_sources/*.fb2` 缺失） |
| 3 | 数据／写入错误（`E_DATA`，含源哈希不符、解析失败、守恒失败、原子写失败） |

## 6 权利与标准参照（不宣称合规）

* 权利：俄译本著作权归译者与出版者（Клуб Касталия，2018）；按用户 2026-12-22 裁定公开入库，仅作对照参考，不适用 BSD-2-Clause 许可（见 `RIGHTS.md`）。
* 标准参照：FB2 2.0（FictionBook XML）；ISO/IEC 21778:2017（JSONL 清单）；ISO 8601-1:2019／GB/T 7408-2005（日期）；GB/T 1.1-2020（体例）；Markdown 体例按仓库 `.markdownlint-cli2.jsonc`。均为版本级参照，未核条款号不引条款。
