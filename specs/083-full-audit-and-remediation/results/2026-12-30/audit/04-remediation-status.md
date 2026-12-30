# 整改状态对照（2026-12-30 审计 48 项 + X 组）

> 本册是审计结束后追加的状态对照，逐条回答“哪一项已修、在哪次提交、哪一项按用户裁定后置”。审计结论本身未改写；数字以 `../consolidated-metrics.json` 与两仓提交为准。

## 1 主仓（L／P／C／D 组）

| 条目 | 状态 | 落点／说明 |
| --- | --- | --- |
| L-01／L-02／L-03／L-04 | **已修（2026-12-30 追加）** | `RIGHTS.md` 重写为分法域（中／美／欧）＋逐卷美国状态表＋状态评估（`RIGHTS.md` §1；明细与方法存档 `../legal-assessment.md`，不设 A／B／C 或页数上限）；`ru/` 按所有者指示定为“仅内部校对、不进入站点发布产物、无许可”，`ru/README.md`／`RIGHTS.md` §5／`NOTICE` §4 三处一致；`NOTICE` 按登记实测重写（5 本 HathiTrust、卷 IV 本地未署名 ABBYY、IGNCA 仅对校、`sep-core` 161→164／74 差异／15 纯 `#[ignore]`）；`README` 与 `CITATION.cff` 写明许可分层；评估仅作存档、不设发布限制（10:54 已删除 A／B／C 边界与 CI 告警步骤） |
| P-01 | 已修 | `d8085db`：`links.yml` 增 PR 档（`--offline` 站内、硬阻断），定时／手动仍只报告 |
| P-02 | 已修 | `87d774b`：`rules/layout.json` 15 容器补 `index`／`index_exempt`、`rules/01` 补 2 行、CI 增 `sep check layout`；**20 红 → 0** |
| P-03 | 已修 | GitHub API：默认 token 权限 `read`、禁自动批准 PR 审查、`allowed_actions=selected`＋`sha_pinning_required` |
| P-04 | **部分（有意撤回）** | 曾给 `main` 规则集加 `required_status_checks`，实测**拦截直推**（`repository rule violations`），已撤；保留 `deletion`＋`non_fast_forward`（ADR-0172） |
| P-05 | 已修 | `format.yml` 注释明确“Rust 格式硬门在 ci.yml quality”，其 `continue-on-error` 不影响格式回归 |
| P-06 | 已修 | `5ce1f94`：`CONTRIBUTING.md` 增 Windows `core.longpaths` 说明 |
| C-01 | 已修 | `1a26895`：`sep check` 默认只读，`sep check terms --write` 才刷新；`rules/README`／`rules/06`／`SECURITY.md` 同步 |
| C-02 | 由并发会话处置 | `rounds compare` 判据改造（ADR-0169 与 `specs/088`），其工作树尚未提交，本会话未触碰 |
| C-03 | 已修 | `64722bf`／`bfe8726`：`toc.json` 控制字符拒绝＋`summary-links` 标记对账；负控 exit 3／exit 1 |
| C-04a/b/c/d | 由并发会话处置 | ADR-0171（勘误契约与工具同源）＋`errata.schema.json`／`errata.md` 工作树改动，未提交 |
| C-05／C-06 | 由并发会话处置 | `rounds.rs` 收集与契约四项失配，属其写域 |
| C-07 | 由并发会话处置 | `rounds` LCS 线性空间改造，属其写域 |
| C-08 | 由并发会话处置 | ADR-0170（FB2 前言路径）＋`ru-paragraphs.jsonl` 修正，未提交 |
| C-09 | 已修 | `a95f558`：`witness registry` 补登跳过 `excluded`；`vol4_1934_spread` 双登记清除；归档校验 47/47 |
| C-10 | 由并发会话处置 | `2026-12-30-d20-supersede-l1-reopen.md` 已产出，L1 重做未开始 |
| C-11 | 已修 | `209cab2`（http 日志告警）＋`1cb2385`（`qchain` 真实执行器名、`sync_guard` patch-id 判据与 `git rev-parse --git-path`）；`sep-core --lib` 1,195 passed |
| C-12 | 已修（口径说明） | `1cb2385`：`BOOK-ADAPTATION.md` 明确 `sep check quotes` 与 `thorndike check quotes` 非同一判定面 |
| C-13 | **部分** | `SECURITY.md:22` 已如实描述“无 `--out`、直接覆写两表、靠 `E_TB_HEADER` 剖面门”；`--dry-run`／`--out` 因 `cli.rs` 正被并发会话改写而未加，另批处理 |
| C-14 | 由并发会话处置 | `content.rs` unwrap 属其写域；`sep-core` 分区治理未启动 |
| C-15 | 已修 | `297cd95`：A5 卷 I p.12 脚注 `F. B. Jevons`→`E. B. Havell`（1200 dpi＋3 份 ABBYY 见证），试金石报告改判 |
| D-01／D-03／D-04 | 已修 | `5ce1f94`：`toc.json structure.rules` 三处文本修正、`max_path_len` 复算 186=186、补 `specs/008/013/058/spec.md` 并登记 |
| D-05 | 已修 | `5ce1f94`：AGENTS 三个数字改 10,032／4,934／164 |
| D-06 | 由并发会话处置 | `spec.md`／`tasks.md`／任务书的 ADR-0159 同步在其工作树中，未提交 |
| D-07 | 已修 | `87d774b`：ADR 状态机读规范＋ADR-0093 改判＋`tests/adr_index.rs`（169 篇一致） |
| D-08 | 已修 | `87d774b`：截断 JSON 改名 `.partial`（内容逐字保留）＋`tests/json_validity.rs` |
| D-09 | 信息项 | 无动作 |

