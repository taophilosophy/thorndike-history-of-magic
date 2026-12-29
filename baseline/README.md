# baseline 目录

* `sources.json`：八卷底本登记（卷次、版次、PDF 路径、SHA-256、字节数、页数、来源 URL、获取日期、核验状态）；`verification` 字段口径见下节。
* `alt-sources.json`：50 个对校本登记（卷次、文件、页数、字节数、SHA-256、印次年、页宽、文本层与来源注记）；与 8 个底本合计 58 本有效扫描本（2026-12-22 卷 IV 收口，ADR-0144）。文件路径相对 `_sources/`；`printing_year` 的已知疑点见“对校本登记”节。
* `termbase/terms.tbx`、`termbase/persons.tbx`：术语与人名的 TBX-Core 唯一机器事实源（ADR-0106／ADR-0127；当前为 SEP-CN `9c61660f9` 快照，`sep-cn` 剖面，ADR-0135）；同目录 `quotations.tbx`、`schema/`、`*.tpl.md`、`audit.jsonl`、`tbx-profile.md`、`tbx-person-profile.md` 随快照；`zh/shu-yu-biao.md`、`zh/ren-ming-biao.md` 是 `sep termbase render` 生成的装配产物，禁手改。
* `witnesses/`：第二见证本（Project Gutenberg 等）与扫描底本的逐页差异记录；仅作辅助，不作底稿。
* `transcription/<volume>/pages.jsonl`：逐页转写台账（页级）。
* `transcription/<volume>/layout.jsonl`：逐页版式台账（页面结构分析）。
* `errata/`：原书文字与排印疑点登记。
* `toc.json`：目录结构唯一事实源（ADR-0160／0163／0165／0168；schema `thorndike-toc/v1`）——八卷印刷目录逐页 OCR 台账、`structure`（**337** 结构 `.md`／语言：章 227＋节 17＋前置 4＋编前言 3＋附录 68＋索引 17＋勘误附页 1；**14** 目录：5 Book＋4 Appendices＋5 Indices；去重 `path` **351** 条，`paths_count` 与 `section_files_count` 由 `check_structure_counts` 复算，禁手写）、页锚、交叉复核与逐条裁定；en／zh／ru 的卷、编、章、节、附录、索引路径以此为准。

## 底本登记字段（`sources.json`）

| 字段 | 口径 |
| ---- | ---- |
| `edition` | 版次／印次著录：初版年份与实际扫描印次并列（如 “Third printing, 1960 (first edition, Columbia University Press, 1934)”）。 |
| `edition_verified` | 书名页／版权页的版次与印次已核对；仅表示版次著录有据，不表示全部书页已审计。 |
| `verification.sha256_verified` | PDF 的 SHA-256 与字节数已按登记值复核（`thorndike check sources` 可机检）。 |
| `verification.page_count_verified` | 2026-12-16 外部审计（PyMuPDF/pypdf 读取实际页树）已将 PDF 页数与登记值核对；**不**表示逐页内容已转写，也不表示页序映射、逐页图像质量已审计。2026-12-18 由旧字段 `pages_checked` 更名，语义收紧为“页数核对”。`thorndike check sources` 当前只校验 `pdf_pages` 字段为正整数并输出 `pdf_pages_verified:false`，不解析 PDF 页树。 |
| `verification.status` | 源审计（`ex-04`）工作流状态。当前取值 `pending-ex04`＝版次与来源已核，页序映射、缺页／重页、遮挡与清晰度审计尚待执行；新增取值须先在本 README 登记。 |
| `verification.notes` | 核验证据摘要（版权页原文、馆藏章、审计报告引用）。 |

> 页级内容质量另见 `baseline/transcription/<volume>/pages.jsonl` 的 `status`；两者不是同一口径。

## 页级台账 `pages.jsonl`

每行一条 JSON，字段：

| 字段 | 类型 | 必填 | 说明 |
| ---- | ---- | ---- | ---- |
| `volume` | u64 | 是 | 卷号（1–8） |
| `scan_page` | u64 | 是 | 扫描底本 PDF 页序（1 起） |
| `printed_page` | string | 是 | 印刷页标签（阿拉伯数字如 `"8"`，罗马数字如 `"xii"`，无页码可用 `scan.N`） |
| `status` | enum | 是 | `ok` / `unclear` / `missing` / `blank`；`unclear`／`missing` 触发告警并须对照 `errata/`；`blank` 为原书空白页（不告警） |
| `notes` | string | 否 | 页级摘要：承接关系、页边段落小标题、脚注范围、跨页续接、分栏提示 |
| `source_sha256` | string | 是 | 该卷底本 PDF 的 SHA-256，须与 `sources.json` 一致 |

## 版式台账 `layout.jsonl`

逐页记录扫描页面的物理结构（基准：卷一扫描页 47–57，印刷页 1–11）。每行一条 JSON：

| 字段 | 类型 | 说明 |
| ---- | ---- | ---- |
| `volume` / `scan_page` / `printed_page` | u64 / u64 / string | 与 `pages.jsonl` 同键对应 |
| `running_head` | null 或 `{left,center,right}` | 页眉结构；`left/center/right` 三段可缺省为空串（至少一段非空，且须有一段含印刷页标签）：卷 I 三段式，卷 III／VI／VIII 常见两段式（左题名、右页码）；章首页为 `null` |
| `margin_headings` | 数组 | 页边段落小标题（side-head，非注释）；每条含 `side`（`left`/`right`）、`text`（还原后的段落小标题）、`printed_lines`（原书逐行折行，行末连字符保留）、`paragraph_anchor`（所依附段落的原文起首，须在对应页 `en/` 正文中命中）。原书脚注全部归 `footnote_columns`／`footnotes`，通常页底双栏、可跨栏续排 |
| `footnote_columns` | 0 / 1 / 2 | 页面底部脚注栏数（0 为无脚注；1 为通栏；2 为左右双栏） |
| `footnotes` | 数组 | 每条含 `key`（`fn<页>-<序号>`）、`columns`（`["full"]` 或 `["left"]`/`["right"]`/`["left","right"]`）；跨页续接用 `continues_on_next_page: true` 与 `continued_from_previous_page: true` 成对标记 |
| `notes` | string | 本页结构说明：页边段落小标题对应段落、脚注分栏流向、跨栏断字合并、页末是否断句等 |

