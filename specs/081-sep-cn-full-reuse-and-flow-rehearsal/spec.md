# 081 — SEP-CN 全量复用与翻译流程预备（迁移总案）

- 编号：`specs/081-sep-cn-full-reuse-and-flow-rehearsal`；立项与执行日期：2026-12-20
- 状态：**迁移主体完成；只读沙盘已出；翻译试金石另批**
- 用户裁定（2026-12-20 会话）：① 工具形态选“独立 crate 原样复用”，并加“完全两份独立，完整迁移”；② 术语表、人名表选“整本快照且保留剖面”，并加“后续要从本项目完全复刻相同流程”；③ 001 边界“跳过”；④ 验证“先只读沙盘，试金石另批”。
- SEP-CN 只读基线：`C:\Users\ykla\Documents\SEP-CN` commit `9c61660f9`（复制时 HEAD；随后上游另加 `4ac0430e8` 两件测试与 073 记录，未含本批）
- 本仓依据：ADR-0134、ADR-0135、ADR-0136

## 0 方向声明（`rules/08-intent-first.md` §1）

| 字段 | 内容 |
| ---- | ---- |
| 意图复述 | 把 SEP-CN 项目中可重现的规范、Rust 内核、术语／人名库、流程规格与技能全方位复用到本书，使本书成为 SEP-CN 的预备与翻译流程效果验证场；001 不触碰；术语表、人名表照快照完全复用，后续 I 组另计；不计成本。 |
| 目标 | ① `sep-core/` 完全独立 161 文件副本并接入 workspace（二 crate 工具链）；② 术语／人名库及附属件、渲染产物整本快照，`sep termbase` 全套流程在本项目可用；③ 六轴数据表 `tools/data/` 复用；④ 规范面四次再基线至 `9c61660f9`；⑤ 7 份流程规格核心文本复刻与 11 个技能迁入；⑥ CI／规则／布局同步；⑦ 只读沙盘报告。 |
| 非目标 | 不改 SEP-CN 任何文件；不改 `specs/001-critical-en-base-text/` 与 `en/`、`baseline/transcription/`、`baseline/sources.json`、`baseline/alt-sources.json`；不写中文译文、不推进任务状态；不启动翻译试金石；不引入 `unsafe` 与 Python 工具；不复刻 SEP-CN 的任务书、波次记录与 `results/`。 |
| 验收判据 | ① `sep termbase check --kind terms\|persons --idempotent`、`render --check` 两册、`check-md` 两册全绿且与上游渲染产物逐字节一致；② `cargo test --locked` 全绿（sep-core 48＋11 项依赖 SEP-CN 语料之测试标 `#[ignore]`，1,174 通过；thorndike-core 104 通过）；③ `cargo clippy --all-targets --locked -- -D warnings -D unsafe_code`、`cargo deny check` 通过；④ `thorndike check repo` 通过；⑤ 六轴 `sep audit {cite,logic,grammar,register,measure,punct}` 在 `zh/.../01_Introduction.md` 上 exit 0、`sep qchain` exit 0；⑥ 沙盘报告与证据落 `results/`；⑦ 001 与在途产物零改动。 |
| 作废条件 | 修改 SEP-CN；改写 001 目录或在途产物；编造 TBX 字段或测试数据；把 SEP-CN 的 48＋11 项测试的失败宣称为通过或删除判据；虚构沙盘／门禁结果；引入 `unsafe` 或 Python 工具；把复刻参照规格写成本书活任务。 |
| 约束与代价 | 仓库体积与构建时间增加（首次 release 构建约 27.5 分钟）；`sep` 与 `thorndike` 双内核并存，部分检查存在双判面（去重列后续）；上游 `9c61660f9` 之后已有 1 提交需后续同步；SEP-CN 依赖内容语料（entries/catalog/results/fixtures）的命令与测试在本项目不适用。 |
| 适用规范基线 | GB/T 1.1-2020（规则起草）、ISO/IEC/IEEE 26514／25010（工具质量）、ISO 5060:2024／17100:2015（翻译流程）、ISO 30042:2019（TBX-Core）；均已于 `rules/standards.json` 登记，无新增检索义务。 |

## 1 迁移矩阵

