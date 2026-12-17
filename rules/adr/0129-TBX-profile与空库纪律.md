# 0129. TBX profile 与空库纪律（本书）

状态：accepted | 日期：2026-12-18

## 背景

ADR-0127 决策 5 将 `baseline/termbase/terms.tbx`、`persons.tbx` 定为术语与人名的唯一机器源，`zh/shu-yu-biao.md`、`zh/ren-ming-biao.md` 为 `thorndike termbase render` 的装配产物。复核发现：

* 当前两份 TBX 的 `<body>` 为空；`rules/03-terminology.md` 要求条目有定义、学科域、来源、状态、日期、负责人，ADR-0106 要求 profile 与字段纪律落 `baseline/termbase/tbx-profile.md`，但该文件不存在。
* 继承的 `rules/tbx-profile.json` 仍写“两表是事实源、TBX 是交换视图、`migrate` 生成 TBX”，与 ADR-0106／0127 的“TBX 唯一机器源”相反；该文件未纳入首轮升级清单。
* `thorndike-core/src/termbase.rs` 原为行式前缀解析：同一行多个 `<descrip>`、命名空间前缀、XML 实体、跨行值、未闭合标签均可能被静默丢弃或通过；空库通过但不校验 header 计数与 profile；`termbase render` 在验证失败时仍写文件。属于“坏数据判绿”缺陷。
* ADR-0127 第 22 行把 person 字段写为 `nationalty`，代码读取 `nationality`；拼写不一致会让“籍属”显示空值。

## 决策

1. **新增 `baseline/termbase/tbx-profile.md` 为本书 TBX 剖面唯一说明**（字段与空库纪律）；`rules/tbx-profile.json` 只作继承参考，并加 `book_project_note` 说明被本书剖面覆盖。`baseline/termbase/*.tbx` 的 `profile`／`profileVersion` 为 `thorndike/term`／`thorndike/person` 与 `1`。
2. **最小字段集**（two files）：
   * 共用：`id`、`key`、`term`、`status`、`date`、`source`、`owner`；`firstOccurrence` 在首用前可为空，首用后必填。
   * terms：`definition` 与 `subjectField` 在 `status=current` 时必填，candidate 可空；`original` 可按需。
   * persons：`nationality`、`life` 必填（查无可查按 ADR-0091 留“终态/NOSOURCE”）；`alias` 可选。
3. **id 规则**：新条目 `id` 为 `t-`／`p-` ＋ `SHA-256(key)` 前 16 位十六进制（承 ADR-0106）；历史迁入条目可保留显式 id，但须在 profile 说明来源；不得复用已退役 id。
4. **空库**：bootstrap 阶段 `<body>` 为空是允许状态，前提是 `tbxHeader/encodingDesc` 的 `entries=0; keys_unique=0` 与实际一致；首次登记后该计数须同步。空库不是“无剖面”，仍须通过 profile、命名空间、header 与渲染一致校验。
5. **解析与写回**：`termbase` 改用只读、命名空间感知的 XML 解析器（推荐 `roxmltree`，纯只读、无外部实体展开风险；须登记 `DEPENDENCIES.md` 与 `cargo deny`），至少校验根元素 `tbx`、命名空间 `urn:iso:std:iso:30042:ed-2`、`body`／`conceptEntry` 结构、唯一 id／key、未知/重复 `descrip`、实体解码与值内管道符；`render` 先在内存验证，失败不写文件，写回用临时文件＋原子替换并拒绝符号链接。
6. **渲染确定性**：按 `(NFC 折叠 key, key, id)` 排序；Markdown 表格值转义 `|` 与换行；同一 TBX 两次渲染必须字节一致。
7. **门禁**：`thorndike check repo` 与 CI 均包含 `termbase check`；`termbase render` 是唯一写者，渲染产物不得手改。

## 后果

* 首次登记术语前已有可执行的 profile 与字段判据；空库合法但有明确定义。
* 解析器不会再把命名空间前缀、同一行多标签或未闭合 XML 的坏库判绿；渲染失败不会留下半写文件。
* `rules/03` 与 `00-book-project` §3.5 的字段差由本书 profile 统一：`definition`／`subjectField` 在 current 条目必填，`firstOccurrence` 在首用后必填；其余为可选。
* 依赖新增 `roxmltree`（MIT/Apache-2.0）须同步 `DEPENDENCIES.md`、`deny.toml` 与供应链检查。
* 回退：解析器替换与本 ADR 的 profile 文件可整体 `git revert`；回退后旧行式解析器的静默丢字段风险回归（不建议）。

## 关联

* ADR-0106（TBX 唯一机器载体与 Markdown 装配化）、ADR-0127（本书采用 TBX）、ADR-0091（人名籍属／生卒留空终态）、ADR-0094（TBX 概念库治理）。
* `baseline/termbase/tbx-profile.md`、`rules/tbx-profile.json`、`rules/03-terminology.md`、`rules/00-book-project.md` §3.5、`thorndike-core/src/termbase.rs`。
