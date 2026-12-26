# 2026-12-26 页边段落小标题重分类与 `margin_headings` 字段迁移

* 依据：用户 2026-12-25／26 批准；`rules/00-book-project.md` §2.3、`specs/001-critical-en-base-text/spec.md` §2.3、`content-forms.md`。
* 核对证据：卷 I 底本 `vol1_1923_umich` 扫描页 47（印刷页 1）、54（印刷页 8）目视：
  * 扫描页 54 页底为脚注区（脚注线以下，双栏 1–7 条，可跨栏续排）；
  * 页边短文字位于版心外，分别与对应段落首行齐平，是**页边段落小标题（side-head）**，不是注释；
  * 扫描页 47 右侧 `Aim of this book.` 与第一段首行齐平，页底为脚注，同样不是页边注释。
* 结论：本书真正的注释全部在页底（通常双栏）；页边短文字统一改称“**页边段落小标题（side-head）**”，不叫“边注／旁注”（CY/T 121—2015 中“边注、旁注”属下位注释类型，易混淆）。语义为对应段落开头的标题／摘要，`en/` 仍以段首加粗短句（`**…**`）排，不另立 Markdown 标题层级。

## 变更

| 落点 | 变更 |
| --- | --- |
| `baseline/transcription/vol1/layout.jsonl`、`vol6/layout.jsonl` | 字段 `margin_notes` 迁移为 `margin_headings`；脚注仍在 `footnote_columns`／`footnotes` |
| `thorndike-core/src/checks/transcription.rs` | `MarginNote`→`MarginHeading`；解析、校验、输出字段与错误提示统一改为 `margin_headings`／页边段落小标题 |
| `thorndike-core/src/rounds.rs` | 测试样本 `layout` 字段改为 `margin_headings` |
| `rules/00-book-project.md` §2.3 | 改称页边段落小标题；明确“不是注释”，脚注全部在页底 `footnotes`，通常双栏、可跨栏续排 |
| `specs/001-critical-en-base-text/spec.md` | §2.3 与段落 `kind` 改 `side_head`（保留 `margin_note` 表示真页边注）；§4 装配仍以加粗短句与 `layout.jsonl` 一致 |
| `specs/001-critical-en-base-text/content-forms.md` | `en/` 允许形态：加粗边注 → 加粗段落小标题 |
| `specs/001-critical-en-base-text/ren-wu-shu-001.md` | R-15／R-17／E1 等 001 相关表述同步为页边段落小标题；ru 的 `<subtitle>` 边注表述保留（属另一来源） |
| `baseline/README.md`、`thorndike-core/README.md` | 字段说明、校验判据同步 `margin_headings`／side-head |

## 验证

* `cargo fmt --all -- --check`：通过
* `cargo clippy -p thorndike-core --all-targets --locked -- -D warnings -D unsafe_code`：通过
* `cargo test -p thorndike-core --locked`：通过（transcription 21 项含改名后夹具）
* `./target/debug/thorndike.exe --json check transcription`：exit 0；`ledger_entries=23`、`layout_entries=23`、`en_files=9`、`markers=23`、`footnote_refs=36`、`footnote_defs=36`、`margin_headings=14`
* `./target/debug/thorndike.exe --json check repo`：exit 0

## 边界

* 未改 `en/` 正文、未改脚注编号与栏流；未迁移历史 `results/b0-trial/rounds/*.json` 中的旧字段（历史证据保持原貌）。
* 后续 001 B 组／K 组 OCR 结构分析必须按 `margin_headings` 记，且页边一段文字不得再写作“边注”；真实页边注释才使用 `margin_note`（如未来出现）。
