# 0148. errata 按卷分片与号段（`errata.jsonl` 降为装配产物）

状态：已批（2026-12-24） | 日期：2026-12-23 | 关系：新增；**修订 ADR-0145 决策 3 的“唯一机器事实源”落点条款**（登记面改为按卷分片，`errata.jsonl` 改为 merge 装配产物）；ADR-0145 决策 1／2／4 的实质规则（默认正确文本、全量登记、判定字段与原则映射）不变。批准后同步 `baseline/errata/README.md`、契约 `contracts/errata-jsonl.md` §2／§3／§5、001 任务书 I 组与 ADR-0147 条 2；草案阶段不落 `rules/adr/`、不改索引

## 背景

001 I1 建立的全局勘误表为单一机器事实源 `baseline/errata/errata.jsonl`（ADR-0145 决策 3；`baseline/errata/README.md`）。2026-12-23 起 B／C／D 组改为八路 lane 并行（ADR-0147），每卷都要在同一文件上追加记录。单树并行（不做工作区隔离）下，八路对同一 JSONL 的追加会持续产生文本冲突；`errata check` 的编号唯一与字段校验也缺乏按卷的定位面，冲突只能靠人工逐行合并。

用户 2026-12-23 裁定（记录见 `results/2026-12-23-001-parallel-lane-proposal.md` §0 第 6 项、§5）：errata 写入按卷分片、采用号段法，`errata.jsonl` 降为 merge 产物。

现状实测（2026-12-23）：`baseline/errata/errata.jsonl` 共 13 行，`E-0001`–`E-0013`；其中卷 IV 4 条（`E-0001`–`E-0004`）、卷 I 9 条（`E-0005`–`E-0013`）。`errata.schema.json` 的 `id` 约束为 `E-<4 位以上数字>`，已能容纳 `E-1001` 起的号段，本 ADR 不改 Schema 的编号格式。

## 决策

全局勘误表的登记面改为 `baseline/errata/shards/errata-vol01…08.jsonl` 八个按卷分片；历史号 `E-0001–E-0999` 保留，卷 N 新号自 `E-N001` 起；`baseline/errata/errata.jsonl` 与 `errata.md` 均降为由分片 merge／render 生成的装配产物，禁手改。校验与装配命令 `errata check --shards`、`errata render --merge [--check]` 属**待新增**，落地前不得宣称分片门禁已生效。

## 条文

**条 1 分片结构**

1.1 分片固定为八个：`baseline/errata/shards/errata-vol01.jsonl` … `errata-vol08.jsonl`。文件名卷号与记录 `volume` 一致；分片集合固定，空卷保留空文件，不得因空而删（删文件即破坏“全集存在”判据）。
1.2 每个分片只收 `volume=N` 的记录（N 为文件名卷号，01–08 对应卷 I–VIII）。跨卷记录不得写入任一分片。
1.3 分片沿用契约（`contracts/errata-jsonl.md`）§2 的 JSONL 约定：UTF-8、无 BOM、LF、NFC、文件尾单换行、空行忽略；每行严格匹配 `baseline/errata/errata.schema.json`。
1.4 分片按追加式书写：新记录只追加到本卷分片末尾；不得重排既有行、不得重写他人已登记行。渲染排序由 merge 统一按契约 §2 的 `(volume, 印刷页规范序, id)` 执行。

**条 2 号段**

2.1 历史号 `E-0001–E-0999` 保留原号：不重排、不改号，记录字段一律不变。
2.2 卷 N 新号自 `E-N001` 起：卷 I 用 `E-1001` 起，卷 II 用 `E-2001` 起，……卷 VIII 用 `E-8001` 起。号段首位数字即卷号，便于按卷定位与冲突归因。
2.3 数字首位为 9 的号段（`E-9001–E-9999`）不分配，留作未来批次或全局条目；本 ADR 不作他用。
2.4 `id` 在全库（跨八分片）唯一；同一卷内按追加顺序递增，但不要求在数值上连续。
2.5 已占历史号的 13 条不换号：`E-0001`–`E-0004` 入 vol04，`E-0005`–`E-0013` 入 vol01。

