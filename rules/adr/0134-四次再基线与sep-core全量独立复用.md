# 0134. 四次再基线、sep-core 全量独立复用与工具链双核

状态：accepted | 日期：2026-12-20 | 用户裁定：2026-12-20 会话（Q1 选“独立 crate 原样复用”，并加“完全两份独立，完整迁移”；Q3 为“跳过”001；Q4 为先只读沙盘；Q2 见 ADR-0135）

## 背景

* 用户 2026-12-20 指令：把 SEP-CN 项目中可重现的部分全方位迁移到本书，作为 SEP-CN 的预备环境与翻译流程效果验证场；001 任务书及其在途产物不触碰；术语表、人名表完全复用（后续 I 组另计）；不计成本。
* SEP-CN 只读基线：复制时 HEAD `9c61660f9`（随后上游另增 `4ac0430e8`，仅加两件测试 `sep-core/tests/{e2_l3,e4_l5}.rs` 与 073 记录，未含本批，后续同步）。相对本仓三次基线 `46d855e93` 的规范面增量：11 文件，+173 −12。
* 本仓 `thorndike-core` 仅有 8 个基础检查器；`sep-core` 共 56,338 行（跟踪文件 161 件：src 144、tests 16、`Cargo.toml`、`README.md`、`SUPPLY-CHAIN.md`），提供六轴（`axis.rs`、`qchain.rs`、`checks/{cite,logic,grammar,measure,punct,prose,style,register}.rs`）、`termbase/` 20 文件全套与 50+ 检查模块。

## 决策

1. **sep-core 完全独立复用**：以 `git archive 9c61660f9 -- sep-core` 原样复制 161 个跟踪文件到 `sep-core/`；无任何指向 SEP-CN 目录的依赖、路径引用或符号链接。`rules/layout.json` 与 `rules/01` 根级表新增 `sep-core/` 条目；`thorndike check junk` 白名单随 layout 单源自更新。
2. **工作区与依赖**：根 `Cargo.toml` 的 `members = ["thorndike-core", "sep-core"]`；工作区依赖并集（新增 `pyipaddress-rs`、`base64`、`fancy-regex`、`flate2`、`tokio`、`rayon`、`serde`、`sha1`、`unicode-casefold`、`ureq`，`sha2` 统为 `0.10`、`roxmltree = 0.21.2`、`serde_json` 启用 `preserve_order`）；`Cargo.lock` 重新生成。根 `deny.toml` 同步上游 `skip` 例外（`windows-link =0.2.1`、`windows-sys =0.61.2`，tokio 传递依赖所致）。二进制保留原名：`thorndike`（本书检查）与 `sep`（移植内核）并存。
3. **工具链规则**：`rules/00-book-project.md` §6.1 改为双 crate 工具链（同 workspace、均禁 `unsafe`、同 JSON 信封与退出码）；§8.2 映射表新增 `sep-core`／剖面行并改 `sep-core` 原“不适用”行；§8.3 命令映射分两路（书籍门禁 `thorndike check`；移植命令 `sep ...`；依赖 `html/`、`yuanwen`、`entries.json`、`mulu`、`tools/` 等 SEP-CN 专有数据者读作不适用或待适配）；§8.4 规格索引行更新；§8.7 六轴工具由“待建”改为“已随 `sep-core/` 全量就位，适配与沙盘验证见 `specs/081`”；§9.1 基线历史增第四次。
4. **四次再基线（至 `9c61660f9`）**：按 `rules/00` §9.4 逐文件分类：
   * **直同步**（继承 ADR 的增补）：`rules/adr/0116-P11别名行判据改判.md`（2026-12-19 补遗节）、`rules/adr/0118-QT准术语层TBX-profile-v2.md`（2026-12-19 勘误注记）。
   * **保留本书覆盖**（上游差异属 SEP-CN 专有对象，不照搬）：`rules/05/ci-workflows.md`、`rules/05/site.md`、`rules/05/tools.md`、`rules/11-source-side.md`。
   * **上游新增 ADR（0127+ 不按原号继承）**：上游 0128（缺失本地条目链接按引用标题存否回退纯文字）不适用（本书无 `html/`／`yuanwen` 与 SEP 词条链接）；上游 0129（术语指纹算法与 profile 版本规则）经适配审查后以本书 ADR-0135 登记（承 SEP-CN ADR-0129）；上游 0130（站点身份契约与主题工具下沉）不适用（本书无站点）；上游 0127-B3.1 不继承。
   * `rules/adr/README.md` 增补上游 0128–0130 处置说明与本批 ADR 0134–0136 行。