### 结构说明（卷一印刷页 1–11 实测）

* 正文为单栏排版，正文宽度随页边段落小标题位置内缩；页边段落小标题（side-head，非注释）出现在左外缘或右外缘，常排成 2–4 小行，个别 7 行（p.5）。转写规则为对应段首加粗短句，并在 `layout.jsonl` 的 `margin_headings` 中保留原折行与侧别。脚注全部在页底脚注区（通常双栏、可跨栏续排），不称边注。
* 脚注集中在页面底部，按栏自左向右、自上而下排；同一脚注可跨左右栏（`fn2-1`、`fn3-1`、`fn5-3`、`fn6-4`、`fn7-1`、`fn10-6`），甚至跨页续接（`fn10-7` 自 p.10 右栏底部续至 p.11 左栏再跨至右栏，随后才是 `fn11-1..3`）。
* 页眉：偶数页 `页码 | MAGIC AND EXPERIMENTAL SCIENCE | CHAP.`；奇数页 `I | INTRODUCTION | 页码`；章首页无页眉。
* 页末多与下页首句接续（p.1–11 全部止于句中），`<!-- p.N -->` 必须落在词间断点处。

## 对校本登记（`alt-sources.json`）

* 50 个副本由 `_sources/audit/alt-manifest.json` 机械转装（2026-12-28 前为 `_sources/alt/manifest.json`）；`file` 为历史逻辑路径（相对 `_sources/`），`sha256`／`bytes`／`pages` 为登记字段；`check sources` 校验文件存在、哈希／字节数与字段类型，页数由 2026-12-16 外部审计另核（机检当前不解析 PDF 页树）。2026-12-28 起 58 本正本归档于 `_sources/archive/originals.tar`（`originals_archive` 字段），`check sources` 对归档成员核对 SHA-256 与字节数；活动渲染本见 `_sources/clean/`（ADR-0158）。
* `printing_year` 是**清单著录值，不是经过页图核验的印次结论**。卷四、卷五的 IGNCA 副本存在疑点：
  * 2026-12-21 已对全部 41 本历史对校本逐页图 OCR 复核版权页并更正 `printing_year`／`source_note`（见 `_sources/audit/alt_printing_corrections-2026-12-21.md`、`state/historical_screening.md`）；其中 `vol4_1934_zl-64265af4.pdf` 为现代重印（`"later"`），`vol4_1934_ignca38121.pdf` 版权页列 1934/1953/1960、实际印次待核（`"later"`）。
  * 用户 2026-12-21 裁定：历史对校本仅删除缺陷副本 `vol1_1923_duxiu.pdf`（缺版权页），其余 40 本全部保留作比较（不计成本，力求最佳）；文字基准依 ADR-0130（2026-12-18）统一为八卷初版初印，各卷后印次与 1929 订正二印均作对校本／见证本，异文按 `specs/001` 逐条裁定。

## 内容形态台账（rev 9／L1，2026-12-24）

* `content.jsonl`、`characters.jsonl`：字段、枚举与跨字段规则见 `specs/001-critical-en-base-text/contracts/content-forms.md`；L1 工具 `thorndike content check --volume <N>` 校验；当前 B lane 尚未产出，字段说明以契约为准。
* `en/assets/<Volume_Folder>/manifest.json`：资产台账；裁切图只从页图原像素裁切，PNG，空 alt 链接用 `../assets/<Volume_Folder>/<file>`；契约与 Schema 同在 `contracts/`。
* 本目录既有 `pages.jsonl`／`layout.jsonl` 字段不变；`layout.jsonl` 增 `content_types`／`content_status`／`content_regions`，由 L2 随 B lane 写入。

## 校验

```sh
cargo run --locked --release -- check repo      # 台账、页锚点、脚注与版式结构
cargo run --locked --release -- check all       # 追加 8 底本与 50 对校本哈希（需本地 _sources/）
./target/release/sep --json termbase check --kind terms --idempotent
./target/release/sep --json termbase check --kind persons --idempotent
./target/release/sep --json termbase render --kind terms|persons --check
```

`check transcription` 完整校验规则见 `thorndike-core/README.md`。底本 PDF 不纳入 Git。底本版次核验证据见 `_sources/audit/baseline_verification-2026-12-16.md` 与 `_sources/audit/baseline_replacement-2026-12-21.md`：2026-12-21 经用户批准替换后，底本卷 I–III、V–VIII 为初版初印（I 1923 UMich 28631、II 1923 DLI 2015.201717、III 1934 OSU、V 1941 OSU、VII–VIII 1958 OSU）；卷 I 原选 DLI 2015.42956 与卷 II 原选 DLI 2015.42958 经完整性复核缺页已删除，卷 IV 仍为 1960 第三印、卷 VI 为 1941 初版初印（arlima）；八卷文字基准均为初版初印（ADR-0130／ADR-0138）。对校本卷四／五 IGNCA 副本的 `printing_year` 疑点见上节；该结论不适用于对校本。