**条 3 `errata.jsonl` 降为装配产物**

3.1 唯一登记面是分片。`baseline/errata/errata.jsonl` 由 `errata render --merge` 从八分片确定性装配，**禁手改**；`baseline/errata/errata.md` 仍由 `errata render` 生成，**禁手改**（ADR-0145 决策 3 的“生成人读册、禁手改”部分保留）。
3.2 merge 输入为八分片全集，输出为按契约 §2 排序后的单一 JSONL；同一输入两次运行须字节一致。
3.3 手改 `errata.jsonl` 即构成漂移：`render --merge --check` 须判红；不得以“先手改再补分片”消解漂移。
3.4 `errata.jsonl` 仍是翻译阶段、F 组复算与其他消费者的读取入口；分片是登记与审计入口，两者语义等价（merge 产物即分片全集）。

**条 4 命令（待新增）**

4.1 `thorndike errata check --shards`：校验八个分片的存在性、schema、卷号一致、跨分片 `id` 唯一与号段谓词（条 2）。**尚未实现，属本 ADR 的新增项**。
4.2 `thorndike errata render --merge [--check]`：合并八分片装配 `errata.jsonl`，并渲染 `errata.md`；`--check` 只比对不写盘。**尚未实现，属本 ADR 的新增项**。
4.3 现有命令保留不动：`errata check [--file <JSONL>]`、`errata render [--file <JSONL>] [--out <MD>]`、`render --check`（契约 §5）。`--file` 仍可指向 merge 产物作单文件校验；分片校验须用 `--shards`。
4.4 新增命令沿用契约 §5 的退出码（0 通过、1 判据违例、2 输入缺失、3 数据／写入错误）与 `data` 字段口径，并另增 `shards`、`merged` 计数键。

**条 5 迁移**

5.1 迁移一次完成：现 13 条按 `volume` 入对应分片，号不变（见条 2.5）；其余六个分片建空文件。
5.2 迁移期双跑对照一次：旧单文件与新 merge 产物按契约 §2 排序后逐条比对；不一致先查工具再查数据（`rules/08` §14 预期命中数条）。对照记录落 `results/`，随本 ADR 落地提交。
5.3 对照通过后，`errata.jsonl` 只由 merge 写出；`errata.md` 重渲染一次，`render --check` 须一致。

**条 6 权限与冲突**

6.1 分片按卷由本卷 lane 写（ADR-0147 条 2）；他卷 lane 禁写；主会话对分片只读，只负责 merge 与全局提交。
6.2 号段冲突、重复 `id`、卷号不符由 `check --shards` 判红。不得以改号消解冲突；确需改号（如号段耗尽）须另立 ADR 并记旧号→新号对照。
6.3 分片与 `errata.jsonl` 的差异只能由 merge 产生；任何“分片与产物不一致且 merge 后仍不一致”的状态判红。

## 影响面

* 工具面：`errata check --shards` 与 `render --merge` 待新增（`thorndike-core/src/errata.rs`）；未实现前，分片只是登记面，门禁仍按单文件 `check` 跑，不得宣称“分片校验已生效”。
* 契约面：`contracts/errata-jsonl.md` §2（排序与文件约定）、§3（`id` 字段说明）、§5（命令表与 `data` 键）须随批准同步；`baseline/errata/README.md` 的“单一机器事实源”表述须改为“分片登记、产物装配”。
* 任务面：001 任务书 I2 的“写入 `baseline/errata/errata.jsonl`”须改为“写入本卷分片”；D9、F2 的核对入口改为“分片＋merge 产物一致”。
* 正面：八路各写本卷分片，文本冲突面从一整文件降为按卷文件；号段首位即卷号，冲突可定位到卷；merge 产物为确定性分发面。
* 代价：多一层 merge；漏卷或空文件缺失会造成静默漏条，须以“八分片全集存在”谓词硬拦；`errata.jsonl` 不再是可直接手改的工作文件，登记录入须走分片。
* 与 ADR-0145 的关系：仅改落点与装配方式，D-16 原则、`classification`／`disposition` 映射、`evidence` 要求均不变。

