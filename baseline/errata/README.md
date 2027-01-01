# 全局勘误表（001-I1、ADR-0148）

本目录是 001 任务 I 组的全局勘误表，承载全书所有已登记差异（初版初印底本与重印／再版读法之间，以及重印仍残留的错误）。自 ADR-0148（2026-12-24 落地）起改为“分片登记＋装配产物”：

| 文件 | 性质 | 说明 |
| ---- | ---- | ---- |
| `shards/errata-vol01…08.jsonl` | 唯一登记面（分片） | 每分片只收本卷记录（`volume` 与文件名一致）；历史号 `E-0001–E-0999` 保留、卷 N 新号自 `E-N001` 起；八分片全集须存在，空卷留零字节空文件 |
| `errata.jsonl` | 机器产物（生成） | 由 `thorndike errata render --merge` 从八分片确定性装配，**禁手改**；仍是翻译阶段、F 组复算与其他消费者的读取入口 |
| `errata.md` | 人读册（生成） | 由同一渲染路径确定性生成，**禁手改**；`render --check` 校验漂移 |
| `errata.schema.json` | 契约 Schema | JSON Schema 2020-12；字段与枚举约束 |

字段细则、号段与合并条款见 `specs/001-critical-en-base-text/contracts/errata-jsonl.md`；任务定义见 `specs/001-critical-en-base-text/ren-wu-shu-001.md` I 组；决策见 `rules/adr/0148-errata按卷分片与号段.md`。

## 内部原则（D-16，2026-12-22）

1. 以重印或再版的为默认正确文本，通常不必专门加注。
2. 明显的语法疏忽、重复、漏字等“手滑”性质的错误，按翻译通行做法在译文中直接改正，通常不出注。
3. 仅对影响学术理解的实质性差异或残留错误出注。
4. 所有差异（手滑、实质性差异、残留错误与纯排版差异）均进入本表，不只登记需出注者。

## 差异性质与处置

| 性质代码 | 中文名称 | 处置 | 出注 |
| -------- | -------- | ---- | ---- |
| `slip_grammar` | 手滑：语法疏忽 | 译文直接改正 | 否 |
| `slip_duplication` | 手滑：重复 | 译文直接改正 | 否 |
| `slip_omission` | 手滑：漏字 | 译文直接改正 | 否 |
| `slip_typo` | 手滑：拼写／排印 | 译文直接改正 | 否 |
| `substantive` | 实质性差异 | 出注 | 是 |
| `residual_error` | 残留错误 | 出注 | 是 |
| `typesetting_only` | 纯排版差异 | 仅登记 | 否 |
| `other` | 其他（备注说明） | 待裁定 | 否 |

`comparison_type` 取值：`printing_variant`（两印真实异文，按 D-16 取重印读法）、`transcription_error`（`en/` 转写偏离两印共同读法，按共同读法改正，仅限 `slip_*`）。

`disposition` 取值：`direct_correct`（译文直接改正）、`note`（出注）、`record_only`（仅登记）、`unresolved`（待裁定）。校验器强制：`note` 仅允许 `substantive`／`residual_error` 且 `annotation_required=true`；`direct_correct` 仅允许 `slip_*`；`record_only` 仅允许 `typesetting_only`／`other`；`unresolved` 与 `status=unresolved` 成对出现。

## 使用与门禁

* 分片校验：`cargo run --locked --release --bin thorndike -- errata check --shards`（八分片存在性、schema、卷号一致、跨分片 `id` 唯一与号段；exit 1 即判红）。
* 合并装配：`cargo run --locked --release --bin thorndike -- errata render --merge`（由八分片写出 `errata.jsonl` 与 `errata.md`，装配顺序按契约 §2 的 `(volume, 印刷页规范序, id)`）。
* 防手改：`errata render --merge --check`（装配产物或人读表与分片合并结果不一致即 exit 1）；`errata render --check` 校验 `errata.md` 与 `errata.jsonl` 一致。
* 单文件校验：`errata check`（默认 `baseline/errata/errata.jsonl`；`--file` 可指向任意 JSONL），`--file` 仍作 merge 产物校验入口。
* 登记流程：先补页图／转写证据 → 追加到**本卷分片**（不重排、不重写他人行）→ `errata check --shards` → 主会话 `errata render --merge` → `markdownlint-cli2`（只读）→ 提交；**禁手改 `errata.jsonl`／`errata.md`**，也不得以“先手改再补分片”消解漂移。
* 进度：2026-12-22 建立骨架并录入卷 IV 已核实 4 条；2026-12-24 迁移为八分片（卷 I 9 条 `E-0005`–`E-0013`、卷 IV 4 条 `E-0001`–`E-0004`，其余六卷空分片）；其后卷四自印勘误等扩至 36 条；2027-01-01 随已批裁定勘误清单核准补登 8 条（卷 I `E-1002`–`E-1008`、卷六首条 `E-6001`），现合计 **44** 条。卷 IV 其余与各卷差异随 B／C／D 组逐段比较、裁定持续补全。本表未闭合前，不得宣称“全部差异已登记”。

## 标准参照（筛查结论，不宣称合规）

* JSONL 语法：ISO/IEC 21778:2017（JSON）；Schema 契约：JSON Schema 2020-12（社区规范，非 ISO／RFC）；日期：ISO 8601-1:2019／GB/T 7408-2005；人读表体例：CY/T 170-2019（学术出版规范 表格，参照）与 GB/T 1.1-2020；引号与版式：`rules/02-style.md`。
* 详情与条款引用限制见 `specs/001-critical-en-base-text/contracts/errata-jsonl.md` §6。