| 类别 | SEP-CN 来源 | 处置 | 本书落点 | 状态 |
| ---- | ---- | ---- | ---- | ---- |
| Rust 内核 | `sep-core/` 跟踪文件 161 件（src 144、tests 16、Cargo.toml、README.md、SUPPLY-CHAIN.md），56,338 行 | 完全独立副本；workspace 成员；依赖并集；59 项依赖 SEP-CN 语料的测试标 `#[ignore]`（原样保留） | `sep-core/`、`Cargo.toml`、`Cargo.lock`、`deny.toml`、`sep-core/BOOK-ADAPTATION.md` | 完成（build 绿、`cargo test` 绿） |
| 六轴数据表 | `tools/data/` 8 件 JSON（inspection-false-positives、ja-loanwords、mathjax3-macros、punct-rules、register-lexicon、sep-macro-names、subject-fields、units） | 原样复制（只含数据，无 Python） | `tools/data/` | 完成 |
| 术语库 | `baseline/termbase/terms.tbx`（10,030 条，7,773,755 B）、`terms.tpl.md`、`schema/terms.rng`、`audit.jsonl`、`tbx-profile.md` | 整本快照；保留 `sep-cn/term` 剖面与 `sortProfile v1` | `baseline/termbase/` | 完成，`sep termbase check --idempotent` 绿 |
| 人名库 | `baseline/termbase/persons.tbx`（4,935 条，5,356,086 B）、`persons.tpl.md`、`schema/persons.rng`、`tbx-person-profile.md`、`quotations.tbx` | 整本快照；保留 `sep-cn/person`、`sep-cn/quotation` 剖面 | `baseline/termbase/` | 完成，`sep termbase check --idempotent` 绿 |
| 登记册渲染产物 | `zh/shu-yu-biao.md`（10,177 行）、`zh/ren-ming-biao.md`（5,127 行） | 原样复制；`sep termbase render --check` 与 `check-md` 逐字节一致 | `zh/` | 完成 |
| termbase 引擎 | `sep-core/src/termbase/` 19 文件 10,555 行；`sep termbase` 25 子命令 | 随 `sep-core/` 全量复用；本书流程（含后续 I 组复刻）以 `sep termbase` 为准 | `sep-core/` | 完成 |
| 规范面 | `rules/` 自 `46d855e9` 至 `9c61660f9` 增量 11 文件 | 直同步 0116／0118 增补；05/ci-workflows、05/site、05/tools、11 保留本书覆盖；上游 0128／0130 不适用、0129 承为本书 ADR-0135 | `rules/`、ADR-0134／0135 | 完成（四次再基线） |
| 流程规格 | 005（spec＋plan）、030、039、063、069、070、073 的 `spec.md` | 保留 SEP-CN 原号；核心文本复刻并加“本书适配注”；直角引号改弯引号（030 四、069 一） | `specs/005-…` 等 7 目录 | 完成（参照文本） |
| 技能 | `.zcode/skills/` 11 个（10 个 speckit-*＋termonline-batch） | 复制到 `.specify/skills/`（入库；`.zcode/` 保持本地运行态） | `.specify/skills/` | 完成 |
| CI／门禁 | `ci.yml` termbase 步骤、覆盖率口径 | termbase 改 `sep` 六项（terms／persons × check --idempotent／render --check／check-md）；覆盖率分 crate（thorndike-core ≥90%、sep-core ≥60%） | `.github/workflows/ci.yml`、`rules/05/ci-workflows.md` | 已改（待真实 CI 观察） |
| 布局与规则 | layout／根级表／映射 | 新增 `sep-core`、`tools` 根级条目；rules/00 §6／§8／§9、rules/01 同步 | `rules/layout.json`、`rules/01`、`rules/00` | 完成 |
| **不适用（不携入）** | `html/`、`yuanwen/`、`baseline/entries.json`、`catalog.json`、`mulu`、`fetch`／`compare`／`assemble`／`campaign`／`sync`／`clean`／`golden` 夹具、站点、`tools/*.py`、SEP-CN 任务书与 `results/` | 按 `rules/00` §8.2／§8.3 读作不适用或待适配 | — | 已登记 |

## 2 流程复刻映射（本书视角）