## 替代方案与否决理由

1. **单文件＋提交串行（维持 ADR-0145 现状）**：未采纳。八路并行下 `errata` 写入会成为串行点；单树无锁机制，冲突只能人工逐行合并，且合并后无法证明“未漏条”。用户已裁定分片。
2. **按 lane 分文件（`errata-lane-V<n>.jsonl`）**：未采纳。lane 与卷并非永久一一对应（提案-01 rev 3 曾提平衡八路，含合卷与切卷），按 lane 分会随编排变动而碎片化；责任单位是卷不是 lane。
3. **改用内容哈希或 UUID 作 `id`**：未采纳。破坏人读稳定锚与 D-16 的可追溯性，且无法从号段直接定位卷；`E-<数字>` 的稳定编号是既有 13 条与未来引用的共同基础。
4. **每卷独立 Schema**：未采纳。八份 Schema 分叉维护成本高；统一 Schema＋卷号谓词已能表达全部约束。

## 回退

1. 分片改造整体：删 `baseline/errata/shards/` 与 merge 逻辑，恢复单文件写入路径（临时解禁手改），`errata.jsonl` 以迁移前原文为准；迁移对照记录保留作证据。
2. 仅工具回退：撤 `check --shards`／`render --merge` 两命令，保留分片文件与现有单文件校验；此状态下分片不进门禁，登记仍以 merge 产物为准。
3. ADR 整体：`git revert <本 ADR 落地提交>`（含迁移提交）；`errata.md` 重渲染回旧形态。

## 可判性四件套（`rules/08-intent-first.md` §14）

| 件 | 内容 |
| -- | ---- |
| 机检谓词 | `thorndike errata check --shards`（**待新增**）五谓词：P1 八个分片文件存在（空文件合法）；P2 每行严格匹配 `errata.schema.json`；P3 记录 `volume`＝文件名卷号；P4 跨分片 `id` 唯一，且历史号 ∈ `E-0001`–`E-0999`、新号首位数字＝`volume` 且序号 ≥ `N001`（条 2.2）；P5 `evidence` 非空、`recorded_at` 为合法日期（承契约 §4 附则 5）。merge 侧谓词：`render --merge --check` 的装配结果与磁盘 `errata.jsonl` 字节一致。 |
| 预期命中数 | 迁移后 13 条：vol01 9 条（`E-0005`–`E-0013`）、vol04 4 条（`E-0001`–`E-0004`）、其余 6 个分片 0 条；首轮全库运行预期 error 0；merge 产物 13 行、字节与迁移前单文件在排序后一致。偏差超一个数量级先查工具再查数据。 |
| 幂等证明 | 涉及写回：`render --merge` 按契约 §2 排序后装配，同一输入二次运行字节一致（`--check` 二次运行零 diff）；分片为追加式，重跑不重写既有行；`errata.md` 渲染承既有 `render` 的确定性约定。 |
| 一行回退 | `git revert <本 ADR 落地提交>`（含迁移提交），并删除 `baseline/errata/shards/`；`errata.jsonl` 恢复为单文件手写源。 |

## 引用

* `rules/00-book-project.md` §9.5（规则修订须 ADR、只追加、取代链完整）。
* `rules/08-intent-first.md` §14（四件套；预期命中数偏差处置）。
* ADR-0145 决策 1／2／3／4；ADR-0147 条 2（写域矩阵）、条 6.5（分片验收）。
* `specs/001-critical-en-base-text/contracts/errata-jsonl.md` §2、§3、§4、§5、§7；`baseline/errata/README.md`；`baseline/errata/errata.schema.json`。
* `specs/001-critical-en-base-text/ren-wu-shu-001.md` I 组（001-I2）；`spec.md` §0.2（D-16）。
* `results/2026-12-23-001-parallel-lane-proposal.md` §0 第 6 项、§5。
