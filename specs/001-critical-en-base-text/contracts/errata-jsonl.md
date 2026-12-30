# 全局勘误表机器契约（errata.jsonl，001-I1）

* 状态：生效（2026-12-22，001-I1；用户 D-16 裁定）；**2026-12-24 随 ADR-0148 修订 §2／§3／§5：登记面改为按卷分片，`errata.jsonl` 降为合并装配产物**
* 上位：`specs/001-critical-en-base-text/spec.md` §0.2（D-16）、§0.3、I 组任务；ADR-0145（决策 1／2／4 不变）、**ADR-0148**（分片与号段）
* 工具：`thorndike errata check [--shards]`、`thorndike errata render [--merge] [--check]`（`thorndike-core/src/errata.rs`，纯 Rust，禁 `unsafe`；二进制 `--bin thorndike`）
* 交换机读契约：`baseline/errata/errata.schema.json`（JSON Schema 2020-12）；人读产物：`baseline/errata/errata.md`（生成，禁手改）

## 1 目的、原则与边界

本契约固定全局勘误表的机器记录与人读渲染，供 001 B／C／D 组登记差异、翻译阶段查询与 F 组独立复算使用。工具只做结构、枚举、判定一致性、号段与确定性渲染，不承担辨字与学术裁定。

**内部原则（D-16，2026-12-22）**：

1. 以重印或再版的为默认正确文本，通常不必专门加注；
2. 明显的语法疏忽、重复、漏字等“手滑”性质的错误，按翻译通行做法在译文中直接改正，通常不出注；
3. 仅对影响学术理解的实质性差异或残留错误出注；
4. 所有差异均登记于本表——不只登记需出注者。

登记范围分四类（`comparison_type`）：

* `printing_variant`——两印（初版初印与重印／再版，或重印彼此之间）真实文字异文；按 D-16 取重印／再版读法。
* `transcription_error`——两印读法一致、但 `en/` 转写偏离两印共同读法；属转写缺陷，按两印共同读法改正，仅适用于手滑类（`slip_*`）。
* `catalog_error`——原书目录（CONTENTS）自身的排印错误：**各印同误**，两印读法相同，不属异文；`locator` 指向目录页而非正文，`classification` 限 `slip_typo`／`typesetting_only`，`disposition` 用 `record_only`，`annotation_required` 为 `false`，`default_text` 写按章序订正后的正确读法（无须等于任一印文本）。首例 E-1001 为卷 I 目录第 11 章误印 `II.`（D-23／ADR-0162）。
* `printed_erratum`——**出版方自印勘误页**（卷末 `ERRATA AND ADDENDA`）：以 `errata_page` 对象承载订正读法，权威性最高，`reprint` 可缺省；`default_source` 取 `errata_page` 时 `default_text` 须等于 `errata_page.text`。`first_printing.text` 记**勘误前的原印读法**（如 `For 1547 read 1549` 的原印即 `1547`）。`classification` 可为本表任一合法性质；`disposition` 按性质走 direct_correct／note／record_only（ADR-0166；首例卷四 22 条）。

以上均须登记已核实的正文、脚注、边注与表格文字差异；纯排版与扫描伪影单列，不进入“出注”类。当前仅录入已核实条目，随 B／C／D 组逐段比较与裁定增量补全；本表未闭合前不得宣称“全部差异已登记”。

## 2 JSONL 约定与分片

### 2.1 JSONL 文件约定（分片、装配产物与单文件输入同用）

* 每行一个 JSON 对象（UTF-8、无 BOM、LF、NFC）；文件尾单个换行；空行忽略。
* 记录必须严格匹配 `baseline/errata/errata.schema.json`；工具额外强制本契约 §4 的跨字段规则（JSON Schema 标准无法表达的默认读法一致性、读法不相等条件等）。
* 排序：文件不强制排序；`errata render` 与 `errata render --merge` 按 `(volume, 印刷页规范序（阿拉伯数字优先，其后罗马数字）, id)` 稳定排序，同一输入两次渲染／装配字节一致。

### 2.2 按卷分片（登记面；ADR-0148 条 1）

