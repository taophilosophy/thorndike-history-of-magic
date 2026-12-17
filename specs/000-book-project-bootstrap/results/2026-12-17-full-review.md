# 全书工程复核（2026-12-17）：SEP-CN 软件工程、规则与翻译流程适配

* 范围：本仓 `thorndike-core` 工具链、继承 `rules/`、`specs/`、翻译／转写流程、`baseline/`、CI、根目录治理。
* 方法：只读核对 + 实跑门禁；SEP-CN 目录只读；未修改 SEP-CN 任何文件。
* 相关决定：`rules/adr/0127-规则再基线与本书适配.md`；六轴复刻记录 `specs/060-six-axis-quality-gates/results/2026-12-17-replication-record.md`。

## 1 复核发现（摘要）

| 编号 | 发现 | 处置（ADR-0127） |
| ---- | ---- | ---- |
| F-01 | `.workbuddy` 未在 `junk.rs` 白名单与 `.gitignore`，`check repo`／`cargo test`／覆盖率皆红 | 已修：`junk` 改读 `rules/layout.json` 单一源；`.gitignore` 增运行态例外；测试与覆盖率复绿 |
| F-02 | 继承 `rules/` 为 SEP-CN 旧快照，缺 ADR-0126，与 SEP-CN HEAD 差异 17 文件 | 已修：首轮再基线至 `86517e62b...`（ADR-0127）；2026-12-18 二次再基线至 `a1c9a40ac...`（ADR-0128） |
| F-03 | `00-book-project` 与继承规则在登记册（TBX／Markdown）、目录与工具命令上冲突，缺适配表 | 已修：`00-book-project.md` §8 适配豁免表；采 TBX-Core 单一机器源 |
| F-04 | `rules/layout.json` 为 SEP-CN 版且缺 `thorndike-core` | 已修：本书版 layout（41 条）；`junk` 单源读取 |
| F-05 | 工具链覆盖缺口（六轴、术语、体例等未实现） | 已列 `specs/060.../tasks.md` T-10–T-27 与优先级；翻译恢复前按任务实施 |
| F-06 | CI 缺少 markdownlint 门；`rules/05/ci-workflows.md` 仍为 SEP-CN 表 | 已修：CI 增 markdownlint 两步；`05/ci-workflows.md` 重写为本书版；`.markdownlint-cli2.jsonc` 本书化 |
| F-07 | `pipeline.json`／`naming.json`／`axioms.json`／`standards.json` 为继承表 | 已标 `book_project_note` 继承参照；状态机以 `00-book-project` §5.2 为准 |
| F-08 | `tasks/` 无协议、无常驻记录 | 已建 `tasks/README.md` 与 `tasks/vol01/01_Introduction.json` |
| F-09 | 卷 III–V 版次矛盾；35 对校本未入库登记 | 已修 `sources.json`（据 `_sources/audit/baseline_verification-2026-12-16.md`）；建 `alt-sources.json`；`check sources` 覆盖 43 本口径 |
| F-10 | 断链：AGENTS 的 `specs/070`、`full-review` 旧引用、`rules/README` 失效 spec 引用 | 已修：AGENTS、specs/000 引用改指现存文件；rules/README 加本题适配注 |
| F-11 | `rules/05/tools.md` 等仍列 SEP-CN 工具 | 已由 `00-book-project` §8.3 命令映射与豁免覆盖，不再逐条编译 |
| F-12 | 本地 `script/contact.py`、`render_pages.py` 为 Python 草稿 | 保留 Tier D，不入库不入 CI；未来升为工具须 Rust 化 |

## 2 门禁实测（2026-12-17 修订后）

| 命令 | 结果 |
| ---- | ---- |
| `cargo fmt --all -- --check` | 0 |
| `cargo clippy --all-targets --locked -- -D warnings -D unsafe_code` | 0 |
| `cargo test --locked` | 0（102 单元 + 6 CLI 集成，全过；2026-12-18 定稿复测） |
| `cargo doc --no-deps --locked` | 0 |
| `cargo deny check` | 0 |
| `thorndike check repo` | 0（仅 `E_JUNK` 修复后 ok） |
| `thorndike check all` | 0（含 8 底本、35 对校本、大小、页锚与台账） |
| `thorndike termbase check` | 0（0 词条，两 MD 与 TBX 渲染一致） |
| `cargo llvm-cov` | 行覆盖 93.17%（≥90% 通过；CI 阈值同，2026-12-18 定稿复测） |
| `markdownlint-cli2`（en 只读） | 0 issue（9 文件；修复 01_Introduction 的 MD012 重复空行后）；默认规则面全仓只读为 712 issues／102 files（2026-12-18 基线；含 `specs/060`、TBX 登记册与历史规则债），CI 定为告警级；本地经 `bun run …markdownlint-cli2-bin.mjs` 实跑（`bunx` 包装损坏） |

## 3 版次核验与底本

据 `_sources/audit/baseline_verification-2026-12-16.md`：卷 I–II 为 1929 Macmillan 订正第二印；卷 III–IV 为 1934 初版的 1960 第三印扫描；卷 V 为 1941 初版的 1959 第三印扫描（文字裁定仍以初版初印为准，`specs/001` D-03）；卷 VI–VIII 为初版初印（1941/1958/1958）。`baseline/sources.json` 已据此修正 `edition` 与 `edition_verified` 注记。

## 4 待续事项（非本轮阻断）

1. `markdownlint` 默认面仍为告警级，基线 712／102；清理到可接受水平后再考虑升硬门（另立 ADR）。
2. 六轴工具 Rust 实现（`specs/060.../tasks.md` T-10–T-19）与 `baseline` 词表／样章／逻辑金样本建立（T-22–T-24）。
3. 翻译恢复后：试金石名单按 `specs/060.../trial.md` 规程选定并获用户裁定。
4. `rules/05/tools.md` 与 `rules/05/ci-workflows.md` 等文本中历史 SEP-CN 引用按 `00-book-project.md` §8 阅读；如需逐条清理另立 ADR。
5. 2026-12-18 二次复核：CI YAML 曾无效（三次 0 job）、coverage 落根目录触发 `E_JUNK`，已于 ADR-0128 修复；CI 实际运行待提交推送后观察。