## 2 站点（S 组）

| 条目 | 状态 | 落点／说明 |
| --- | --- | --- |
| S-01／S-02 | 已修 | 壳仓 `00249f7`（`site-metrics` 并入 quality、`inputs.ref` 白名单、`sync` 输出固定 SHA）、`b7a43d1`（主题升级＋预算）、`5a93c8c`（security.txt 与指针）；线上由停滞 `1f247d19` 恢复 |
| S-03 | 已修（内容侧余项保留） | 主题 `ff82d6c`／`87aa212`：侧栏 `dom_id` 唯一化（24 页/66 ARIA 断引→0）、MathJax `link-name` 50→0、`/summary/` target-size 983→0；余项为内容侧 `/mu-lu-s/` 4 处 target-size 与多 H1、`/qian-yan/` list，属内容仓（SEP-CN 只读） |
| S-04 | 已修 | 主题 `ff82d6c`：`sepctl audit/anchor` 百分号解码（86/86 假阳性清除） |
| S-05 | 已修（静态验证） | 主题 `25fc03a`：`pages.yml` 等 CI 成功、`release.yml` semver＋祖先＋CI 前置＋`v3` 单调、`deploy-pages` 固定 SHA；未真实发版验证 |
| S-06 | 已修 | 主题 `4c7fa13`：`tiny_http 0.12.2`（RUSTSEC-2026-0729/-0730 解除）、cargo Dependabot、CI `cargo deny` |
| S-07 | 已修（告警书面 dismiss） | 两站点仓 ruleset（deletion＋non_fast_forward）＋secret push protection；壳仓 4 条 CodeQL 逐条 dismiss 并写明缓解与回归条件，open=0 |
| S-08 | 已修 | 主题 `fa12175`／`16068c7`／`659273c`／`0579baa`／`8161a48`：favicon、build-info、`security.txt` 双落盘、fmt 门（gates 21 条）、三处未实现命令标注；`rust-toolchain.toml` 因 `root-dir` 白名单撤回 |
| S-09／S-10 | 信息项 | S-10 建议的 `/.well-known/security.txt` 已落地（根路径 200，`.well-known/` 因 Pages 不发布点目录 404，已双落盘并注明） |

## 3 X 组（交叉纠错）

7 条纠错均已随报告归档（`02-findings.md` §4）并在后续实现中体现：errata Schema 以 `jsonschema 4.26.0` 实测 **1/36**（非 23/36）；`rounds alto` 对官方 ALTO 4.4 XSD **valid**（真实问题是零坐标与 `String` 语义）；`spec.md` D-14 已有 ADR-0159 取代注；`sepctl audit/anchor` 38 条为 percent-decode 假阳性；A5 `Havell` 误作 `Jevons` 已改判；`rounds compare` 三类假共识由并发会话处置；`check all` 写盘以 `--write` 显式化。

## 4 复核口径

* 主仓动作后的门禁：净克隆 `cargo fmt --all -- --check`、`cargo test --locked`、`cargo clippy --all-targets -- -D warnings -D unsafe_code`、`check repo`、`sep check layout` 全 exit 0；GitHub CI 最新提交 `success`。
* 站点：主题 `build`（linux＋windows，含 fmt／root-dir）与 `Pages` `success`；壳仓 `quality`＋部署 `success`；线上 `build-info.json` 与 `security.txt` 实测通过。
* 未复验项：法律三项（后置）、并发会话写域（`errata`／`rounds`／`fb2`／`content`／L1）、`S-05` 的真实发版流程。
