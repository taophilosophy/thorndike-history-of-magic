# 0167. SUMMARY 生成器 Rust 化进工具链（`thorndike summary build`）与三语 H1 门禁扩面

状态：accepted | 日期：2026-12-29 | 用户裁定：2026-12-29 | 关系：落地 ADR-0163／ADR-0165 的“SUMMARY 由脚本生成、禁手改”；扩展 ADR-0161 的 H1 比对范围与判据

## 背景

ADR-0165 第 8 条已登记该结构债：`script/` 按 `.gitignore:185` 整目录不入库（全仓从未跟踪），故 ADR-0163 的“SUMMARY 由生成器产出、禁手改”在仓库层面**没有受控实现**——生成器只存在于本机工作区，任何人（含 AI）都可直接手改三语 SUMMARY 而无机检可拦。用户 2026-12-29 裁定：Rust 化进工具链。

实施过程中暴露三处既有事实，均须一并处理：

1. **`ru/` 题文不一致**：`ru/SUMMARY.md` 的链接文字是**英文题**（`2. Pliny's Natural History`），而 `ru/` 各文件 H1 是**俄文**（`2. «ЕСТЕСТВЕННАЯ ИСТОРИЯ» ПЛИНИЯ`）。因 `check summary` 只校验 `zh/`，此不一致从未被发现。
2. **`en/` H1 与目录系统性不一致（235 处）**：`toc.json` 的 `heading` 含原书章号与附录编号（`2. Pliny's…`／`39. Manuscripts…`／`I. Life`），而 `en/` 文件 H1 章**不含**号（`Pliny's Natural History`）、附录**含**号（`# 1. Magister Romanus`）；卷首页 H1 为全称 `A History of Magic and Experimental Science, Volume I: …`。
3. **卷一目录全大写**：原书 CONTENTS 印 `INTRODUCTION`，文件 H1 为 `Introduction`。

## 决策

1. **新增 `thorndike summary build`**（`thorndike-core/src/summary.rs`）：读 `baseline/toc.json` 确定性生成三语 `SUMMARY.md`。
   * 缺省生成全部三语并原子写盘；`--check` 只读比对、不写盘；`--lang <en|zh|ru>` 限单语。
   * `--check` 只比对**已存在**的 SUMMARY：未建的语言不因缺文件而失败（生成动作才创建它们）。
   * 违规码：`E_SUMMARY_BUILD_DRIFT`（手改漂移）、`E_SUMMARY_BUILD_MISSING`（读失败）。
   * 生成幂等：同一 `toc.json` 连续两次运行字节一致。

2. **行形态与标题取值规则**（承 ADR-0161／0163／0165，按语种分派）：

   * `zh`：取 `zh_title`（含中文章号），与 `zh/` 文件 H1 逐字相等。
   * `en`：取 `heading`，**去掉**原书章号前缀（阿拉伯数字后接句点，如 `2.`；罗马数字后接句点，如 `I.`）；**附录保留**编号（附录 H1 本含编号）；卷首页用全称。
   * `ru`：取 `ru/` 现有文件的 H1（文件名 → H1 的递归采集表），无对应文件回退 `heading`。此即 Python 版 `ru_titles()` 的等价实现。

3. **`check summary` 扩面至三语**（`checks/summary.rs`）：`zh` 为既有必查项（缺文件仍为输入错误，保持历史行为）；`en`、`ru` 存在即查。三语共用同一原则——**链接文字须等于目标文件 H1**（允许页码尾缀）。

4. **H1 比对忽略大小写**（`title_matches`）：原书目录的全大写排印（卷一 `INTRODUCTION`）与文件 H1 的标题式大小写（`Introduction`）视为同一标题。页码尾缀规则不变，仍要求尾缀是阿拉伯或罗马数字。

5. **`ru/SUMMARY.md` 改为俄文题**（用户裁定）：与我第 2 条规则一致；此项使 `ru/` 的题文首次一致。

6. **`summary-build` 并入 `check all` 与 `check repo`**：`CheckWhat::SummaryBuild` 映射为 `summary build --check`，门禁名 `summary-build`。至此手改 SUMMARY 会被 `check all`／CI 拦下——ADR-0163 的“禁手改”首次成为可机检判据。

7. **`lib.rs` 的只读约束表述修订**：原“检查器只读，不写入仓库”改为“`check` 族只读；写盘仅限显式的生成／装配入口（`summary build`（无 `--check`）、`errata render`、`witness extract`、`wm clean` 等），且均为原子写、只写各自声明的产物路径”。

## 可判性四件套（`rules/08-intent-first.md` §14）

