# thorndike-core

《A History of Magic and Experimental Science》原文转写与翻译项目的只读检查内核（二进制名 `thorndike`）。纯 Rust，无 Node.js / Python / Bun 运行时依赖，crate 级 `#![forbid(unsafe_code)]`。

## 结构

```text
thorndike-core/
  Cargo.toml           包与二进制声明（edition 2024，继承 workspace lints）
  src/lib.rs           库入口：导出检查模块、结果模型与 CLI 执行函数
  src/bin/thorndike.rs 薄入口：解析参数 → 执行 → 输出 → 退出码
  src/cli.rs           clap 命令枚举、检查分派与文本/JSON 渲染
  src/outcome.rs       结果模型：Finding / Outcome / AppError / JSON 信封
  src/termbase.rs      TBX 机器载体验证与两 Markdown 装配产物渲染
  src/tei.rs           TEI P5 校勘正本校验与 JSONL 投影（001-C0）
  src/errata.rs        全局勘误表校验与人读册渲染（001-I1，D-16／ADR-0145）
  src/content.rs       内容形态台账与 en/ 禁止形态校验（001-L1，D-19）
  src/fb2.rs           俄语 FB2 → GitBook Markdown 转换与 1:1 段落清单（001-J1，D-17／ADR-0146）
  src/rounds.rs        多轮独立直读记录校验、比较、Markdown 草稿导出与 ALTO 4.4 导出（001-B0，D-14／ADR-0143／ADR-0189）
  src/util.rs          文件遍历、SHA-256、罗马数字、引号与 JSON 辅助
  src/checks/          九项只读检查器
    sources.rs         底本与对校（alt）PDF SHA-256 / 字节数 / 登记完整性
    summary.rs         三语 SUMMARY 首行、链接与 H1 一致性（`zh` 必查、`en`／`ru` 存在即查，ADR-0167）
    quotes.rs          zh/ 禁止引号、直引号与配对
    doc_size.rs        规则 ≤300 行/30KB；一般文档 ≤1000 行/100KB
    junk.rs            根目录白名单（读 rules/layout.json 单源）
    pages.rs           en 页锚点与 zh 页码脚注配对（骨架态零告警）
    transcription.rs   页级台账、页锚点、脚注配对与版式台账
    toolchain.rs       工具链铁律：活体宿主＋.cargo／rust-toolchain／deny／工作流（ADR-0156）
  tests/cli.rs         二进制级集成测试（退出码/信封/真实仓库门禁）
  tests/tei_cli.rs     tei 子命令二进制级集成测试（001-C0）
```

## 命令

```text
thorndike [--json] [--root <DIR>] check <WHAT>
```

| `WHAT` | 作用 |
| ------ | ---- |
| `sources` | 核对 `baseline/sources.json`（8 底本）与 `baseline/alt-sources.json`（50 对校本，58 本口径，2026-12-22 起；见 `check all`）的 SHA-256、字节数、必填字段 |
| `summary` | 核对三语 `SUMMARY.md` 首行 `# Table of contents`、链接存在与目标 H1 一致（`zh` 必查、`en`／`ru` 存在即查；H1 比对忽略大小写，ADR-0167） |
| `quotes` | 检查 `zh/` 中禁止的引号、直引号、成对性（跳过围栏代码块） |
| `doc-size` | 单体文档体积预算（ADR 与参考方法论豁免） |
| `junk` | 根目录白名单（ADR-0023）＋ Git 索引卫生（无控制字符/反斜杠路径、禁 `.py`/`.pdf`、单文件 ≤10 MiB，存在 `.git` 时生效） |
| `pages` | 核对 `en/` 页锚点与 `zh/` 页码脚注；`zh/` 骨架态不产生待译告警 |
| `transcription` | 页级/版式台账、页锚点顺序、脚注配对、页边段落小标题与分栏/续接一致性 |
| `md-draft` | 核对已建逐轮 Markdown 投影与轮次记录一致（ADR-0191）：仅严格核对有 `md-draft/en/_rounds/<copy>/` 的副本；缺草稿 `E_MD_DRAFT_MISSING`、内容漂移 `E_MD_DRAFT_DRIFT`；无 `batch` 记录取草稿注释标签回填；试验副本／缺源显式警告跳过 |
| `toolchain` | 工具链铁律（ADR-0156）：活体宿主属 LLVM 原生宿主集；`.cargo/config.toml`／`rust-toolchain.toml`／`deny.toml`／`.github/workflows/*.yml` 无 MSVC／GNU 目标与工具、action 钉 SHA、默认 shell 为 pwsh；违例码 `E_TOOLCHAIN_*`／`E_ACTION_UNPINNED` |
| `summary-build` | 比对三语 `SUMMARY.md` 与 `baseline/toc.json` 生成结果（禁手改）；并复算 `structure.paths_count`／`section_files_count`（ADR-0167／0168；违例码 `E_SUMMARY_BUILD_DRIFT`／`E_TOC_STRUCTURE_MISSING`／`E_TOC_PATHS_COUNT`／`E_TOC_SECTION_FILES`） |
| `all` | 聚合全部检查项（13 项，含 8 底本与 50 对校本哈希，58 本口径；需本地 `_sources/`，缺失即 `E_SOURCE_MISSING`） |
| `repo` | 聚合除 `sources` 外的 12 项（CI 用，无需 PDF；`md-draft` 与 `fb2` 在缺源时显式跳过并告警） |

