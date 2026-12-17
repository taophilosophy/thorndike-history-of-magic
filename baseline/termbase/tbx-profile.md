# 本书 TBX 剖面（thorndike/term、thorndike/person）

* 决策：ADR-0129（2026-12-18）；上位：ADR-0106（TBX 唯一机器载体）、ADR-0127（本书 TBX 路线）、ADR-0129
* 载体：`baseline/termbase/terms.tbx`、`baseline/termbase/persons.tbx`；装配产物：`zh/shu-yu-biao.md`、`zh/ren-ming-biao.md`（`thorndike termbase render` 生成，禁手改）
* 交换标准：TBX-Core／ISO 30042:2019；本文件是该标准在本书的**最小剖面**，不是对标准的逐条认证声明。

## 1 根与命名空间

| 项 | 值 |
| ---- | ---- |
| 根元素 | `tbx` |
| 命名空间 | `urn:iso:std:iso:30042:ed-2` |
| `type` | `TBX-Core` |
| `style` | `dct` |
| `profile`（terms） | `thorndike/term`，`profileVersion=1` |
| `profile`（persons） | `thorndike/person`，`profileVersion=1` |
| `xml:lang` | `en`（术语键与原始形式语言；中文译文在 `langSec` 的 `zh-Hans`） |

## 2 词条结构

每条一个 `conceptEntry`。`conceptEntry` 的子元素按 `descrip`（元数据）与 `langSec`（术语形式）组织。本书最小结构：

```xml
<conceptEntry id="t-0123456789abcdef">
  <descrip type="key">magic</descrip>
  <descrip type="status">current</descrip>
  <descrip type="date">2026-12-18</descrip>
  <descrip type="source">通行译名；2026-12-18</descrip>
  <descrip type="owner">术语员</descrip>
  <descrip type="firstOccurrence">vol01/01_Introduction</descrip>
  <descrip type="definition">……</descrip>
  <descrip type="subjectField">……</descrip>
  <langSec xml:lang="zh-Hans"><termSec><term>魔法</term></termSec></langSec>
</conceptEntry>
```

### 2.1 字段纪律（两个库）

| 字段（`descrip type`） | 必填性 | 说明 |
| ---- | ---- | ---- |
| `id`（属性） | 必填 | `t-`／`p-` ＋ `SHA-256(key)` 前 16 位十六进制；历史迁入条目的显式 id 须在 source 说明，不复用退役 id |
| `key` | 必填 | 源语言键；同库唯一；大小写与变音符按源文保留 |
| `term` | 必填 | `langSec xml:lang="zh-Hans"` 下 `term` 的中文主形；同库同键只允许一条 |
| `status` | 必填 | `current`／`candidate`／`deprecated`；只允许 `candidate → current → deprecated` |
| `date` | 必填 | ISO 8601 日期 `YYYY-MM-DD`；登记或最近改判日期 |
| `source` | 必填 | 译名依据与查证日期（按 `rules/03` 的档位） |
| `owner` | 必填 | 登记／裁定责任人 |
| `firstOccurrence` | 首用后必填 | 首个落地位置（章或书目键）；空表示尚未使用 |
| `definition` | 术语：`status=current` 必填 | 概念定义；`candidate` 可为空 |
| `subjectField` | 术语：`status=current` 必填 | 学科域；`candidate` 可为空 |
| `original` | 可选 | 非英语原文的原文形式；查无时留 `—`（ADR-0087） |

### 2.2 人名附加字段

| 字段 | 必填性 | 说明 |
| ---- | ---- | ---- |
| `nationality` | 必填 | 国籍／地区／民族／语言共同体中最能界定身份者；查无按 ADR-0091 留“终态/NOSOURCE” |
| `life` | 必填 | `生年–卒年`；仅知鼎盛期写 `fl.`；不确定加 `c.`；查无处同上 |
| `alias` | 可选 | 别名／异写；同条以分号分隔 |

## 3 空库

bootstrap 阶段 `body` 为空是允许状态，但必须同时满足：

1. `tbxHeader/encodingDesc` 的 `entries=0; keys_unique=0` 与实际一致；
2. `profile`／`profileVersion`／`sortProfile` 齐全；
3. `termbase check` 仍执行根、命名空间、header 与渲染一致性校验；
4. 首次登记词条后同步更新 `entries` 与 `keys_unique`。

空库是“尚未登记”，不是“跳过剖面”。

## 4 校验与写回

* 解析：只读、命名空间感知的 XML 解析器（不接受外部实体展开）；校验根、命名空间、`body`、`conceptEntry`、`langSec`、`termSec`、`descrip` 结构。
* 必报错误：未知或重复 `descrip type`、重复 `id`／`key`、缺必填字段、非法 `status`、非法日期、`current` 条目缺 `definition`／`subjectField`、人名缺 `nationality`／`life`、header 计数不符、渲染产物与 TBX 字节不一致、Markdown 值含未转义 `|` 或换行。
* `render` 唯一写者：先在内存完成验证；有任何 error 不写盘；写入采用同目录临时文件＋原子替换，拒绝符号链接目标。
* 排序与转义：按 `(NFC 折叠 key, key, id)` 排序；Markdown 表格值转义 `|`，换行折叠为空格。
* 幂等：同一 TBX 连续两次 `termbase render` 必须字节一致；`termbase check` 不得写盘。

## 5 与继承规则的取舍

* `rules/03-terminology.md` 要求 current 条目有定义、学科域、来源、状态、日期、负责人；本剖面把它们落为 `definition`／`subjectField`／`source`／`status`／`date`／`owner`（前两者 current 必填，candidate 可空）。
* `rules/tbx-profile.json` 为 SEP-CN 继承参考，其“两表是事实源、TBX 是交换视图”在本书不适用；本书以本文件与 ADR-0129 为准。
* 术语／人名的中文主形与字段值一旦进入 TBX，`zh` 两登记册只能由 `thorndike termbase render` 生成。
