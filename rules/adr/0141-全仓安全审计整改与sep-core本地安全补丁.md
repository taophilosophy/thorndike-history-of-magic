# 0141. 全仓安全审计整改与 sep-core 本地安全补丁

状态：accepted | 日期：2026-12-21 | 用户批准：2026-12-21（R1–R11 全部批准）

## 背景

2026-12-21 对全仓（两 Rust crate、CI 工作流、依赖与文档）做只读安全审计与质量审查：门禁曾因并行 D-13 换底本处于中间态；收敛到 8 底本＋49 对校本＝57 后，`fmt`、`clippy`、`test`、`doc`、`deny`、覆盖率（thorndike 93.73%／sep 73.56%）、`sep termbase` 六项、`check repo`／`all` 均通过。审计发现 `sep-core` 独立副本仍停在 SEP-CN `9c61660f9`，缺少上游安全提交 `bff50fc1d`／`ed748533a`；同时存在网络响应错误吞没、slug 路径穿越、删除/迁移越界、非原子写、假绿门禁与可触发 panic 等问题；仓库另有口径漂移、依赖清单失真、CodeQL 范围漏 `sep-core`、lychee 禁用 TLS 校验、安全策略表述不实等治理问题。

## 决策

1. **口径与文档收口（R1／R2）**：活跃文档统一 8＋49＝57；`DEPENDENCIES.md` 按实际锁定版本与两 crate 全量直接依赖重写；`SECURITY.md` 明确 `thorndike check` 只读而 `sep` 含写盘/网络命令；`rules/05/ci-workflows.md` 如实记录 markdownlint 44,063/120 基线与 CodeQL 固定矩阵；修复 `rules/00` 35/43 残留、`rules/adr/README.md` 0138 摘要、`thorndike-core/README.md` 与 ADR 行。
2. **CI 安全配置（R2）**：CodeQL `paths` 纳入 `sep-core`；lychee `insecure = false` 并收紧 `accept` 为 `200/429`；`format.yml` 的 `xargs` 增加 `--` 参数分隔；`rules/05/rust-engineering.md` R7 白名单与版本钉继续有效。
3. **thorndike-core 加固（R3）**：`stays_under` 改为 canonicalize 失败即拒绝；路径校验拒绝控制字符；对校与底本跨登记重复文件拒绝；`tei project` 改同目录 `create_new` 临时文件→fsync→读回→rename 原子写；真实仓库测试解除 11 行硬编码；`bin/thorndike.rs` 补 `#![forbid(unsafe_code)]`。
4. **SEP-CN 上游安全补丁回移（R6）**：把 `bff50fc1d`（任务 slug 白名单、`clear` 仓库根包含性校验、`is_file`）与 `ed748533a`（fmt）回移到 `sep-core/src/task.rs`，并保留上游测试；`BOOK-ADAPTATION.md` 记录。
5. **sep-core 本地安全补丁（R7／R8，另见 BOOK-ADAPTATION §4）**：
   * `http.rs`：响应体读取错误不再吞成空体；仅允许 `https`＋白名单主机/443；agent `https_only(true)`；落盘改原子写。
   * `fetch.rs`／`fetch/entry.rs`：slug 白名单（ASCII 字母数字、`-`、`_`，不以 `-` 开头）；`BaselineState::load`／`load_ctx` 对损坏 JSON fail-closed；统一原子写；写失败传播；`fetch catalog` 拒绝空体/空 items/非法 slug 覆盖；`select_slugs` 校验。
   * 新增 `atomic_file.rs` 共享原子写：`create_new` 随机/唯一临时名、fsync、读回校验、rename、失败清理、不跟随符号链接。
   * `checks/clean.rs`：跳过符号链接与反斜杠/控制字符文件名；`zh`、`.secrets`、`.env` 等保护路径在扫描与删除阶段强制排除；`delete()` canonicalize containment；git 子进程清理环境变量。
   * `journal_migrate.rs`：暂存目录先写全部新文件、成功后再替换/删除旧文件；slug、报告路径与 symlink 约束；解析错误 fail-closed。
   * `termbase`：`tbx::write_atomic` 使用共享原子写（不先删目标）；锁覆盖 load→变更→save 全事务，token 释放；flow／grade／prescreen／tbx_export／audit／analysis 写错误传播；不再忽略关键写盘错误。