### `thorndike summary` 子命令（ADR-0167）

| 子命令 | 作用 |
| ------ | ---- |
| `summary build` | 由 `baseline/toc.json` 确定性生成三语 `SUMMARY.md`（原子写、幂等）；`--lang` 限单语（`en`／`zh`／`ru`） |
| `summary build --check` | 只读比对既有 SUMMARY 与生成结果，不写盘（即 `check summary-build` 门禁，并复算 `toc.json` 结构计数） |

```text
thorndike [--json] [--root <DIR>] termbase check
thorndike [--json] [--root <DIR>] termbase render
```

```text
thorndike [--json] [--root <DIR>] tei check <FILE>
thorndike [--json] [--root <DIR>] tei project <FILE> --out <JSONL>
```

| `tei` 子命令 | 作用 |
| ------------ | ---- |
| `check` | 校验 TEI P5 校勘正本（001-C0）：根与命名空间、`variantEncoding`、`listWit/witness`、`app` 必需属性（`xml:id`/`loc`/`type`）、`lem`/`rdg` 见证引用与不相交、`from`/`to` 页跨度、计数守恒与投影确定性；约定见 `specs/001-critical-en-base-text/contracts/tei-jsonl.md` |
| `project` | `variants.tei.xml → variants.jsonl` 机械投影（按 `(para_id, variant_id)` 排序；校验失败不写盘；同一 TEI 两次投影字节一致） |

```text
thorndike [--json] [--root <DIR>] errata check
thorndike [--json] [--root <DIR>] errata render [--out <FILE>] [--check]
thorndike [--json] [--root <DIR>] fb2 check <FILE>
thorndike [--json] [--root <DIR>] fb2 render [--check]
thorndike [--json] [--root <DIR>] rounds check [--require-r17] [--acceptance <JSON>] <PATHS>...
thorndike [--json] [--root <DIR>] rounds write --lane <LANE> --copy <COPY_ID> --in-file <JSON> --image <PNG> --session-id <ID> --model <MODEL> --created-at <ISO8601>
thorndike [--json] [--root <DIR>] rounds compare --out <JSONL> <PATHS>...
thorndike [--json] [--root <DIR>] rounds markdown --out <DIR> [--batch <LABEL>] [--check] <PATHS>...
thorndike [--json] [--root <DIR>] rounds alto --out <XML> [--validate] [--xsd <XSD>] <FILE>
thorndike [--json] [--root <DIR>] lane log append --lane <LANE> --copy <COPY_ID> --message <TEXT> --session-id <ID> --model <MODEL> --created-at <ISO8601>
thorndike [--json] [--root <DIR>] lane log check --lane <LANE>
thorndike [--json] [--root <DIR>] content check [--volume <1-8>]
```