* 分片固定八件：`baseline/errata/shards/errata-vol01.jsonl` … `errata-vol08.jsonl`（卷号两位，卷 I–VIII 依次对应 01–08）。**八件全集须存在**：空卷保留零字节空文件，不得因空而删（删即破坏“全集存在”判据，`check --shards` 判 `E_ERRATA_SHARD_MISSING`）。
* 每分片只收 `volume` 等于文件名卷号的记录；跨卷记录不得写入任一分片（`E_ERRATA_SHARD_VOLUME`）。
* 分片为追加式：新记录只追加到本卷分片末尾，不重排既有行、不重写他人已登记行。他卷 lane 禁写（ADR-0147 条 2）。
* 分片是唯一登记面；`baseline/errata/errata.jsonl` 与 `baseline/errata/errata.md` 均为生成产物，**禁手改**。手改即漂移，`render --merge --check` 判 `E_ERRATA_MERGE_DRIFT`。
* 装配：`errata render --merge` 以八分片全集为输入，按 §2.1 的排序写出单一 `errata.jsonl`，并渲染 `errata.md`；**同一输入两次运行字节一致**。装配保留登记行原字节，不做重新序列化。
* 分片与装配产物的差异只能由 merge 产生（ADR-0148 条 6.3）。

### 2.3 号段（ADR-0148 条 2）

* 历史号 `E-0001–E-0999` 保留原号：不重排、不改号、字段不变；历史号不绑定卷号。
* 卷 N 新号自 `E-N001` 起（卷 I `E-1001`、卷 II `E-2001`、……卷 VIII `E-8001`），即允许区间 `1000N+1 … 1000N+999`；首位数字即卷号。
* `E-9001`–`E-9999` 不分配（未来批次或全局条目留用）；新号落在卷号区间外即 `E_ERRATA_ID_RANGE`。
* `id` 在全库（跨八分片、含装配产物）唯一；同一卷内按追加顺序递增，不要求数值连续。`E-0000` 等零号非法。


## 3 记录字段

| 字段 | 类型 | 必填 | 说明 |
| ---- | ---- | ---- | ---- |
| `id` | string | 是 | 稳定编号 `E-<4 位以上数字>`，**全库唯一**；号段见 §2.3（历史号 `E-0001–E-0999`、卷 N 新号 `E-N001` 起） |
| `volume` | integer | 是 | 卷号 1–8 |
| `chapter` | string | 是 | 章名或 `Front Matter` 等标签 |
| `printed_page` | string | 是 | 初印底本印刷页标签（如 `395`、`xii`） |
| `locator` | string | 是 | 页内位置（段、脚注键、行位或页内区域） |
| `first_printing` | object | 是 | 初版初印读法：`edition`、`witness`（`copy_id`）、`text` |
| `reprint` | object | 条件 | 重印／再版读法：`edition`、`witness`、`text`；`comparison_type=printed_erratum` 时可缺省，其余必填 |
| `errata_page` | object | 条件 | 出版方自印勘误页：`witness`、`scan_page`、`text`；`comparison_type=printed_erratum` 或 `default_source=errata_page` 时必填（ADR-0166） |
| `default_text` | string | 是 | 默认正确文本；须等于 `default_source` 指向的读法文本（`reprint`／`first_printing`／`errata_page`） |
| `default_source` | string | 是 | `reprint`（默认，按 D-16）或 `first_printing`（仅在重印读法不成立时逐条留证） |
| `classification` | string | 是 | 差异性质，见 §4 |
| `annotation_required` | boolean | 是 | 读者可见译注是否必需；仅 `disposition=note` 为 `true` |
| `disposition` | string | 是 | `direct_correct`／`note`／`record_only`／`unresolved` |
| `status` | string | 是 | `recorded`（已登记）／`verified`（已核实）／`unresolved`（待裁定） |
| `comparison_type` | string | 是 | 差异来源：`printing_variant`（两印真实异文）／`transcription_error`（`en/` 转写偏离两印共同读法）／`catalog_error`（目录排印错误）／`printed_erratum`（出版方自印勘误页） |
| `evidence` | array | 是 | 至少 1 条非空字符串；页图、转写台账、比对记录或报告路径 |
| `recorded_at` | string | 是 | 登记日期 `YYYY-MM-DD` |
| `notes` | string | 否 | 备注；`classification=other` 时必填 |
| `adjudicator` | string | 否 | 裁定主体（ADR-0149 条 3.1）：`ai_chain`（三读链终裁）／`user`（用户对 `unresolved` 的裁定）／`legacy`（本 ADR 生效前的历史条目；缺失等同 `legacy`） |
| `second_read` | object | 条件 | 二读（盲读子代理）记录（ADR-0149 条 3.2）：`agent`、`model`、`chosen_reading`、`agrees`；`adjudicator=ai_chain` 时必填，且 `disposition≠unresolved` 时须 `agrees=true`；`disposition=unresolved` 允许 `agrees=false` |
| `escalation` | string | 条件 | 升级状态（ADR-0149 条 3.3）：`none`／`to_user_pending`／`to_user_decided`；`disposition=unresolved` 时须 `to_user_pending`；`adjudicator=user` 时须 `to_user_decided`；`adjudicator=ai_chain` 且非 `unresolved` 时为 `none` |

