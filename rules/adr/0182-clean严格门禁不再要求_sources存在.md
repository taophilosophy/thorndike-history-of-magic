# 0182. sep clean 严格门禁不再要求本地忽略目录 _sources 存在

状态：accepted | 日期：2027-01-01 | 依据：用户 2027-01-01“全部批准继续” | 关系：修订 ADR-0173 决策 2 的 `PROTECTED_PATHS` 本书适配；修复 CI 新暴露红灯

## 背景

1. `thorndike-core` 覆盖率修复（ADR-0181）推送后，CI run `53096335960` 通过覆盖率步骤，但在后续 `Clean strict gate (ADR-0173; R6.4)` 报 `E_CLEAN`：“保护件缺失：_sources”。
2. `_sources/` 是本地扫描件与底本目录，按 `.gitignore` 与 `CONTRIBUTING.md` 不入库，CI 干净检出与任何新克隆都没有该目录；`rules/clean-policy.json` 的 `protected_paths` 将其列为必须存在的保护件，导致 `sep clean --check --strict` 在干净检出恒红。此前该步被覆盖率失败遮住，未暴露。
3. `_sources` 同时登记在 `protected_root_dirs` 与 `skip_dirs`：前者使 `is_protected_rel`／`delete` 继续拒绝删除其下任何路径，后者让 `clean` 扫描跳过该目录。因此“防止误删”不依赖 `protected_paths`。

## 方向声明

* 意图复述：修复 `sep clean --check --strict` 在无 `_sources` 的干净检出（含 CI）恒红，同时保留对本地 `_sources` 的防删保护。
* 目标：`_sources` 移出“必须存在”的 `protected_paths`；保留 `protected_root_dirs`／`skip_dirs` 的防删与跳过语义；补单测并同步策略元数据与文档。
* 非目标：不改变其余保护件（`en`／`zh`／`baseline`／`zh/SUMMARY.md`／`.specify`）的存在性检查；不删除或移动本地 `_sources`；不降低清理门禁强度。
* 验收判据：`sep clean --check --strict` 在 CI 干净检出（无 `_sources`）退出 0；本地 `_sources` 在场时仍不可被 `clean` 选中或删除；`cargo test --locked`、`cargo clippy --all-targets --locked -- -D warnings -D unsafe_code`、`thorndike --json check repo` 通过。
* 作废条件：若移除后 `_sources` 可被 `clean --go` 删除，或 CI clean strict gate 仍失败，则回退本次改动。

## 决策

1. `rules/clean-policy.json`：`protected_paths` 移除 `_sources`；`_sources` 保留在 `protected_root_dirs` 与 `skip_dirs`；`updated` 改 `2027-01-01`，`adr` 注记 ADR-0174／0182。
2. `sep-core/src/checks/clean.rs`：扩展 `protected_issues_detect_missing_summary` 测试，断言 `_sources` 缺失不影响保护件检查，同时 `zh/SUMMARY.md` 缺失仍报错。
3. 文档同步：`rules/05/ci-workflows.md` 与 `CHANGELOG.md` 记录口径；`sep-core/src/clean_policy.rs` 嵌入策略随重建更新。

## 后果

* 正面：`sep clean --check --strict` 在干净检出与 CI 可过；`_sources` 仍受根级删除保护；策略语义清晰区分“本地可选保护目录”和“必须存在保护件”。
* 负面：`protected_paths` 与 `protected_root_dirs` 的职责需在维护策略时区分；无。
* 回退：`git revert` 本次提交。