| 子命令 | 作用 |
| ------ | ---- |
| `errata check` | 校验 `baseline/errata/errata.jsonl`（JSONL／JSON Schema 2020-12 契约）：字段、枚举、`id` 唯一、日期 ISO 8601、`default_text` 等于默认来源读法、原则映射（`note` 仅 `substantive`／`residual_error`；`direct_correct` 仅 `slip_*`；`record_only` 仅 `typesetting_only`／`other`；`unresolved` 与 `status` 成对） |
| `errata render` | 由机器源确定性生成人读 `baseline/errata/errata.md`（含原则、图例、汇总与明细）；`--check` 只校验不写盘，检出与生成物漂移（`E_ERRATA_OUT_DRIFT`） |
| `fb2 check` | 单文件 FB2 2.0 结构校验（根／书名／章节／`<p>` 计数可比对） |
| `fb2 render` | 依 `baseline/ru-sources.json` 渲染 `ru/`（镜像卷结构、独立 `ru/SUMMARY.md`），并核对源 `<p>` 与渲染段 1:1 守恒、脚注段数守恒；不守恒即 `E_FB2_DRIFT` |
| `rounds check` | 校验多轮直读记录字段、状态、BCP 47 标签与 `block`／`text` 一致性（001-B0）；088 增 R-17 元数据（`--require-r17` 强制缺项报 `E_ROUNDS_META`）、跨页续注 `E_ROUNDS_CONTINUATION` 与脚注切分 `E_ROUNDS_FN_SPLIT`；ADR-0192 增 `--acceptance <JSON>`：仅按清单内文件 SHA-256＋错误码把历史批次指定错误降级为 `W_*_ACCEPTED`（默认不放宽，哈希不符报 `E_ROUNDS_ACCEPTANCE_HASH`） |
| `rounds write` | 088 门 1／2：lane-scope 白名单＋R-17 五字段强制＋PNG 实测 `image_sha256`＋规范化 `output_sha256`＋原子写；落点 `_sources/ocr/<copy>/rounds/r<RR>_scan_<NNNN>.json`，不接受 `--out`；ADR-0186 写一次保护：同字节重放幂等不写（`written:false, unchanged:true`），异字节拒绝覆盖（`E_ROUNDS_OVERWRITE`，须递增 `round` 号） |
| `rounds compare` | 按页比较各轮并输出确定性 `rounds-compare.jsonl`（差异分类、共识、`needs_extra_round`） |
| `rounds markdown` | ADR-0153／ADR-0189：由逐轮记录机械投影 Markdown 草稿至 `<out>/<copy_id>/r<RR>/<scan:%04d>.md`（同字节不重写、幂等）；`--batch` 写注释标签（缺省取记录 `batch`）；`--check` 只读比对，缺失或漂移报 `E_ROUNDS_MD_DRIFT` |
| `rounds alto` | 由单轮记录导出 ALTO XML 4.4（`PHYSICAL_IMG_NR`／`PRINTED_IMG_NR`／`LANG`／`BASEDIRECTION`）；`--validate` 用内置官方 ALTO 4.4 XSD（`data/alto-4-4.xsd`）派生校验，失败 `E_ROUNDS_ALTO_INVALID` |
| `lane log append/check` | 088 T-5：lane 批次日志哈希链（`prev_sha256` → `entry_sha256`）追加与复算；落点由 lane 推导，违例 `E_LANE_LOG` |
| `content check` | 校验 `baseline/transcription/vol<N>/{layout,content,characters}.jsonl` 与 `en/assets/<卷>/manifest.json`：内容形态覆盖、类型模型、表格与 Markdown 守恒、码位合法性、资产哈希／裁切框、`en/` 禁止 HTML／TeX／PUA；契约见 `specs/001-critical-en-base-text/contracts/content-forms.md`，夹具根 `--root specs/001-critical-en-base-text/results/l1-trial/fixture-root` |

> 过渡说明（ADR-0135，2026-12-20）：本书术语／人名库已切换为 SEP-CN `sep-cn` 剖面快照，机器门禁与渲染改由 `sep-core` 的 `sep termbase` 承担（见 `../sep-core/README.md` 与 `../rules/00-book-project.md` §6.2）；`thorndike termbase` 仅保留旧 `thorndike/term` 剖面的过渡实现与单测，不再入本书门禁。

| `termbase` 子命令 | 作用 |
| ----------------- | ---- |
| `check` | 验 `baseline/termbase/terms.tbx`、`persons.tbx` 的必填字段／状态／唯一性，并验 `zh/shu-yu-biao.md`、`zh/ren-ming-biao.md` 与 TBX 渲染产物一致（`E_TB_MD_DRIFT`） |
| `render` | 由两 TBX 重渲染两份 Markdown 登记册（装配产物；禁手改） |

### 退出码与信封

| 退出码 | 含义 |
| ------ | ---- |
| 0 | 全部判据通过（可有告警） |
| 1 | 判据违例（存在 error 级发现） |
| 2 | 必要输入缺失（`E_INPUT` / `AppError::Missing`；文件不存在或必需目录缺失） |
| 3 | 输入数据无效或实现错误（`E_DATA` / `AppError::Data`：非 UTF-8、JSON 解析失败、CLI 用法错误等） |

> CLI 参数解析失败（未知子命令、缺参数等）按 `E_DATA` 退出码 3；`--json` 时同样输出合法 JSON 信封（帮助与版本仍退出 0）。

`--json` 输出：

