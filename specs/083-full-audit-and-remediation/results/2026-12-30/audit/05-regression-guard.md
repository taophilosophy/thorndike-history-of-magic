# 回归防线与常见误判（2026-12-30）

> 目的：把这一轮审计整改新增/依赖的门禁整理成“哪条不变量由谁守、本地怎么复跑、哪些是平台/工具误判”。改目录、改标题、改 ADR、改站点工作流之前先看这里，避免把已经修好的东西改回去，也避免把平台限制当成缺陷反复追。

## 1 不变量 → 门禁 → 本地复跑

| 不变量 | 门禁（CI 实拦） | 本地复跑 |
| --- | --- | --- |
| 目录结构唯一事实源为 `baseline/toc.json`，三语 SUMMARY 为生成物 | CI `cargo test`（`cli` 套件含 `summary build --check`）＋`check repo` 的 `summary-build` | `cargo run --locked -p thorndike-core --bin thorndike -- summary build --check` |
| `rules/layout.json` ≡ `rules/01` 目录表；入库容器有 `index`／`index_exempt`；`specs/` 子项准入 | CI quality 的 `sep --json check layout` | `cargo run --locked -p sep-core --bin sep -- check layout` |
| 每个 ADR 头部状态 ↔ `rules/adr/README.md` 索引一致、编号唯一、状态归一到三词 | CI `cargo test`（`tests/adr_index.rs`） | `cargo test --locked -p thorndike-core --test adr_index` |
| 全仓受跟踪 `.json` 均可解析（防截断/半写） | CI `cargo test`（`tests/json_validity.rs`） | `cargo test --locked -p thorndike-core --test json_validity` |
| SUMMARY 链接数 = 生成标记 `<!-- summary-links: N -->`（防换行注入削减链接） | `check repo` 的 `summary`（`E_SUMMARY_LINKS`） | `cargo run --locked -p thorndike-core --bin thorndike -- check summary` |
| `sep check` 不写仓库（只有 `--write` 刷新报告） | 代码默认值＋规则文本 | `cargo run --locked -p sep-core --bin sep -- check terms`（跑完 `git status` 应无变化） |
| 站点体积预算在**质量前置**就拦（不再只在 deploy 拦） | 壳仓 `quality.yml` 的 `site-metrics` 步骤 | 壳仓内 `cargo run --locked --manifest-path themes/zola-sep/tools/Cargo.toml -p sepctl -- site-metrics --public public --theme themes/zola-sep --budgets tests/site-budgets.toml` |
| 主题 Rust 格式 | 主题 `gates.toml` 第 21 条 `fmt`（linux＋windows＋canary） | `cargo fmt --manifest-path tools/Cargo.toml --all -- --check` |
| 演示站 `security.txt` 随产物发布 | 主题 `deploy-smoke.toml` 的 `/security.txt` 用例（`site build --check`） | `cargo run --locked --manifest-path tools/Cargo.toml -p sepctl -- site build --check` |
| 站点产物不含构建期数据（toc/sidebar/metrics） | 壳仓 deploy 的“产物清洁断言” | 同左，本地按 `deploy.yml` 的 `find public …` 复跑 |

## 2 平台与工具的“会误判”清单

1. **GitHub Pages 不发布点目录**：`/.well-known/security.txt` 会 404（同产物 `build-info.json` 200 已证）。需要 well-known 文件时，必须在**产物根**另落一份，`Canonical` 指可达路径。不要为了“符合 RFC 字面”反复改 `.well-known/`。
2. **ruleset 的 `required_status_checks` 会拦住直推 main**：本仓工作流是直推，不经过 PR；加上该规则后 `git push` 报 `repository rule violations`。主仓规则集因此只保留 `deletion`＋`non_fast_forward`（ADR-0172）。
3. **主题仓 `root-dir` 门拒绝新增根文件**：`rust-toolchain.toml`／`rustfmt.toml` 这类根文件不在白名单内，加入即红；要加须同时改 `CONTRIBUTING.md`「根目录纪律」与 `root_dir::WHITELIST_FILES`（工具仓）。工具链钉版由 CI 的 dtolnay action 提交承担。
4. **CodeQL 不识别 workflow 内的 shell 校验与 `if:` 开关**：`actions/cache-poisoning`／`untrusted-checkout` 会在缓解后仍然报。处置是书面 dismiss＋写清缓解与回归条件（`inputs.ref` 仅 40 位 SHA、非 push 路径整步跳过缓存、`contents: read`、无 secret、`persist-credentials: false`），不是继续改代码刷绿。
5. **`sep check quotes` 与 `thorndike check quotes` 不是同一判定面**：前者扫 SEP-CN 全语料（含 `rules/adr`、`.specify/skills`、TBX 生成表），后者只扫 `zh/` 正文；`sep check --all` 因此不会全绿，不构成书籍体例缺陷（C-12）。
6. **`sep check --all` 旧行为写报告**：已在 `--write` 显式化；若见 `specs/008／013／058` 的报告被改，先查是否有人显式加了 `--write`，不要当成默认行为。

## 3 并发写域的回归观察点

以下文件正被另一会话改写（截至 2026-12-30 未提交），其提交后须重跑对应门禁，勿把它们当成本轮成果：

| 文件/目录 | 涉及条目 | 提交后须复跑 |
| --- | --- | --- |
| `baseline/errata/errata.schema.json`、`baseline/errata/errata.md`、`errata.rs` | C-04、ADR-0171 | `thorndike errata check --shards`、`errata render --check`、`cargo test -p thorndike-core errata` |
| `thorndike-core/src/rounds.rs`、`contracts/rounds-jsonl.md`、`rounds-compare.jsonl` | C-02／C-05／C-06、ADR-0169 | `cargo test -p thorndike-core rounds`、`thorndike rounds check`、`rounds compare` 夹具 |
| `thorndike-core/src/fb2.rs`、`baseline/ru-paragraphs.jsonl` | C-08、ADR-0170 | `thorndike fb2 render --check`、`cargo test -p thorndike-core fb2` |
| `thorndike-core/src/content.rs`、L1 结果 | C-10／C-14 | `thorndike content check`、`cargo test -p thorndike-core content` |
| `specs/001` 四件套、`rules/adr/0170`／`0171` | D-06 等 | `cargo test -p thorndike-core --test adr_index`（其 ADR 行须随其一并提交） |

**触发条件**：对方提交后，`cargo test --locked` 与 `check repo` 必须重跑；若其 ADR 未带索引行、或 `errata.schema.json` 与 `errata.rs` 常量失配，新门禁会直接变红——这正是设计意图，不是门禁误报。

## 4 每次推送前的五条命令

```sh
cargo fmt --all -- --check
cargo test --locked
cargo clippy --all-targets --locked -- -D warnings -D unsafe_code
cargo run --locked --release -- check repo
cargo run --locked --release -p sep-core --bin sep -- check layout
```

站点仓另跑各自门禁：主题 `cargo fmt --manifest-path tools/Cargo.toml --all -- --check` 与 `sepctl site build --check`；壳仓 `sepctl site-metrics`（预算）与 `deploy-smoke`（由 `site build --check` 覆盖）。
