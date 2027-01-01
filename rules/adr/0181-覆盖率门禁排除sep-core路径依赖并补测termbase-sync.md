# 0181. thorndike-core 覆盖率门禁排除 sep-core 路径依赖并补齐 termbase_sync 测试

状态：accepted | 日期：2027-01-01 | 依据：用户 2027-01-01“全部批准继续” | 关系：承接 ADR-0177（术语人名跨项目双向同步）、ADR-0174（CI 治理）；specs/091

## 背景

1. ADR-0177 在 `d2ba786` 为 `thorndike-core` 增加同 workspace 的 path 依赖 `sep-core`，复用 TBX 解析、序列化、校验与渲染函数。
2. CI quality 与 clean-build 的 thorndike-core 覆盖率步骤原命令为 `cargo llvm-cov --locked --workspace --exclude sep-core --lcov --output-path target/llvm-cov/thorndike.info --fail-under-lines 90`。`--exclude sep-core` 只排除 `sep-core` 的测试目标；`sep-core` 作为 path 依赖仍以插桩方式编译，其测试不在该步运行，因此 `sep-core` 全部文件以 0% 计入报告，总行覆盖降至 14.01%，步骤恒红。
3. 忽略 `sep-core` 文件后，`thorndike-core` 自身行覆盖为 89.75%（23,412 行中 2,400 行未覆盖），低于 90% 阈值 0.25 个百分点；主因是新模块 `termbase_sync.rs` 仅 51.80%（666 行中 321 行未覆盖），其余低覆盖文件为既有欠账（`witness`／`wm`／`fb2` 等）。
4. 该失败自 `e04944b` 起在多个提交复现，与 v3.1.0～v3.2.1 参考副本同步无关；最后一次绿色 CI 为 `5c46277`（依赖引入前）。

## 方向声明

* 意图复述：修复 thorndike-core 覆盖率 CI 持续失败，恢复按 crate 的 ≥90% 门禁，不降低阈值。
* 目标：CI 两处 thorndike-core 覆盖率命令排除 sep-core path 依赖的 0% 误计；补齐 termbase_sync 单元测试使 thorndike-core 行覆盖回到 ≥90%；同步文档命令与 ADR。
* 非目标：不改 sep-core 的 ≥60% 阈值与统计步骤；不改参考副本；不改规则语义与 CI action 钉版；不新增依赖。
* 验收判据：见下节。
* 作废条件：若修复后 CI quality 作业仍失败，或 thorndike-core 行覆盖跌破 90%，或 sep-core 独立覆盖率步骤被破坏，则本决策作废并回退。

## 决策

1. 修复覆盖率命令语义：quality 与 clean-build 两处 thorndike-core 覆盖率命令保留 `--exclude sep-core`（不跑 `sep-core` 测试），并增加 `--ignore-filename-regex 'sep-core'`（报告排除 path 依赖文件），使 ≥90% 门禁只评估 `thorndike-core` 自身；阈值不变，`sep-core` 仍由其独立 ≥60% 步骤评估。
2. 不降低阈值，为 `termbase_sync.rs` 补齐单元测试：覆盖 `merge_plan` 全分支、`pull` dry-run／apply／冲突／校验失败／上游缺失、`push` dry-run／apply／清单刷新／校验失败、`status` 与 `check` 的清单漂移与上游缺失路径、清单格式错误与稀疏 JSON、`civil_from_days` 负日期边界。测试使用临时目录夹具构造最小 TBX 与模板，不依赖 SEP-CN 语料。
3. 同步文档命令：`rules/05/ci-workflows.md`（工作流清单表与门禁清单）、`thorndike-core/README.md`、`CONTRIBUTING.md`、`CHANGELOG.md`；规则语义、门禁矩阵与 action 钉版均不变。

## 验收判据

* `cargo llvm-cov --locked --workspace --exclude sep-core --ignore-filename-regex 'sep-core' --summary-only --fail-under-lines 90` 退出 0；`thorndike-core` 行覆盖 ≥90%（实测 91.09%，`termbase_sync.rs` 96.16%）。
* `cargo fmt --all -- --check`、`cargo clippy --all-targets --locked -- -D warnings -D unsafe_code`、`cargo test --locked` 通过；`thorndike --json check toolchain`／`check repo` 通过；CI 推送后 quality 作业转绿。

## 后果

* 正面：覆盖率门禁恢复按 crate 语义；新模块有回归测试保护；CI 恢复绿色。
* 负面：`termbase_sync.rs` 测试增加一组临时目录夹具与清理逻辑；`thorndike-core` 行覆盖缓冲仍较薄（约 1.09 个百分点），后续新增模块须同步补测。
* 回退：`git revert` 本次提交（含工作流、文档、测试与 ADR）。