```json
{
  "tool": "thorndike",
  "ok": true,
  "exit_code": 0,
  "failure": null,
  "warnings": [],
  "errors": [],
  "data": {}
}
```

`failure` 在输入缺失/数据错误时为 `{"code": "E_INPUT"|"E_DATA", "message": "…"}`；错误信封的 `data` 为 `{}`。

## 版式台账（`layout.jsonl`）判据

`baseline/transcription/<volume>/layout.jsonl` 逐页描述页面结构，字段与示例见 `baseline/README.md`。`check transcription` 强制校验：

1. 每条记录的 `volume/scan_page/printed_page` 与 `pages.jsonl` 一一对应，无孤儿、无缺失、无重复。
2. `running_head` 为 `null` 或含至少一段非空 `left/center/right`（可缺省为空串），且至少一段包含印刷页标签（两段式页眉可记 `left` 空、`center` 题名、`right` 页码，或相应缺省）。
3. `margin_headings`（页边段落小标题，side-head，非注释）：`side ∈ {left,right}`；`printed_lines` 按行末连字符还原后必须等于 `text`；`paragraph_anchor` 必须出现在对应页 `en/` 正文中；原书脚注仍在 `footnote_columns`／`footnotes`。
4. 每页 `en/` 正文中以 `**…**` 开头的段落式小标题集合必须与 `layout.jsonl` 的 `margin_headings` 完全一致。
5. 每页脚注：单栏须 `["full"]`；双栏仅允许 `left`/`right`（可跨栏 `["left","right"]`）；键须符合 `fn<页>-<序号>` 且页号与印刷页一致（除非显式 `continued_from_previous_page`）。
6. 页内 `en/` 脚注引用集合 = 版式记录中非续接条目的键集合；引用键页号前缀须与当前页号一致。
7. 跨页续接必须成对：前页 `continues_on_next_page` ↔ 后页 `continued_from_previous_page`。
8. 各卷 `pages.jsonl` 印刷页集合与 `en/` 页锚点全集一致；台账 `source_sha256` 与 `baseline/sources.json` 登记哈希一致。

## 开发与门禁

```sh
cargo fmt --all -- --check
cargo clippy --all-targets --locked -- -D warnings -D unsafe_code
cargo test --locked
RUSTDOCFLAGS="-D warnings" cargo doc --no-deps --locked
cargo deny check
cargo llvm-cov --locked --workspace --exclude sep-core --ignore-filename-regex 'sep-core' --lcov --output-path target/llvm-cov/thorndike.info --fail-under-lines 90
cargo llvm-cov --locked -p sep-core --lcov --output-path target/llvm-cov/sep.info --fail-under-lines 60
./target/release/sep --json termbase check --kind terms --idempotent
./target/release/sep --json termbase check --kind persons --idempotent
./target/release/sep --json termbase render --kind terms|persons --check
./target/release/sep --json termbase check-md --kind terms|persons
./target/release/thorndike --json check toolchain
cargo run --locked --release -- check repo
cargo run --locked --release -- tei check <TEI>      # 001-C0；project 见上
```

CI（`.github/workflows/ci.yml`，默认 shell pwsh）执行上述标准命令的 CI 可执行子集，另跑 `sep termbase` 六项、分 crate 覆盖率阈值（thorndike-core ≥90%／sep-core ≥60%）与 markdownlint 三条硬门；thorndike-core 行覆盖率 **91.38%**（14,340/15,693；2026-12-27 本地 gnullvm＋llvm-mingw 实测，`--fail-under-lines 90` 通过；sep-core 73.52%＝47,736/64,926），数值以 CI 日志为准。本地 `check all` 额外校验 `_sources/` 的 8 底本＋50 对校本（58 本口径）哈希。Dependabot 每周检查 Cargo 与 GitHub Actions 升级。依赖与替代方案见根目录 `DEPENDENCIES.md`；工具链为 LLVM 原生（`x86_64-pc-windows-gnullvm` 宿主＋llvm-mingw 的 clang／lld／llvm-ar，Linux 链接驱动 clang／默认 lld；铁律见 `rules/05/rust-engineering.md` §11）。

## 只读约束

`thorndike check *` 与 `thorndike tei check` 只读仓库，不修改任何文件；写入只发生在进程标准输出或显式输出目标。`tei project --out <FILE>` 与过渡期的 `thorndike termbase render` 会写指定文件（采用同目录临时文件、`create_new`、读回校验与原子替换；校验失败不写盘）。`state/`、`script/`、`target/`、`_sources/` 不入库。
