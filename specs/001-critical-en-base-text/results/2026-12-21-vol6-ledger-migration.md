# 001-H2 卷 VI 首批 12 页台账入库与机检记录（2026-12-22 执行）

* 对应任务：`ren-wu-shu-001.md` 001-H2（rev 6，D-15 编入）；来源产物为 B6 首批 2026-12-18 中间件 `_sources/critical/ocr/vol6_arlima/`。
* 范围：卷 VI 底本 `vol6_arlima`（`_sources/vol6_arlima.pdf`，SHA-256 `eee87ee90fb0479c0c04ba7996ea710886aeceea9185322c022a90f29e0b3e2e`，796 页）扫描页 1–12。

## 1 台账迁入

* 迁入文件（逐字节复制，LF）：
  * `baseline/transcription/vol6/pages.jsonl`（12 行，3,143 B，SHA-256 `fe5eaa4b3e50f7aa01c8e9791412eeed164e8e23379077a1af08a17132354ce6`）；
  * `baseline/transcription/vol6/layout.jsonl`（12 行，2,633 B，SHA-256 `f75c5ab336d89eff2d9c74b7c6a52cb6b1c8f98b8f1abe8b18736398c1c208dc`）。
* 记录核对：12 行扫描页 1–12；`blank` 7 条（scan.1–scan.6、ii），`ok` 5 条（i、iii、iv、v、vi）；全部 `source_sha256` 与 `baseline/sources.json` 卷 VI 底本一致。
* 页映：scan.1–scan.6 无印刷页号（封面／藏书票／空白叶）；scan.7＝i（丛书页）、8＝ii（空白）、9＝iii（书名页）、10＝iv（版权页）、11＝v（目录）、12＝vi（目录续）；v／vi 页眉两段式（左页码、中 `CONTENTS`），版式台账以 `running_head: {left, center, right:""}` 记录。

## 2 `en/` 前置页装配

* 目标：`en/Volume_VI_The_Sixteenth_Century/00_Front_Matter.md`（5,245 B，SHA-256 `bda0376e417565a5f9ac32de512189036ebe6e155308f96a1e55daddce041154`）。
* 保留原 H1 `# A History of Magic and Experimental Science, Volume VI: The Sixteenth Century`；按原序落 `<!-- scan.1 -->`…`<!-- scan.6 -->`、`<!-- p.i -->`…`<!-- p.vi -->` 页锚，正文取自 `_sources/critical/ocr/vol6_arlima/pages.md`，未改写文字（仅规范空行与文件尾换行）。

## 3 门禁输出

| 命令 | 结果 |
| ---- | ---- |
| `thorndike --json check transcription` | `ok`，exit 0；`ledger_entries: 23`（vol1 11＋vol6 12）、`layout_entries: 23`、`en_files: 9`、`markers: 23`、`footnote_refs: 36`、`footnote_defs: 36`、`margin_notes: 14` |
| `thorndike check repo` | `ok`，exit 0（2026-12-22 本批时点） |
| `markdownlint-cli2 --config .markdownlint-cli2.jsonc --no-globs "en/**/*.md"`（只读） | 9 files，0 issues |

## 4 B6 旧流程缺口与边界

* B6 首批 12 页为 rev 5（D-14）之前的单轮直读旧流程产物：无 ≥3 轮独立直读记录、无 ALTO 4.4 `alto/<scan_page>.xml`、无 `paragraphs.jsonl`、无 BCP 47／ISO 15924 标注。本任务只解决台账与 `en/` 骨架可机检，**不将其追认为 rev 5 合规**；上述缺口留待 B6 后续批次按其规范补足或重做。
* 本批未改 `_sources/`、`baseline/sources.json`、`baseline/transcription/vol1/`、`zh/`；未新增 Python 工具；未使用本地 OCR／LLM。

## 5 后续

* B6 其余页与其余副本按 B 组规范（结构分析先行＋≥3 轮独立直读＋ALTO 4.4＋TEI P5／JSONL）推进；卷 VI 扫描页 13（vii）起续读。