`first_printing`／`reprint` 对象字段：`edition`（印次全称）、`witness`（扫描本 `copy_id` 或底本标识）、`text`（该印次读法，允许为空串表示无字）。

## 4 枚举与判定规则

| `classification` | 含义 | 允许 `disposition` | `annotation_required` | 出注 |
| ---------------- | ---- | ------------------ | --------------------- | ---- |
| `slip_grammar` | 手滑：语法疏忽 | `direct_correct`／`unresolved` | `false` | 否 |
| `slip_duplication` | 手滑：重复 | `direct_correct`／`unresolved` | `false` | 否 |
| `slip_omission` | 手滑：漏字 | `direct_correct`／`unresolved` | `false` | 否 |
| `slip_typo` | 手滑：拼写／排印 | `direct_correct`／`unresolved` | `false` | 否 |
| `substantive` | 影响学术理解的实质性差异 | `note`／`unresolved` | 仅 `note` 为 `true` | 是 |
| `residual_error` | 重印仍残留的错误 | `note`／`unresolved` | 仅 `note` 为 `true` | 是 |
| `typesetting_only` | 纯排版差异 | `record_only`／`unresolved` | `false` | 否 |
| `other` | 其他（须 `notes` 说明） | `record_only`／`unresolved` | `false` | 否 |

附加规则：

1. `disposition=note` 当且仅当 `classification` 为 `substantive`／`residual_error` 且 `annotation_required=true`。
2. `status=unresolved` 与 `disposition=unresolved` 必须成对出现。
3. `default_source=reprint` 时 `default_text=reprint.text`；`default_source=first_printing` 时 `default_text=first_printing.text`；`default_source=errata_page` 时 `default_text=errata_page.text`（且须有 `errata_page`）。
4. 除 `typesetting_only`／`other` 外，`first_printing.text` 与 `reprint.text` 不得相同（须构成差异）；`comparison_type=printed_erratum` 时该条不适用（缺 `reprint` 或 `first_printing` 记原印、`errata_page` 记订正，两者构成差异）。
5. `evidence` 非空；`recorded_at` 须为合法日期。
6. `comparison_type=printed_erratum` 须有 `errata_page`；`first_printing.text` 记勘误前的原印读法，不得写成占位说明。

## 5 命令、输出与退出码

| 命令 | 行为 | 通过 `data` 字段 |
| ---- | ---- | ---------------- |
| `thorndike errata check [--file <JSONL>]` | 只读校验单文件（缺省 `baseline/errata/errata.jsonl`，即装配产物） | `file`、`records`、`note_required` |
| `thorndike errata check --shards [<DIR>]` | 只读校验八分片全集（缺省目录 `baseline/errata/shards`）：P1 存在性、P2 schema、P3 `volume`＝文件名卷号、P4 跨分片 `id` 唯一与号段（§2.3）、P5 `evidence` 与 `recorded_at` | `dir`、`shards`、`records`、`note_required` |
| `thorndike errata render [--file <JSONL>] [--out <MD>]` | 校验后原子写出人读 Markdown（缺省 `baseline/errata/errata.md`）；有 error 不写盘 | `file`、`out`、`records`、`written`、`bytes` |
| `thorndike errata render --merge [<DIR>] [--file <JSONL>] [--out <MD>]` | 合并八分片装配 JSONL（`--file` 转指装配产物路径，缺省 `baseline/errata/errata.jsonl`）并渲染人读表；有 error 不写盘 | `dir`、`file`、`out`、`shards`、`records`、`merged`、`written`、`jsonl_bytes`、`md_bytes` |
| `thorndike errata render --check ...` | 只读比对既有 `--out` 与渲染结果，不写盘 | `file`、`out`、`records`、`matches` |
| `thorndike errata render --merge --check ...` | 只读比对装配产物与分片合并结果（`jsonl_matches`）、人读表与渲染结果（`matches`），不写盘 | `dir`、`file`、`out`、`shards`、`records`、`merged`、`jsonl_matches`、`matches` |

`--shards`／`--merge` 的目录参数可省：只写标志时取默认 `baseline/errata/shards`。分片目录不存在按输入缺失处理（exit 2）；单个分片文件缺失按判据违例处理（exit 1，`E_ERRATA_SHARD_MISSING`），此时 merge 将缺失分片按空处理，但不得写盘。

