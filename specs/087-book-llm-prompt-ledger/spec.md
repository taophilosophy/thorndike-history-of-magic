# 087 书籍版 LLM 初译提示词与 JSONL 分治账本（承 SEP-CN ADR-0139／0140）

状态：planned（翻译暂停期先立规范与模板；中译恢复后按本书试金石另批启用）

## 方向声明（`rules/08-intent-first.md` §1）

| 字段 | 内容 |
| ---- | ---- |
| 意图复述 | 用户 2026-12-27 指示全面修订魔法书翻译项目，重点落地去欧化汉语；本书已有 SEP-CN 规则覆盖层与 `sep-core` 副本，需把 SEP-CN 新增的去欧化语义轴核对单、LLM 初译 JSONL 分治账本与提示词模板适配为书籍版（页锚 `[^pgN]`、原书脚注 `[^fnN]`、`## 译者注释` 圈号、side-head、扫描转写底本）。 |
| 目标 / 非目标 | 目标：给出书籍版提示词模板（ST1 忠实初译／ST2 语言优化／ST3 回译核对）、书籍版段类型与守恒规则、与 `sep-core` `sep ledger` 命令的对接口径、六轴试金石边界。非目标：不恢复 `zh/` 中译（当前暂停）；不改 `en/`、`ru/` 与转写台账；不新增正则候选器；不擅自启用六轴硬门（§8.7 与 `specs/060/trial.md` 待试金石）。 |
| 验收判据 | ① 模板字段与 `sep ledger init\|check\|compose\|verify` 实际 schema 一致；② 页锚、脚注键、圈号锚点、公式与拉丁／希腊引文列入不可改清单并有守恒判据；③ 去欧化 D-1…D-16 与 `specs/060/checklists/q3-grammar.md` §3.2 同轴编号；④ 模板与判据表同批引用，无单向修改；⑤ 不引入 Python 工具；⑥ 试金石与硬门启用另批留痕。 |
| 作废条件 | 提示词与核对单轴编号不一致；模板要求与 `sep-core` 字段不符；出现机器候选未经人审直接改写入 `zh/`；未经用户批准启用六轴硬门。 |
| 约束与代价 | 本书为扫描转写底本，源段含 `<!-- p.N -->` 页锚与转写标记；中译暂停期间只做规范与只读预演。 |
| 适用规范基线 | 承 SEP-CN `ADR-0139`（去欧化语义轴核对单）、`ADR-0140`（JSONL 分治账本）、`ADR-0063`／`0065`（体例与译者注释）；本书 `rules/00-book-project.md` §4（页码脚注与译者注释）、§5（状态机）、§8.7（试金石边界）、`rules/02-style.md`、`specs/060-six-axis-quality-gates/checklists/q3-grammar.md`。 |

## 交付物

* `fan-yi-mu-ban.md`：书籍版提示词与账本规范（本目录）。
* `sep-core/src/ledger.rs`：与 SEP-CN 同源的 JSONL 账本子命令（随 `sep-core` 副本移植，字段一致）。
* 规则侧：`rules/02-style.md` 去欧化核对单节、`rules/04-translation-workflow.md` 账本与三段强制、`specs/060/checklists/q3-grammar.md` §3.2 与 §6 强校验。
* 记录：`rules/adr/0157-五次再基线与书籍版去欧化账本落地.md`。

## 不在本规格范围

* 中译正文产出与试金石（待翻译恢复后另批）。
* 六轴硬门启用（本书 `specs/060/trial.md` §5 口径不变）。
