# 复核与接手收口（2026-12-18）

* 范围：2026-12-17 复核确认的 A-01–A-13 全部批准项的落地复核、跨会话接手的二次再基线与工程加固。
* 基线：本仓 HEAD `5bc5403`（2026-12-18）；SEP-CN 规则基线 `a1c9a40ac65a0fd3d07a2ecd478a4166c179ea7b`（本仓 `rules/` 继承文件）。
* 纪律：SEP-CN 只读；所有改动经本地全门禁与 GitHub CI 双验；不伪造六轴或试金石结果。

## 1. 本轮修复与新增

| 项 | 处置 | 证据 |
| ---- | ---- | ---- |
| 规则二次再基线 | 9 个继承文件同步至 SEP-CN `a1c9a40ac`；`pipeline.json` 的 T1 值仅作继承参照；`ADR-0126` 的 A3.4 补记、`ADR-0098` 的 superseded 状态、`ADR-0079` 的 T1 补记均已同步；`rules/adr/README` 补 0123–0129 | `rules/adr/0128-二次再基线与CI真实化.md` |
| CI 真实化 | 修复 YAML step name 的引号（此前三次 push 均 0 job）；coverage 输出改 `target/llvm-cov/lcov.info`，不再污染根目录触发 `E_JUNK`；增 `termbase check`；Bun 固定 1.4.5；缓存用 peeled commit、仅 main 保存；checkout 关闭凭据持久化；明确超时 | `.github/workflows/ci.yml`；GitHub run `50155052239` 成功 |
| TBX 解析 | 行式解析器换为 `roxmltree`（命名空间感知、实体安全）；校验 header/profile/id/key/status/date/字段/人名附加字段/header 计数；`render` 先验后写、原子替换、拒绝符号链接、确定性排序 | `ADR-0129`；`thorndike-core/src/termbase.rs`；`baseline/termbase/tbx-profile.md` |
| 底本与对校本 | `check sources` 校验 8＋35＝43 数量、路径边界、重复、alt 字段类型；输出 `total=43` 与 `pdf_pages_verified:false`；`pages_checked` 更名为 `page_count_verified`，实际页数由 2026-12-16 外部审计另核 | `baseline/README.md`；`baseline/alt-sources.json` |
| 检查器加固 | junk 严格 POSIX 路径/重复/大小写/tracked 存在性；summary 限 `zh/` 路径与根 README；quotes 围栏代码块；transcription 缺卷台账与溢出；collect_files 跳过符号链接；聚合保留 Missing/Data 退出码 2/3 | 各 `thorndike-core/src/checks/*.rs`、`tests/cli.rs` |
| 文档状态 | 000/001/060 的版次、测试数、覆盖率和过期待裁项对齐；README 删除“翻译进行中”矛盾；新增 `journal/README.md` 与 `tbx-profile.md` | 各 `specs/...`、`README.md` |

## 2. 门禁实测（2026-12-18 定稿）

| 门禁 | 结果 |
| ---- | ---- |
| `cargo fmt --all -- --check` | 0 |
| `cargo clippy --all-targets --locked -- -D warnings -D unsafe_code` | 0 |
| `cargo test --locked` | 102 单元 + 6 CLI 集成，全过 |
| `RUSTDOCFLAGS=-D warnings cargo doc --no-deps --locked` | 0 |
| `cargo deny check` | advisories/bans/licenses/sources 全 ok |
| `cargo llvm-cov --locked --workspace --summary-only --fail-under-lines 90` | 行覆盖率 93.17%，阈值通过 |
| `thorndike check repo` | ok |
| `thorndike check all` | ok（8 底本＋35 对校本，合计 43） |
| `thorndike termbase check` | ok（0 词条，两 MD 与 TBX 渲染一致） |
| `markdownlint-cli2`（en 只读） | 9 文件 0 issue |
| `markdownlint-cli2`（默认面） | 712 issues／102 files（告警级基线；含 `specs/060` 与历史继承债，见 §3） |
| GitHub CI | run `50155052239`（`5bc5403`）success：quality job 全步骤通过，dependency-review 因 push 事件跳过 |

## 3. 剩余事项（不阻断当前阶段）

1. **markdownlint 默认面 712／102**：CI 为告警级，未升硬门；其中主要是继承规则与 ADR 的 MD060／MD004 债务，另有 `specs/060` 新文档表格式。若要升硬门，建议先制定分批清理与计数棘轮（另立 ADR），不得对 `en/` 运行 `--fix`。
2. **PDF 页树未入机检**：`check sources` 只校验 `pdf_pages` 字段；实际页数由 2026-12-16 外部审计（PyMuPDF/pypdf）核对。若要求全自动复算，需引入纯 Rust PDF 页树解析（新增依赖并走供应链审查）。
3. **六轴工具未实现**：`specs/060` 判据表与试金石制度已复刻，但 Rust 六器未落地；T1／试金石仍待翻译恢复后按 `trial.md` §5 执行。
4. **A4 全量副本登记**：43 本“有效口径”成立；`results/copy-registry.json`（43 行，`copy_id`／哈希各唯一 43，分卷 7／8／4／4／4／6／6／4）已于 2026-12-18 补遗生成并经 `check sources` 对账；PDF 页树机器复核仍未实现（见上条）。
5. **文档历史数值**：`specs/000/execution-log` 的 §6 与 2026-12-17 复核报告保留旧时点数字，已在 §8 与结果表追加更正；不把历史值当现状。
6. **`journal` 路径规则**：本书采用 `journal/vol<NN>/<章>.ndjson`（`journal/README.md`）；继承 `rules/01` 的 SEP 词条式 `journal/<letter>/<slug>.ndjson` 属 SEP-CN 专用，按 `00-book-project.md` §8 视为不适用，后续如需统一可立 ADR。

## 4. 结论

2026-12-17 复核确认的硬失败（CI YAML 0 job、coverage 根目录污染、`.workbuddy` 白名单、规则旧快照与 TBX 语义冲突）已全部闭环；主门禁与 GitHub CI 均为绿。剩余项均为“翻译恢复后再执行”或“需要另立 ADR 的债务清理”，不构成当前原文转写阶段的阻断。