| 件 | 内容 |
| -- | ---- |
| 机检谓词 | ① `thorndike summary build --check` 三语全 matched＝3；② `thorndike check summary` 0 error、`languages`＝`["zh","en","ru"]`、727 链接 727 校验；③ `thorndike check all` 与 `check repo` 0 error 0 warning 且含 `summary-build` 分项；④ 手改任一 SUMMARY 后 `check all` 必报 `E_SUMMARY_BUILD_DRIFT`（单测 `writes_and_then_check_matches` 覆盖）；⑤ `cargo test --locked` 全绿；⑥ fmt／clippy（`-D warnings -D unsafe_code`）通过。 |
| 预期命中数 | 新增 `summary` 模块 25 单测；`check summary` 由 1 语扩为 3 语（727 链接）；`check all`／`repo` 由 8／7 项扩为 9／8 项。 |
| 幂等证明 | `summary build` 两次运行字节一致（单测 `build_is_deterministic`）；`errata render --merge` 亦保持幂等。 |
| 一行回退 | `git revert <本 ADR 落地提交>`；三语 SUMMARY 回到 `57985ea` 版，删 `summary.rs`、`CheckWhat::SummaryBuild`、`check summary` 的三语扩面与大小写放宽。 |

## 后果

* **结构债清偿**：SUMMARY 首次有仓库内的受控生成器与门禁；`script/` 是否入库不再是阻塞项（生成器已在工具链内）。
* **发现并修正两处既有不一致**：`ru/` 题文不一致（235→0 之一部分）与 `en/` 235 处 H1 差异。二者此前均因 `check summary` 只查 `zh` 而长期潜伏。
* `en/SUMMARY.md` 链接文字不再带章号前缀（改为与 `en/` 文件 H1 相等），**页码尾缀保留**；附录仍保留原书编号（因附录 H1 本含编号）。这使 ADR-0161 的 1:1 复刻在 `en` 侧由“含原书编号”变为“等于文件标题”，属**判据口径变更**，理由是 H1 一致性是硬门、编号仍可从 `toc.json` 与页锚追溯。
* 大小写忽略属判据**放宽**；风险是真实的大小写差异（如专名大小写）不再报错，权衡后接受（专名差异由 `zh/` 六轴与术语轴另管）。
* 测试夹具（`tests/cli.rs` 最小仓）随 `check all` 增项而需补 `baseline/toc.json`；已补。

## 落点

* `thorndike-core/src/summary.rs`（新模块：`SummaryWhat`、`run`、`build`、`walk`、`label`、`strip_leading_number`、`ru_titles`、`targets`；25 单测）
* `thorndike-core/src/checks/summary.rs`（`check_one` 抽取、三语循环、`title_matches` 忽略大小写、根目录缺失改用 `Missing`）
* `thorndike-core/src/cli.rs`（`Command::Summary`、`CheckWhat::SummaryBuild`、`summary-build` 入门禁）
* `thorndike-core/src/lib.rs`（模块声明与只读约束表述修订）
* `thorndike-core/tests/cli.rs`（最小夹具补 `baseline/toc.json` 与根链接文字）
* `en/SUMMARY.md`、`ru/SUMMARY.md`（按新规则重生成；`zh/SUMMARY.md` 语义不变）

## 引用

* ADR-0161（SUMMARY 1:1 与行形态三分）、ADR-0163（节标题独立文件）、ADR-0165（未列索引与勘误附页入目录，其第 8 条为本 ADR 的起因）
* `rules/05/rust-engineering.md`（禁 `unsafe`、纯 Rust 工具链）；ADR-0102（全量 Python Rust 化）
* 用户 2026-12-29 裁定（Rust 化进工具链；en 对齐文件 H1；zh 保持现状；H1 比对忽略大小写）

## 补记（2026-12-30，全仓审计 C-03）

* **问题**：`toc.json` 的标题或路径含 CR/LF 时，`summary build` 会拆断/增加 SUMMARY 列表行；旧 `check summary` 因 `LINK_RE` 失配静默 `continue`，实测让 727 条链接降为 726/724 条而 `summary build`、`summary build --check`、`check summary`、`check repo` 全部 exit 0。
* **修订**：① 生成入口 `summary::validate_summary_toc` 拒绝 `toc.json` 任意字符串中的控制字符（报 `E_DATA`，exit 3，消息含具体字段路径），`esc`/`link_line` 同时做纵深清洗；② `summary build` 在首行后写入 `<!-- summary-links: N -->`（N＝生成器写入的链接行数）；③ `checks::summary::check_one` 读取该标记，与实解析链接数不等即 `E_SUMMARY_LINKS`（标记缺失仅 `W_SUMMARY_LINKS_MARKER_MISSING` 告警，兼容历史/外部夹具）；④ 补 `summary_links_marker_must_match_parsed_links`、`rejects_toc_strings_with_control_chars` 等回归单测。
* **兼容性**：三语 `SUMMARY.md` 已用 `summary build` 重生成（仅新增标记行）；GitBook 忽略 HTML 注释；负控实测：注入标题换行后 `summary build --check` exit 3 `E_DATA`，删一条链接后 `check summary` exit 1 `E_SUMMARY_LINKS`（`zh/SUMMARY.md` 345 vs 标记 346）。
* **回退**：`git revert` 本补记对应提交后重跑 `thorndike summary build` 即回旧格式；标记不参与 H1 比对与 GitBook 目录。
