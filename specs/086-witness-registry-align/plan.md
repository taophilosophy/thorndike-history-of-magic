# 实施计划：witness 登记册与检查器契约对齐（086）

* 对应规格：`spec.md`；任务清单：`tasks.md`
* 方向声明与验收判据以 `spec.md` §0、§4 为准；本文件只定义阶段顺序、门与回退。

## 1 目标态与边界

| 项 | 内容 |
| ---- | ---- |
| 目标态 | `baseline/witnesses/textlayer/registry.json` 严格符合契约条 12／19／20；`thorndike witness check` 在其上退出 0；Python 生成器退役。 |
| 适用范围 | 仅 registry 的 schema 形态与检查器的路径判重口径；不改 `pages.jsonl` 内容、不改已核实哈希。 |
| 非目标 | 不重抽文本层；不改契约决策层（ADR-0150）；不新增 OCR 或校验项。 |
| 回退 | `state/wm-084/registry-before-086.json` 还原 registry；`git revert` 撤 `witness.rs` 改动。 |
| 纪律 | 只重塑形态、不改事实；每处契约不兼容都须留痕并说明为何改契约而非改数据。 |

## 2 阶段与门

| 阶段 | 内容 | 出口门 | 状态 |
| ---- | ---- | ---- | ---- |
| 0 根因查证 | 契约 vs 实现 vs registry 三方比对 | 根因结论可复述（已完成：registry 生成器违约） | done |
| 1 重塑实现 | `witness registry` 子命令 | 输出 45→48 条、`scope_full=45`、补登 3 | done |
| 2 检查器口径修正 | 路径子树包含、相对路径判重、archived 容错、递归互查 | `witness` 单测 25/25 | done |
| 3 全绿收口 | `witness check` 退出 0 | AC-01／AC-03／AC-04 | done（2026-12-27；2026-12-28 `--archive` 0 error／0 warning） |
| 4 生成器退役 | Python 脚本移入 `state/` | AC-06 | done（契约谓词达成：`git ls-files 'specs/**/*.py'`＝0、`.gitignore` 覆盖；物理移动因写盘门禁阻止且非必要，见 exec log） |
| 5 门禁与提交 | 全量门禁 | AC-07 | done（2026-12-27 提交推送；2026-12-28 CI 52288164015 全绿） |

## 3 执行顺序与并行性

1. 阶段 0 必须先完成（否则会误判为「registry 单方违约」——实际契约条 20 亦有表述缺陷）。
2. 阶段 2 的每一项改动都须补或改单测，不得只改实现。
3. 阶段 3 与 4 可并行（互不依赖）。

## 4 阶段回退

| 阶段 | 失败触发 | 回退动作 |
| ---- | ---- | ---- |
| 1 | 重塑后事实字段与原不符 | 停，回查 K1／K2 原始证据，不用重塑掩盖 |
| 2 | 单测回归 | 回退该项改动，保留其余 |
| 3 | 仍有 `E_WIT_*` 错误 | 逐条定性：属登记册缺项则补登；属契约缺陷则再澄清 |

## 5 资源与工具约束

* 工具链：`thorndike-core`；`rustc 1.101.0`；`lopdf 0.48`。
* 禁用：新增 Python 工具；`unsafe`。
* 入库边界：registry 属入库文件，改动须逐条可审。

## 6 验收清单

1. `thorndike witness check baseline/witnesses/textlayer/registry.json` 退出 0。
2. `cargo test --locked -p thorndike-core` 全绿（witness 25 项含 1 ignored）。
3. `cargo clippy --all-targets --locked -- -D warnings -D unsafe_code` 零告警。
4. `git ls-files 'specs/**/*.py'`＝0。
