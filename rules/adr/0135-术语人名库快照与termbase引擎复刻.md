# 0135. 术语人名库快照、termbase 引擎复刻与指纹口径（承 SEP-CN ADR-0129）

状态：accepted | 日期：2026-12-20 | 用户裁定：Q2 选“整本快照且保留剖面”，并加“后续要从本项目完全复刻相同流程”

## 背景

* 用户要求“完全复用其术语表、人名表（后续 I 组的待后续再说）”。SEP-CN 两库为 TBX-Core 机器载体：`terms.tbx` 10,030 条（7,773,755 字节）、`persons.tbx` 4,935 条（5,356,086 字节）；剖面为 `sep-cn/term`、`sep-cn/person`（另有 `sep-cn/quotation`），字段与渲染形态与本书空库的旧 `thorndike/term` 剖面不同。
* 旧本书 ADR-0129 的 `thorndike/term` 空库剖面与 `thorndike-core/src/termbase.rs` 的 6/8 列极简渲染无法表达 SEP-CN 库（其 current 术语仅 791 条有 `definition`／`subjectField`，其余 9,239 条按 SEP-CN 剖面合法缺省）。
* 用户裁定（2026-12-20）：整本快照、保留 SEP-CN 剖面与来源、不转换；后续在本项目完整复刻同一套 termbase 流程。

## 决策

1. **快照原样复制（来源 commit `9c61660f9`）**：
   * `baseline/termbase/`：`terms.tbx`（`120efab3546c2e80c081e88fe35b73a2d2a7aebf52c3126790d33b62fd1ae2a7`）、`persons.tbx`（`fa8821714e7d4b2e833f725c1c106de0b935e5127908182a49f31e3990fd70c1`）、`quotations.tbx`、`audit.jsonl`、`schema/terms.rng`、`schema/persons.rng`、`terms.tpl.md`、`persons.tpl.md`、`tbx-profile.md`、`tbx-person-profile.md`；路径与本书原空库一致，整批覆盖。
   * `zh/shu-yu-biao.md`（10,177 行，`ebc5111c1243e45527288e26840656c3bebb7c4b785950b6023739818e8505ad`）、`zh/ren-ming-biao.md`（5,127 行，`76f315c49a63a26ac4d14450e9d1df7cb548232bf30650d93a38519c01f2e32e`）：SEP-CN 渲染产物原样复制。
   * 保留剖面与来源：`sep-cn/term`、`sep-cn/person`、`sep-cn/quotation`、`profileVersion`、`sortProfile v1` 与 `sourceDesc` 原样；不转成本书旧 `thorndike/*` 剖面。
2. **覆盖旧本书 ADR-0129**：`thorndike/term`、`thorndike/person` 空库剖面退役；`thorndike-core/src/termbase.rs` 的极简校验／渲染仅留作历史实现与单测（不再入 CI 与本书门禁），后续可删。`baseline/termbase/tbx-profile.md` 与 `tbx-person-profile.md` 以 SEP-CN 原样为准（承上游 ADR-0106／ADR-0118／ADR-0129 与 069 spec）。
3. **termbase 流程复刻**：以 `sep-core/src/termbase/`（19 文件 10,555 行）与 `sep termbase` 全套子命令为本书术语／人名流程：`check`、`render`、`check-md`、`add`、`set`、`deprecate`、`rename`、`withdraw`、`merge`、`query`、`export`、`repair`、`rebuild`、`rewrite`、`extract`、`coverage`、`relations`、`anchors`、`domains`、`harvest`、`prescreen`、`grade`、`audit`、`flow`、`tbx`。
   * 门禁命令（CI 与本地）：`sep --json termbase check --kind terms --idempotent`、`sep --json termbase check --kind persons --idempotent`、`sep --json termbase render --kind terms --check`、`sep --json termbase render --kind persons --check`、`sep --json termbase check-md --kind terms`、`sep --json termbase check-md --kind persons`。
   * 旧 `thorndike termbase check|render` 撤出门禁与规则正文（`rules/00` §3.6、§6.2、§8.3 已改指 `sep termbase`）。
4. **指纹与版本口径（承 SEP-CN ADR-0129，逐条采用，不重发行）**：SHA-256；长度前缀编码 `enc(v) = 十进制字节长 + ":" + v + LF`；profile 固定槽位序（缺省写 `0:`）；TBX 逻辑指纹域分离串固定 `SEP-CN/tbx-logical-fingerprint/v1`（不改为 thorndike 前缀，以保持与上游可续算对账）；Merkle `SCHEMA = "sep-cn-merkle/1"`、`tree`／`flat`／`set` 三形态、奇节点提升、64 KiB 流式读取；`sortProfile v1` 三折叠口径与 `bucket_of`；`profileVersion`／`sortProfile`／指纹算法升版与迁移规则照 ADR-0129 §1–§4。
5. **引号检查豁免**：两登记册为 `sep termbase render` 装配产物（禁手改），其“依据”列可含照录原文的直引号、直单引号与撇号；`thorndike check quotes` 跳过 `zh/shu-yu-biao.md`、`zh/ren-ming-biao.md`，正文文件仍全检（实现与单测见 `thorndike-core/src/checks/quotes.rs`）。
6. **I 组后续**：SEP-CN I 组（`specs/073-residual-consolidation` 073-I AZ 遍历）在途且暂停（2026-12-20）；其增量待后续按快照同步机制处理（用户“待后续再说”），本轮不改写 I 组任何条目。

## 验收判据

| 判据 | 实测（2026-12-20） |
| ---- | ---- |
| `sep --json termbase check --kind terms --idempotent` | `ok: true`，`entries: 10030`，header `entries=10030; keys_unique=10030; owner_missing=0; basis_missing=0; und_lang=106`，`idempotent: true` |
| 同上 `--kind persons` | `ok: true`，`entries: 4935`，header `entries=4935; keys_unique=4935; owner_missing=0; basis_missing=0; und_lang=551`，`idempotent: true` |
| `sep --json termbase render --kind terms\|persons --check` | 两册 `ok: true`、`up_to_date: true` |
| `sep --json termbase check-md --kind terms\|persons` | 两册 `ok: true` |
| 两 MD SHA-256 与上游一致 | 与 §决策 1 所列一致 |

## 后果

* 术语／人名库与 SEP-CN `9c61660f9` 逐字节一致，I 组续接无需转换；剖面与指纹算法由本 ADR 与上游 ADR-0129 固定。
* 旧空库剖面退役；旧 `thorndike termbase` 不得再对现库运行（会被 `E_TB_HEADER` 拒绝）。
* 回退：整批覆盖可按提交组 `git revert` 回退到空库状态。

## 关联

* 承 SEP-CN ADR-0129（术语指纹算法与 profile 版本规则，只读适配）
* 本书 ADR-0129（TBX profile 与空库纪律，被本 ADR 覆盖）、ADR-0134、ADR-0136
* `rules/00-book-project.md` §3.6、§6.2、§8.2、§8.3
* `specs/081-sep-cn-full-reuse-and-flow-rehearsal/`（迁移矩阵与结果）
