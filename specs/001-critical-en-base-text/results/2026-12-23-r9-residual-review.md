# 2026-12-23 H3：sep-core 假绿与健壮性余项清点处置（对应审计 R9 余项）

* **任务**：001-H3（`sep-core` 假绿与健壮性余项清点处置）
* **日期**：2026-12-23
* **状态**：完成（实测 → 修补 4 项、登记不适用 1 项）
* **边界**：只改本仓 `sep-core/`（ADR-0134 独立副本；ADR-0141 允许的本地补丁范围）；未改 `C:\Users\ykla\Documents\SEP-CN`；未改 `thorndike-core/`、`en/`、`zh/`、`baseline/`；不作 `unsafe`、不新增 Python。

## 1 实测矩阵（修改前）

| 检查器 | 输入 | 结果 | 判定 |
| ------ | ---- | ---- | ---- |
| `sep check math-zh` | 无参数（默认 zh 单字母目录） | `files=0`、exit 0 | **假绿**（本书 `zh/` 用 `Volume_*` 卷目录，无单字母目录，扫描自然为空） |
| `sep check math-zh` | `does/not/exist.md` | `files=0`、exit 0 | **假绿**（显式缺输入也返回绿） |
| `sep check style` | 无参数 | exit 2（`E_INPUT` 中文乱码） | 已 fail-closed，但错误文本经 GBK 控制台显示为乱码源（`锘`／`鐢`），属终端编码而非逻辑 |
| `sep check style` | `does/not/exist.md` | `files=0`、exit 0 | **假绿** |
| `sep check pairs` | 无参数 | exit 2 | 已 fail-closed |
| `sep check pairs` | `nosuchdir` | `files=1`、`issues=[]`、exit 0 | **假绿**（把不存在的目录当 1 个文件通过） |
| `sep check pairs --all` | 本书 `zh/` | 退出 2（无单字母目录） | 空扫未 fail-closed 风险（`scanned=0` 时静默返回） |
| `sep check terms` | 无参数 | `ok`、0 hard／130 warn | 有效（本书 `zh` 术语库真实存在）；非假绿 |
| `sep check stages` | 无参数 | exit 1、4 失败（S1–S? 依赖 SEP-CN 任务链） | 有效 fail 但**不适用本书**，已登记 |
| `sep check catalog` | 无参数 | exit 1、G1 快照不存在 | 不适用本书（SEP-CN 目录快照链） |
| `sep progress` | 本书 | exit 0，但**写出 `zh/PROGRESS.md`** | **副作用且假绿**：缺少 `baseline/entries.json` 时静默按 0 计；且直接写 `zh/`（违反 001 R-05 中文冻结） |
| `sep journal replay` | 本书 | exit 0，`total=1`、`no-journal-evidence` | 有效 fail-soft（诊断器；输入缺失时 exit 2 已实现） |
| `sep stage` | 无参数 | exit 2（`E_NO_COMMAND`） | 已 fail-closed |
| `sep check catalog-network`、`sep check termbase-parity` 等 | 本书 | 已在 ADR-0141／BOOK-ADAPTATION §3 分级 | 不适用／待适配，无空跑绿表述 |

## 2 处置清单

| 编号 | 项 | 落点 | 处置 | 测试 |
| ---- | -- | ---- | ---- | ---- |
| R9-a | `math-zh` 显式缺输入／空目录假绿 | `sep-core/src/checks/math_zh.rs` `run` | 显式路径一个 `.md` 都收不到 → `EXIT_INPUT_MISSING`（`E_INPUT`）；`iter_targets` 增加 `is_file()` 判定，避免把不存在的 `.md` 算作目标 | `explicit_missing_input_fails_closed`（已通过） |
| R9-b | `pairs` 不存在路径假绿、`--all` 空扫 | `sep-core/src/checks/pairs.rs` `run` | 空参数 → `EXIT_INPUT_MISSING`；显式路径全不存在 → `EXIT_INPUT_MISSING`；`--all` 扫到单字母目录但零 `.md` → `EXIT_INPUT_MISSING` | `missing_inputs_fail_closed`（已通过） |
| R9-c | `style` 不存在路径假绿 | `sep-core/src/checks/style.rs` `run` | 无参数 → `EXIT_INPUT_MISSING`；可检文件集合为空 → `EXIT_INPUT_MISSING` | `missing_inputs_fail_closed`（已通过） |
| R9-d | `progress` 缺基线静默按 0、并写 `zh/` | `sep-core/src/progress.rs` `load_baseline`／`run` | 基线缺失或非对象 → `EXIT_DATA_ERROR`（`E_BASELINE`）；不再静默返回 0。写盘落点仍为 `zh/PROGRESS.md`（上游约定），本书**不得运行该命令**，已登记为不适用 | 既有 13 项 progress 测试全通过 |
| R9-e | `stages`／`catalog` 依赖 SEP-CN 语料 | — | 不适用本书，登记于 `BOOK-ADAPTATION.md` §3；不得作为本书门禁 | — |

## 3 命令与结果

| 命令 | 结果 |
| ---- | ---- |
| `cargo test --locked -p sep-core --lib math_zh` | 14 通过、1 忽略（含新增 fail-closed 测试） |
| `cargo test --locked -p sep-core --lib pairs` | 39 通过（含新增 fail-closed 测试） |
| `cargo test --locked -p sep-core --lib style` | 25 通过、1 忽略（含新增 fail-closed 测试） |
| `cargo test --locked -p sep-core --lib progress` | 13 通过（`load_baseline` 改 fail-closed 后无回归） |
| `sep check math-zh nofile.md`（release 重建后） | 断言 `ok=false`、`exit_code=2` |
| `sep check style nofile.md`／`no-dir` | 断言 `ok=false`、`exit_code=2` |
| `sep check pairs nosuch` | 断言 `ok=false`、`exit_code=2` |

## 4 遗留与后续

1. **`progress` 写 `zh/`**：本仓 `zh/` 冻结（001 R-05），且 `baseline/entries.json` 不存在；`sep progress` 在本书恒不适用。已在 `BOOK-ADAPTATION.md` §3 增列，H4 的门禁清单不包含该命令。
2. **编码显示**：`sep` 的中文错误消息在 Windows GBK 控制台显示为乱码（源文件为 UTF-8），属终端呈现问题，不影响 JSON 通道与退出码；不属本书质量债，登记备查。
3. **未修项**：`pairs` 的 `errata()` 与 `task_state()` 依赖 `tasks/` 结构与 `rules/naming.json`；本书 `tasks/` 存在但为 001 任务而非 SEP 任务，故 `--gate` 语义不适用，仍按“不适用”登记、不作门禁。
4. **不适用清单**：`sep check --all`／`--list-gates` 中依赖 `html/`、`yuanwen/`、`baseline/entries.json`、`baseline/catalog.json`、`tools/`、`specs/005` 的 28 门不适用于本书；本书门禁以 `thorndike check repo`／`all` 为准（`BOOK-ADAPTATION.md` §3、`specs/081`）。

## 5 结论

* 实测 5 处假绿／副作用，修补 4 处（math-zh、pairs、style、progress），新增 3 组 fail-closed 单测；`stages`／`catalog`／`progress` 依赖 SEP-CN 语料者登记“不适用”，无“空跑绿”表述残留。
* 修改均为本书本地补丁，可整批 `git revert`；不含 `unsafe`、不新增 Python、未改 SEP-CN。