| 退出码 | 含义 |
| -----: | ---- |
| 0 | 通过（可有告警） |
| 1 | 判据违例：`E_ERRATA_JSON`（JSON 解析）、`E_ERRATA_FIELD`（字段／类型／未知字段）、`E_ERRATA_ID`（编号格式或重复）、`E_ERRATA_ID_RANGE`（新号不在本卷号段）、`E_ERRATA_CLASS`（枚举或判定原则不一致）、`E_ERRATA_DEFAULT`（默认文本不一致）、`E_ERRATA_DATE`（日期格式）、`E_ERRATA_SHARD_MISSING`（分片缺失；八分片全集须存在）、`E_ERRATA_SHARD_VOLUME`（记录 `volume` 与文件名卷号不符）、`E_ERRATA_SHARD_FORMAT`（分片非无 BOM 的 UTF-8／LF／NFC 或缺／多尾换行）、`E_ERRATA_MERGE_DRIFT`（装配产物与分片合并结果不一致）、`E_ERRATA_MERGE_MISSING`（装配产物缺失）、`E_ERRATA_OUT_DRIFT`（人读产物漂移）、`E_ERRATA_OUT_MISSING`（人读产物缺失） |
| 2 | 输入缺失（`E_INPUT`，含分片目录不存在） |
| 3 | 数据／写入错误（`E_DATA`，含原子写失败、分片不可读） |

人读渲染约定：GitBook 风格 Markdown；表头与分隔线按 MD060 `compact`＋`aligned_delimiter` 对齐；按卷分节；读法以行内代码显示并转义 `|`；首部载明原则、判定表与汇总；文件为生成产物，禁手改。

迁移与回退（ADR-0148 条 5 与“回退”条）：

1. 迁移一次完成：存量记录按 `volume` 入本卷分片、号不变；其余分片建零字节空文件；旧单文件与新装配产物按 §2.1 排序后须逐条一致（注意：装配按卷序写出，行序可能与旧单文件不同，逐条一致判据按排序后比对）。
2. 对照通过后 `errata.jsonl` 只由 `render --merge` 写出；`errata.md` 重渲染一次；`render --merge --check` 与 `render --check` 须同时一致。
3. 仅工具回退：撤 `--shards`／`--merge` 入口，保留分片文件与单文件校验；此状态分片不进门禁，登记暂以装配产物为准（须显式记录该例外）。
4. 整体回退：删 `baseline/errata/shards/` 与合并逻辑，`errata.jsonl` 恢复为迁移前原文（登记对照记录留作证据）。

## 6 标准参照（2026-12-22 筛查结论；不宣称合规）

| 项 | 标准／版本 | 用途 | 备注 |
| -- | ---------- | ---- | ---- |
| JSON 语法 | ISO/IEC 21778:2017（Edition 1；2023-03-06 复审确认） | `errata.jsonl` 与 Schema 的语法基础 | 标准级参照，未取得原文条款号不引条款 |
| Schema 词汇 | JSON Schema 2020-12（2022-06-16 发布，社区规范） | 记录契约及条件约束 | 非 ISO／IEC／RFC；`format: date` 作注记，由工具强校验 |
| 日期 | ISO 8601-1:2019／GB/T 7408-2005 | `recorded_at` | 登记于 `rules/standards.json` |
| 表格体例 | CY/T 170-2019（2019-07-01 实施） | 人读 Markdown 表格 | 参照，不宣称合规；条款号待核前不引 |
| 起草体例 | GB/T 1.1-2020 | 文档结构与用语 | 现行 |

上表均为参照性引用：未联网或未取得原文复核的条款号一律不写；若后续要作合规声明，须先补条款级研读留痕。

## 7 关联与边界

* 与 `baseline/errata/shards/`：分片是唯一登记面与审计入口；`errata.jsonl` 是 merge 装配产物、是翻译阶段与 F 组复算的读取入口；两者语义等价（装配产物即分片全集，ADR-0148 条 3.4）。
* 与 C 组 `variants.tei.xml`／`variants.jsonl`：C 组记录逐段全部异文（含非勘误性质读数）；本表从其中抽取并裁定“勘误”条目，`id` 独立，可在 `evidence` 中引用 `variant_id`。
* 与 `baseline/witnesses/`：逐副本见证记录与 `summary.md` 保留；本表为全卷汇总入口。
* 与 `baseline/sources.json`／`baseline/alt-sources.json`：`witness` 以登记 `copy_id`／底本标识为准。
* 与后续翻译：翻译阶段按本表 `disposition` 执行（`direct_correct` 直接改正不出注、`note` 出注、`record_only` 仅登记）；`unresolved` 不得进入译文定稿。