5. **001 边界（用户“跳过”）**：不修改 `specs/001-critical-en-base-text/` 任何文件，不改 `en/`、`baseline/transcription/`、`baseline/sources.json`、`baseline/alt-sources.json`（001 在途产物区）。
6. **术语／人名库与流程复刻**：另见 ADR-0135（术语人名库快照与 termbase 引擎复刻）与 ADR-0136（流程规格复刻、技能迁移与 CI 门禁适配）。

## 验收判据

| 判据 | 结果落点 |
| ---- | ---- |
| `sep-core/` 161 文件与 SEP-CN `9c61660f9` 逐文件一致 | `specs/081-.../results/` 清单与 SHA |
| `cargo test --locked`、`cargo clippy --all-targets --locked -- -D warnings -D unsafe_code`、`cargo deny check` 全绿 | 命令输出摘要入 `specs/081/results/` |
| `thorndike check repo` 通过（含 `junk`、`doc-size`、`quotes`） | 同上 |
| `sep termbase check --kind terms\|persons --idempotent`、`sep termbase render --check`、`sep termbase check-md` 通过 | 同上（见 ADR-0135） |
| 只读沙盘报告出（不写译文、不推进任务状态） | `specs/081/results/sandbox-2026-12-20.md` |
| 修改 SEP-CN、改写 001 在途产物、编造 TBX 字段或虚构实测 | 作废条件（任一即作废重做） |

## 后果

* 本书具备 SEP-CN 全量 Rust 内核（独立副本）与完整术语／人名库，可作为 SEP-CN 翻译流程的预备与验证场；两份副本完全独立，可分别演进、回退与再同步。
* 代价：仓库体积与构建时间增加（首次 release 构建约 27.5 分钟）；维护面增两个 crates；SEP-CN 上游后续提交需按再基线／快照机制同步（当前已落后 `4ac0430e8` 两件测试）。
* `sep-core` 上游测试中依赖 SEP-CN 数据（`specs/073/results/*.tsv` 等）的用例在本书缺数据时可能不通过或需跳过，按 `specs/081` 沙盘报告登记，不改写测试判据。
* 回退：本批提交组可整批 `git revert`；回退后恢复单 crate 与空术语库（不建议）。

## 补记（2026-12-20 沙盘发现）

* **六轴数据表复用**：`sep audit` 的 logic／register／measure／punct 四轴在补入数据表前 fail-closed（缺 `tools/data/inspection-false-positives.json`）。自 SEP-CN `9c61660f9` 复制 `tools/data/` 8 件 JSON（inspection-false-positives、ja-loanwords、mathjax3-macros、punct-rules、register-lexicon、sep-macro-names、subject-fields、units；只含数据，无 Python）到本书 `tools/data/`；`rules/layout.json` 与 `rules/01` 新增 `tools` 根级条目（tracked）；`rules/00` §8.2 该行改为“`tools/data/*.json` 已复用；`tools/*.py` 不适用”。补入后六轴审计与 `sep qchain` 沙盘全过（见 `specs/081` results）。
* **sep-core 测试适配**：`cargo test --locked` 首次运行 48 项单元测试＋11 项集成测试失败，均为依赖 SEP-CN 内容语料（`baseline/entries.json`、`catalog.json`、`specs/073-residual-consolidation/results/*.tsv`、`tools/tests/fixtures/`、`tools/golden/`、`html/`、`yuanwen` 等）或 SEP-CN 目录布局的用例。按“完全原样复用、只做最小适配”处理：原样保留测试，仅在各函数前加 `#[ignore]`（59 项，清单见 `sep-core/BOOK-ADAPTATION.md`）；不删判据，不编造语料。本书测试结果：sep-core 1,174 通过／59 忽略；thorndike-core 104 通过。
* **沙盘不适用项**：`sep check layout` exit 1（本书 `layout.json` 缺 SEP 的 `index` 字段：L3 no_index 12 项、L2 `.git`）；`sep check stages` exit 1（SEP-CN 战役节点数据未携入，本书状态机以 `rules/00` §5 为准）。列 `specs/081` 后续待办。

## 关联

* ADR-0131（三次再基线）、ADR-0132（六轴工具路线）、ADR-0133（CI 治理）
* ADR-0135（术语人名库快照与 termbase 引擎复刻）、ADR-0136（流程规格复刻、技能迁移与 CI 门禁适配）
* `specs/081-sep-cn-full-reuse-and-flow-rehearsal/`
* SEP-CN 来源：`sep-core/`（commit `9c61660f9`，BSD-2-Clause，归属见 `NOTICE`）