| 翻译流程环节 | SEP-CN 原载体 | 本书承载（复用后） |
| ---- | ---- | ---- |
| 流程规则与状态机 | `rules/04`、`specs/005`、`063` | `rules/04`（继承）、`rules/00` §5（本书状态机）、复刻 005／063（参照） |
| 六轴判据与试金石 | `specs/060`、`checklists/q1–q6`、`trial.md` | `specs/060`（已复刻，2026-12-19 同步 T1；试金石另批） |
| 六轴工具 | `sep audit {cite,logic,grammar,measure,punct,register}`、`sep qchain`、`checks/*` | `sep-core/`＋`tools/data/`（沙盘通过） |
| 术语／人名流程 | `sep termbase` 全套、`tbx-profile.md`、`baseline/termbase/` | `sep termbase` 全套；库为 SEP-CN `9c61660f9` 快照；I 组后续另计 |
| 学术与格式检查 | `sep check {style,academic,pairs,prose,math-zh,terms,quotes,junk,doc-size,summary,taskfile,doc-shape}` | 同（沙盘通过；仓库级门禁仍由 `thorndike check repo` 承担） |
| 登记册机器源 | `sep-cn/term`、`sep-cn/person` 剖面；TBX 指纹／Merkle（承 ADR-0129） | 同（ADR-0135） |
| 工程与提交 | `rules/05/rust-engineering.md`、`rules/06`、`rules/08` | 继承 + 本书覆盖 |
| 规格模板 | `.specify/templates/`（本书中文版已有） | `.specify/templates/`；技能在 `.specify/skills/` |

## 3 只读沙盘结果（2026-12-20；原始 JSON 见 `results/sandbox/`）

| 检查／命令 | 对象 | 退出码 | 要点 |
| ---- | ---- | ---- | ---- |
| `sep termbase check --kind terms --idempotent` | 术语 TBX | 0 | entries 10030；header 相符；幂等 true |
| `sep termbase check --kind persons --idempotent` | 人名 TBX | 0 | entries 4935；header 相符；幂等 true |
| `sep termbase render --kind terms\|persons --check` | 两册 | 0 | `up_to_date: true` |
| `sep termbase check-md --kind terms\|persons` | 两册 | 0 | 与 TBX 一致 |
| `sep audit cite` | `zh/.../01_Introduction.md`（骨架） | 0 | items 0，problems 0 |
| `sep audit logic` | 同上 | 0 | 0 告警（补 `tools/data` 后） |
| `sep audit grammar` | 同上 | 0 | 0 |
| `sep audit register` | 同上 | 0 | 0 |
| `sep audit measure` | 同上 | 0 | 0 |
| `sep audit punct` | 同上 | 0 | 0 |
| `sep qchain` | 同上 | 0 | 六节点编排通过 |
| `sep check style`／`academic --docs`／`prose`／`math-zh`／`pairs`／`terms --docs` | 同上 | 0 | 均 0 issues（骨架无正文） |
| `sep check quotes`／`junk`／`doc-size`／`summary`／`taskfile`／`doc-shape` | 全仓 | 0 | 绿 |
| `sep check layout` | 全仓 | 1 | 本书 `layout.json` 无 SEP 的 `index` 字段：L3 no_index 12 项、L2 `.git`；属格式差异待适配 |
| `sep check stages` | 全仓 | 1 | SEP-CN 战役节点（005 等）缺；本书状态机以 `rules/00` §5 为准，不适用 |

> 沙盘仅只读；未写入 `zh/` 译文、未推进任何任务状态。`sep audit` 在补入 `tools/data/` 前有 4 轴 fail-closed（缺 `inspection-false-positives.json`），复用数据表后全过。

## 4 后续待办（不在本批）

1. **翻译试金石**：≥3 件，经用户另批；使用本项目 `en/` 转写与 060 判据；沙盘已证明工具链可运行。
2. **双内核去重与适配**：`sep check layout`（本书 layout schema 适配）、`stages`（不适用，改读本书状态机或禁用）、`sep` 与 `thorndike` 重叠检查（quotes／summary／junk／doc-size）的收口；`sep check --list-gates` 中 SEP 专有门禁的裁量。
3. **上游同步**：SEP-CN `4ac0430e8` 两件测试；后续 I 组术语增量快照；后续提交按 §9.4 再基线。
4. **CI 实测**：覆盖率分 crate 命令与 `sep termbase` 六项首次真实运行确认。
5. **旧 `thorndike termbase`** 清理（保留过渡代码，后续另批）。

## 5 证据清单

* `results/evidence-2026-12-20.md`（门禁命令、SHA、条数）
* `results/sandbox-2026-12-20.md` 与 `results/sandbox/*.json`
* `sep-core/BOOK-ADAPTATION.md`（59 项 `#[ignore]` 与适配记录）
* `rules/adr/0134`、`0135`、`0136`
* `rules/00-book-project.md` §6、§8、§9；`rules/01`；`rules/layout.json`；`.github/workflows/ci.yml`；`rules/05/ci-workflows.md`
* `specs/README.md`；`specs/{005,030,039,063,069,070,073}/spec.md`
