# 0183. ci.yml 移除 rust-cache 不受支持的 restore-keys 输入

状态：accepted | 日期：2027-01-01 | 依据：用户 2027-01-01“全部复核后批准” | 关系：落实 `rules/05/rust-engineering.md` R5.2（缓存恢复不得跨工具链）；修订 ADR-0173 决策 5 的工作流配置写法

## 背景

1. CI 运行（`53098382181` 等）出现 GitHub Actions 注解：`Unexpected input(s) 'restore-keys', valid inputs are ['prefix-key', ..., 'save-if', 'cache-provider', 'cache-bin', 'lookup-only', 'cmd-format']`。
2. 本仓钉住的 `Swatinem/rust-cache@d1527c8f67ef9af357290475d4af4b0fab8f12e0`（v2.9.3）的 `README.md` 与 `action.yml`／`src/config.ts` 均无 `restore-keys` 输入；该输入被 GitHub 忽略，实际未产生任何效果。
3. 该 action 的 `src/restore.ts` 自动以 `[config.restoreKey]` 作为恢复前缀；`config.ts` 中 `restoreKey = keyPrefix + OS/arch + rust 环境哈希`，`cacheKey` 再追加清单／锁文件哈希。因此同 `rustc -V` 前缀恢复语义由 action 内建保证，无需也不支持工作流另写 `restore-keys`。

## 方向声明

* 意图复述：消除 CI `rust-cache` 的无效输入告警，同时保持 R5.2 的“缓存恢复不跨工具链”语义与现有缓存键。
* 目标：删除 `ci.yml` 两处 `restore-keys` 块；同步 `rules/05/ci-workflows.md` 与 `CHANGELOG.md`；不清除既有缓存、不改 action 钉版。
* 非目标：不改 `key`／`save-if`／`prefix-key` 等有效输入；不改缓存键格式；不改 `rules/05/rust-engineering.md` R5.2 条文语义。
* 验收判据：`ci.yml` 无 `restore-keys`；CI 运行无 `Unexpected input(s)` 告警；`thorndike check toolchain`、`thorndike check repo`、CI 全绿。
* 作废条件：若删除后出现跨工具链缓存误命中，或恢复行为与预期不符，则回退本次提交并改用 action 支持的 `prefix-key`／`shared-key` 方案。

## 决策

1. `.github/workflows/ci.yml`：quality 与 windows-gnullvm 两处 `Swatinem/rust-cache` 删除 `restore-keys` 块，保留 `key` 与 `save-if`。
2. 文档：`rules/05/ci-workflows.md` 说明同工具链恢复前缀由 action 内建 `restoreKey` 提供；`CHANGELOG.md` 记一行；`rules/adr/README.md` 补索引。
3. 不改动缓存键：`key` 仍显式含 OS＋`rustc -V`＋`rust-toolchain.toml`／`Cargo.lock` 哈希，profile／target 段保留。

## 后果

* 正面：消除 GitHub Actions 注解噪声；配置与 action 实际能力一致；恢复语义有上游源码依据。
* 负面：后续若升级 `rust-cache` 并新增该输入，须重新评估；无。
* 回退：`git revert` 本次提交即可恢复原 YAML 块（功能上与原状态等价）。