6. **假绿、panic 与健壮性（R9 首批）**：修复 `qchain --gate` 传播子器 2/3 退出码；`baseline_audit` 缺输入/坏 JSON/哈希不符不再绿灯；`term_pool` 损坏池/缺 manifest fail-closed；`fidelity --gate` 空枚举/缺基线拒绝空通过；`en_lint` 依真实退出码判 status；`drift_scan` 部分失败不通过、线程上界；`merkle` 路径与 manifest 严格校验；`summary_sync` 去除不支持 lookaround 的 `.unwrap()` 并修正 `slug[..1]`；`en_source` 修复 UTF-8 边界切片；`campaign` 非对象账本拒绝；`catalog_network` indent 上限；`parser::tokenize` 去掉 O(n²) 伪造尾部小写串；`phase12` 的 `--no-write` 与 `--fetch` 互斥；`math` 缺输入/坏 JSON fail-closed。
   * 其余未适配方检查器在本书不构成有效门禁，仍按 BOOK-ADAPTATION §3 与 `specs/082` 专项跟踪；不得把 `sep check --all` 或未适配六轴 gate 的绿色当本书验收证据。
7. **底本与台账（R4／R5）**：D-13 换底本后的卷 I p.1–11 保留溯源核订记录，正文异文按 001 D 组逐条裁定（未核订前 `pages.jsonl` 仅记新底本哈希不声称文本已重转）；卷 VI 首批 12 页台账迁入/或按 ADR 记例外，禁止“已完成”不可机检并存。
8. **CI 供应链与发布证据（R10）**：本仓不新增 `package.json`／Node 清单（root layout 与无 Node 运行时约束）；`bunx markdownlint-cli2@0.24.2`、`cargo install cargo-deny@0.22.3`／`cargo-llvm-cov@0.9.4` 的运行时下载为已登记残余风险（版本钉＋`--locked`＋Dependabot＋每周 CI 复核；后续以固定 action／锁文件／校验和替换须另立 ADR 并更新白名单）。本仓当前无发布流水线；R3.4 的 SPDX 3.0.1 SBOM、provenance 与校验和流程作为发布前置缺口登记，首次发布前必须补齐并留证，不得以“尚未发布”豁免。
9. **长期质量债（R11）**：`specs/082-quality-debt-remediation/` 立项（Markdown 表格式 44k 债与 sep-core 重复逻辑／SEP-CN 路径假设），独立专项处理，不在安全整改中机械改写 `en/`／`zh/`。

## 后果

* `sep-core/` 不再与上游 `9c61660f9` 逐字一致；本地补丁已登记 `sep-core/BOOK-ADAPTATION.md` §4，后续上游再基线须逐项对照，能上游化则上游化，不能则保留本地补丁并复跑对应回归。
* 部分 SEP-CN 行为按更严格 fail-closed 变更（如缺 manifest/空目录不再绿灯），可能在无对应语料的旧夹具上表现为非 0；这是有意的安全语义，测试与适配按 ADR 记录。
* 发布前须完成 SBOM/provenance 流程，否则不得发布。
* 回退：本 ADR 关联改动可按批次 `git revert`；`sep-core` 上游补丁可独立回退到 `9c61660f9` 对应文件。

## 验证结果（2026-12-23，H4 复验；不改上列决策）

* **命令与结果**：`cargo fmt --all -- --check` exit 0；`cargo clippy --all-targets --locked -- -D warnings -D unsafe_code` exit 0（修前 9 项失败已修，见 CHANGELOG「Fixed」）；`cargo test --locked` 1,366 通过／0 失败／59 忽略；`RUSTDOCFLAGS="-D warnings" cargo doc --no-deps --locked` exit 0；`cargo deny check` 四类 ok。
* **覆盖率**：thorndike-core 行覆盖 90.63%（`--fail-under-lines 90` exit 0）；sep-core 73.54%（阈值 ≥60%）。
* **termbase 六项**：`sep termbase check --kind terms|persons --idempotent`、`render --kind terms|persons --check`、`check-md --kind terms|persons` 全部 exit 0。
* **仓库门禁**：`thorndike check repo` ok；`check all` ok（8 底本＋50 对校本＝58）；`en` 只读 markdownlint 9 文件 0 issue；默认面基线 44,068 issues／120 files（告警级）。
* **R9 余项（H3）**：`math-zh`／`style`／`pairs` 缺输入与 `--all` 空扫改 `EXIT_INPUT_MISSING`；`progress` 缺基线改 `EXIT_DATA_ERROR`；证据 `specs/001-critical-en-base-text/results/2026-12-23-r9-residual-review.md` 与 `2026-12-23-audit-gates.txt`。
* **边界**：`zh/` 未改；`_sources/`／`state/` 未入库；无 `unsafe`、无新增 Python；未改 SEP-CN。
