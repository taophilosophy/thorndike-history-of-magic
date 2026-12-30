# 文本层见证工具契约（`thorndike witness`，001-K1）

* 状态：生效（2026-12-24，001-K1）。**按实现实际行为落文**，非按设想；本文替代 ADR-0150 条 2.1 中「`contracts/textlayer-witness.md` 待建」的占位。
* 上位：`specs/001-critical-en-base-text/spec.md` §1.4、§3.4；`ren-wu-shu-001.md` K 组 K1；ADR-0150（**已批 2026-12-24**；条 4.1／4.7 的实施状态见 ADR-0151）条 4.1、4.4、6、7、8.3、9。
* 实现：`thorndike-core/src/witness.rs`；CLI 注册见 `thorndike-core/src/cli.rs`（`Command::Witness`）。依赖 `lopdf 0.48.0`（`default-features = false`）、`sha2`、`unicode-normalization`；禁 `unsafe`。
* 证据：`results/001-k1-tool/2026-12-23-k1-tool-trial.md`（两本试金石验收）。
* 范围：只约束 A 轨（纯 Rust）四子命令。B 轨（Xpdf 4.06）、对拍分层（L1／L2／L5）、覆盖率门槛与体积预算属 ADR-0150 条 4、条 7，不在本契约。

## 1 目的、地位与边界

**条 1** 本契约固定 `witness extract｜strip｜project｜check` 的入参、出参、退出码、`pages.jsonl`／`registry.json` 结构与判据，使工具行为可机检、可回退。工具只做文本层抽取、剥离、机械投影与登记校验，不承担 OCR 辨字、不裁定读法（001 R-02／R-03）。

**条 2** 产物非权威：`pages.jsonl` 与 `flow.jsonl` 等同 PG 文本，只作第二见证；只能触发回页图人工确认，不得自动改写 `en/`、`zh/`、台账、勘误表（ADR-0150 条 1.2、1.4；ADR-0149 条 1.2）。

**条 3** 原件只读：四个子命令均不修改输入 PDF；`strip` 只另存副本，且拒绝以源路径作输出（同字符串比较）。

**条 4** 归一化 NFC-only：`pages.jsonl` 的 `text` 只做 NFC（UAX #15），禁 NFKC／NFKD、禁 casefold、不纠拼写、不删变音符；行末连字符在 `pages` 层保留，去连字符只发生在 `project` 层（ADR-0150 条 6）。

## 2 命令、入参、出参与退出码

**条 5** 命令总表（所有相对路径相对全局 `--root`，缺省 `.`；`--json` 输出 SEP-CN 信封，`tool`＝`thorndike`）：

| 命令 | 位置参数 | 选项 | `data` 字段 |
| --- | --- | --- | --- |
| `witness extract` | `<pdf>` | `--out <jsonl>`（必填）、`--pages <spec>`（选填） | `pdf`、`out`、`pdf_pages`、`pages`、`statuses`、`written`、`bytes` |
| `witness strip` | `<pdf>` | `--out <pdf>`（必填） | `pdf`、`out`、`pdf_pages`、`text_ops_removed`、`images`、`boxes_preserved`、`objects_pruned`、`residual_text_ops`、`sha256`、`bytes` |
| `witness project` | `<pages.jsonl>` | `--out <jsonl>`（必填） | `pages`、`records`、`out`、`written`、`bytes` |
| `witness check` | `<registry.json>` | `--textfree <pdf>`（选填）、`--original <pdf>`（选填，须与 `--textfree` 同用）、`--archive <tar>`（选填）、`--originals <tar>`（选填） | `registry`、`copies`、`textfree_files`、`archive_verified`、`archive`（仅给 `--archive` 时）、`originals_verified`、`originals_archive`（仅给 `--originals` 时）、`pages_files`、`pages`、`statuses`、`textfree_audit`（仅给 `--textfree` 时：`path`、`registered`、`audited`、`original`、`pdf_pages`、`pages`、`annots`、`embedded_files`、`actualtext`、`boxes_match`、`box_check`、`residual_pages`、`residual_chars`、`undecoded_pages`） |

**条 6** 退出码四级（`outcome.rs`）：

| 码 | 含义 | 触发面 |
| ---: | --- | --- |
| 0 | 通过（可有告警，告警不改码） | 全部子命令；`check` 无 error、`project` 无断页、抽检无残留 |
| 1 | 判据违例 | 仅 `check` 的 `E_WIT_*` 发现、`check --textfree` 的抽检发现、`project` 的 `E_WIT_PAGE_SEQ` |
| 2 | 输入缺失（`E_INPUT`） | `extract`／`strip` 的 `<pdf>` 不存在；`project` 的 pages.jsonl 不存在；`check` 的 registry.json 不存在；`--textfree`、`--original`、`--archive` 或 `--originals` 指定文件不存在 |
| 3 | 数据／实现错误（`E_DATA`） | PDF 载入失败、内容流解析／解压失败、页范围非法、`strip` 守恒违例、写盘失败、`project` 行级错误或重复页号、登记册顶层 JSON／schema／必填目录错误 |

`extract` 不因页状态为 `garbage` 判违例：全部页 `garbage` 仍退出 0 并写文件（`statuses` 反映事实，是否放行由调用方按 ADR-0150 判）。
`strip` 的守恒违例走 `E_DATA`（退出 3），不是退出 1。

**条 7** 错误码清单（全部为发现级 `errors`，除注明者外由 `check` 产生；告警码单列）：

| 码 | 触发（实现位置） |
| --- | --- |
| `E_WIT_FILE` | 文件不存在／不可读／登记但磁盘缺件／哈希计算 IO 失败／目录不可读／归档包或正本归档包缺登记成员（`check_cmd`、`directory_files`） |
| `E_WIT_PATH` | `textfree` 或 `pages` 的 `path` 不在登记目录内、无文件名、扩展名不是 `.pdf`／`.jsonl`（`registry_file_path`） |
| `E_WIT_PDF_LOAD` | 登记 PDF 无法 `Document::load`（`load_pdf_pages`）；`--textfree` 抽检对象与 `--original` 对照原件同理 |
| `E_WIT_SHA` | `source.sha256` 或 `textfree.sha256` 与实测不符（`textfree` 明文不在盘上而给 `--archive` 时以归档成员实测代替；`source` 明文不在盘上而给 `--originals` 时以正本归档成员实测代替） |
| `E_WIT_HASH` | 哈希串不是 64 位小写十六进制；`nfc_sha256` 与 `text` 重算不符 |
| `E_WIT_PAGES_COUNT` | `source.pdf_pages`／`textfree.pdf_pages` 与实测页数不符；两处页数不守恒；`pages.jsonl` 非空行数≠登记 `records`；`from=1` 时页跨度与 `records` 不符 |
| `E_WIT_PAGE_SEQ` | 页序不连续（期望 N 实际 M）、页号超过 `to`、`from/to` 为 0 或倒置、`to` 超出 PDF 页数、末尾未覆盖 `from–to`（`check_pages_file`）；**`project` 的输入断页亦用此码** |
| `E_WIT_PAGE_JSON` | `pages.jsonl` 行非法 JSON 或非对象 |
| `E_WIT_PAGE_FIELD` | `scan_page` 缺失或为 0 |
| `E_WIT_STATUS` | `status` 不在 `ok`／`empty`／`garbage`；`ok` 而 `text` 空；`empty` 而 `text` 非空；`garbage` 而 `notes` 空 |
| `E_WIT_CHARS` | `chars` 声明≠实测字符数 |
| `E_WIT_LINES` | `lines` 声明≠实测行数；`text` 以 `\n` 结尾 |
| `E_WIT_NFC` | `text` 不是 NFC |
| `E_WIT_CONTROL` | `text` 含控制字符（`\n` 除外；`\r` 亦按此码） |
| `E_WIT_PUA` | `text` 含私用区字符（U+E000–F8FF、U+F0000–FFFFD、U+100000–10FFFD） |
| `E_WIT_REPLACEMENT` | `text` 含 U+FFFD |
| `E_WIT_TEXTLAYER` | `text_layer` 不是 `yes`／`no`；`text_layer=no` 而某页状态不是 `empty` |
| `E_WIT_SCOPE` | `scope` 不是 `full`／`sample`；`scope=full` 而 `from/to/records` 未覆盖 1–实际页数 |
| `E_WIT_REG_OBJECT` | `copies[]` 元素不是对象 |
| `E_WIT_REG_COPY` | `copy_id` 空；`volume` 不在 1–8 |
| `E_WIT_REG_DUP` | `copy_id` 重复；两个副本登记同一文件名 |
| `E_WIT_REG_FIELD` | `source`／`textfree`／`pages` 对象或其必填字段缺失 |
| `E_WIT_UNREGISTERED` | 目录内存在未登记文件；`--textfree` 指向未登记的剥离副本 |
| `E_WIT_RESIDUAL_TEXT` | **`check --textfree`**：抽检副本仍抽出非空文字（新，本契约 2026-12-24 增） |
| `E_WIT_TEXTFREE_ANNOT` | **`check --textfree`**：副本页面 `/Annots` 条目总数 > 0（注释外观流 `/AP` 可藏文字）（新，本契约 2026-12-24 增） |
| `E_WIT_TEXTFREE_EMBED` | **`check --textfree`**：副本 `/Root /Names /EmbeddedFiles` 名称树条目 > 0（OCR 结果可作附件嵌入）（新，本契约 2026-12-24 增） |
| `E_WIT_TEXTFREE_ACTUALTEXT` | **`check --textfree`**：副本内容流（含 Form XObject）出现带 `/ActualText` 的标记内容（`BDC`／`DP`）（新，本契约 2026-12-24 增） |
| `E_WIT_TEXTFREE_BOX` | **`check --textfree --original`**：副本与原件逐页页框（`MediaBox`／`CropBox`／`BleedBox`／`TrimBox`／`ArtBox` 直接值）不一致，或页数不等（新，本契约 2026-12-24 增） |
| `W_WIT_TEXTFREE_UNDECODED`（告警） | **`check --textfree`**：抽检页状态 `garbage`、文本为空，无法证明无文字；只告警，不改退出码 |
| `W_WIT_TEXTFREE_SCAN`（告警） | **`check --textfree`**：某页或 Form 内容流解压／解析失败，无法扫描 `/ActualText`；只告警，不改退出码（新，本契约 2026-12-24 增） |
| `W_WIT_ARCHIVED`（告警） | **`check` 未给 `--archive`**：`textfree` 登记件明文不存在（已归档）；只告警，不改退出码。给 `--archive` 时改从归档包校验，不再告警（本契约 2026-12-28 增） |

**条 8** `extract` 入参：`--pages` 为 1 起页号，接受 `1-12`、`3,5-7` 及二者逗号组合；空段、倒置区间、含 0、超界、重复页号均报 `E_DATA`（退出 3）；缺省为 `1..=pdf_pages`。`pdf_pages` 恒为 PDF 总页数，与 `--pages` 无关。

**条 9** `extract` 出参：每页一行 JSON（LF、无 BOM、UTF-8，尾随单个换行）；`pages`＝写出记录数，`statuses`＝所选页按状态计数；`written`／`bytes` 为落盘结果。全量抽取同输入重跑内容字节一致（记录中无时间戳等易变字段；本轮未做双跑实测，属构造保证）。

**条 10** `strip` 入参：`--out` 与源同路径即报 `E_DATA`（退出 3）；输出父目录不存在时由本命令 `create_dir_all` 创建。出参见条 5；`residual_text_ops` 成功时恒为 0（有残留即已在写盘前失败）。

**条 11** `project` 入参：文件须存在（否则退出 2）；逐非空行解析，缺 `scan_page`／`status`／`text`、`scan_page=0`、状态越界、非法 JSON、整文件无记录 → `E_DATA`（退出 3）；重复 `scan_page` 亦为 `E_DATA`（**不是** `E_WIT_PAGE_SEQ`）。`pages`＝输入记录数，`records`＝输出流条数。

**条 12** `check` 入参：`registry.json` 顶层须为 JSON 对象且 `schema`＝`thorndike-textlayer-registry/v1`、`textfree_dir`／`pages_dir` 为字符串、`copies` 非空数组；否则 `E_DATA`（退出 3）。`--textfree` 可选，语义见条 35；`--original` 亦可选，但**必须**与 `--textfree` 同用（只给 `--original` 报 `E_DATA`、退出 3）。`--archive` 可选，语义见条 34：给出后对明文不在盘上的 `textfree` 条目从归档 tar 包内校验 SHA-256。`--originals` 可选，语义见条 34：给出后对明文不在盘上的 `source` 条目从正本归档 tar 包内校验 SHA-256（成员为文件名）。

**条 13** 写盘：`extract`／`project` 用 `write_atomic`——临时文件 `.<名>.tmp-<pid>-<纳秒>` 以 `create_new` 打开、写完 `sync_all`、**回读比对字节**、再 `rename`；失败即删临时文件并报 `E_DATA`。二者不创建父目录（父目录缺失即失败）；`strip` 另走 `.<名>.tmp-<pid>`，先建父目录、`save` 后重载校验，通过才 `rename`。

## 3 `pages.jsonl` 结构

**条 14** 文件格式：UTF-8、无 BOM、LF；一行一条记录，空行忽略；不在文件内加注释或头信息。工具写出时行序＝`--pages` 顺序（缺省即 1..n）。

**条 15** 字段表（顺序为 `serde_json` 插入序，`preserve_order` 开启）：

| 字段 | 类型 | 含义 |
| --- | --- | --- |
| `scan_page` | 整数 ≥1 | 源 PDF 物理页号（1 起，与书内印刷页无关） |
| `chars` | 整数 | `text` 的 Unicode 标量数（`text.chars().count()`），空串为 0 |
| `lines` | 整数 | `text.is_empty()` 时 0，否则 `text.lines().count()` |
| `text` | 字符串 | NFC 文本；行间以 `\n` 连接，**无尾随换行**；已删控制字符／私用区／U+FFFD，连续空白折叠为单空格，行首尾去空白 |
| `raw_sha256` | 字符串 | 抽取端（NFC 前、清理后）文本的 SHA-256，64 位小写十六进制；`check` 只验格式、**不重算** |
| `nfc_sha256` | 字符串 | `text` 的 SHA-256，可由 `check` 重算比对 |
| `status` | 枚举 | `ok`／`empty`／`garbage`（`disputed` 只存在于对拍账，不进本文件） |
| `notes` | 字符串 | 触发的抽取问题，以「；」连接；`ok` 时为空，`garbage` 时必非空 |

**条 16** `status` 判定（`extract_page`，按序）：

1. 收集 `notes`：页面内容流解压／解析失败、字体资源解析失败、文字算子前无 `Tf`、字体不可解码（含「Type0 + Identity-H/V 且无 `/ToUnicode`」直接判不可解码）、字符串解码失败、TJ 操作数不是数组、映射含 U+FFFD；若该页无任何文字绘制算子，追加「无文字绘制算子（无文本层）」。
2. `garbage`：`notes` 非空 **且**（文字算子数 >0 **或** 任一 note 含「解析失败」「解压失败」）。此时 `text` 可能非空（部分 span 可解码、部分不可），`check` 允许此组合。
3. 否则 `text` 去空白为空：文字算子数 >0 时追加「文字算子存在但无可解码字符」，`status=empty`。
4. 其余 `status=ok`。

**条 17** 双哈希口径：`raw_sha256` 取「清理后、NFC 前」文本；`nfc_sha256` 取存储文本。二者不同源：前者不可由 `pages.jsonl` 复原，后者可重算。NFC 以外的归一（空白折叠、控制字符删除）属抽取端清理，不属归一化偏离；行末连字符、`Æ`／`æ`／`Œ`／`œ` 等真实字母原样保留。

## 4 `registry.json` 结构（`check` 的输入）

**条 18** 顶层字段：

| 字段 | 必填 | 说明 |
| --- | --- | --- |
| `schema` | 是 | 固定 `thorndike-textlayer-registry/v1`，不符即退出 3 |
| `textfree_dir` | 是 | 剥离副本目录（相对 `--root`），其内 `.pdf` 须全部登记；给 `--archive` 且明文全部归档时该目录可缺省（本契约 2026-12-28 增） |
| `pages_dir` | 是 | `pages.jsonl` 目录（相对 `--root`），其内 `.jsonl` 须全部登记 |
| `copies` | 是 | 副本数组，非空 |

**条 19** `copies[]` 字段：`copy_id`（非空、唯一，工具不校验命名规范）、`volume`（1–8）、`scope`（`full`／`sample`）、`source`（`path`／`sha256`／`pdf_pages`）、`textfree`（`path`／`sha256`／`pdf_pages`）、`pages`（`path`／`records`／`from_scan_page`／`to_scan_page`）、`text_layer`（`yes`／`no`）；`producer`、`tool` 等其余字段工具**忽略不校验**（ADR-0150 条 2.2 的 `strip` 状态、覆盖率、标定、`cross_witness` 尚未纳入 v1）。

**条 20** 路径规则：所有 `path` 相对 `--root`（非相对登记册所在目录）；`textfree.path` 须**位于 `textfree_dir` 子树内**且扩展名 `.pdf`，`pages.path` 须**位于 `pages_dir` 子树内**且为 `.jsonl`；登记以**相对路径**判重与目录互查（相对路径唯一即不冲突）。

> **2026-12-27 修订（086）**：原句为「父目录须以 `textfree_dir` 结尾」＋「以文件名判重」。二者与本仓实际布局冲突：①`pages.jsonl` 按副本分目录存放（`baseline/witnesses/textlayer/<copy_id>/pages.jsonl`），其父目录是逐本子目录而非 `pages_dir` 本身，「父目录等于 `dir`」无法满足任何多副本登记册；②45 个副本的 `pages.jsonl` 全部同名，按文件名判重必然误报冲突。故改为**子树包含**与**相对路径判重**（用户 2026-12-27 裁定）。`witness check` 与 `witness registry` 均按本修订实现。

## 5 `strip` 保证

**条 21** 页数守恒：写盘后重新载入副本，`get_pages().len()` 必须等于原件页数，否则 `E_DATA`、不落盘。

**条 22** 页框零差异：对每页读 `MediaBox`／`CropBox`／`BleedBox`／`TrimBox`／`ArtBox` 的**直接值**（`Reference` 解一层），原值与副本值按页号逐项精确比对（`f64` 相等），任一差异即 `E_DATA`、不落盘。页面字典本身不被修改。

**条 23** 图像对象保留：按页 `/Resources /XObject` 递归进入 Form（`visited` 去重），对 `Subtype=Image` 取指纹（页号、`Width`、`Height`、`BitsPerComponent`、色彩空间名、**原始流字节** SHA-256），排序后原件与副本必须完全相等，否则 `E_DATA`。

**条 24** 文字算子删除：仅删除 `Tj`、`TJ`、`'`、`"` 四个文字绘制算子；`BT`／`ET`／`Tf`／`Td`／`TD`／`T*`／`TL`／`Tm`／`cm`／`Do` 等一律保留；`/Resources`、`/Annots`、字体对象、图像流不动。多内容流页面被合并为单流（旧流不可达）。

**条 25** 写盘复检与剪除：`save` 前执行 `doc.prune_objects()`（输出 `objects_pruned`）；落盘到临时文件后重新载入，逐页与每个可达 Form XObject 复检「无文字绘制算子」（`residual_text_ops`），并同时核对条 21–23；任一不符删临时文件并 `E_DATA`。`residual_text_ops` 只在成功输出中恒为 0。

**条 26** 失败原子性：全部校验通过后才 `rename` 到 `--out`；失败时 `--out` 不被创建或保持原样（临时文件删除）。

**条 27** `no-op`：原件无文字算子时 `text_ops_removed=0`，副本仍照常产出（字节与哈希可能与原件不同，因重写与剪除）；ADR-0150 条 3.6 的 `strip=no-op` 由登记册记录，不由本命令自行声明。实测卷 VI（796 页、0 删除、796 个 Form 内无文字）与卷 I（886 页、删 341,350 个算子）均守恒。

## 6 `project` 投影

**条 28** 页序：输入按 `scan_page` 升序重排后必须**逐页连续**（后页＝前页+1）；起始页可不为 1（允许抽样区间，如 100–110）。出现断口即报 `E_WIT_PAGE_SEQ`、退出 1、`written=false`，**不产出文件**（本契约 2026-12-24 修，替代原「静默分段」行为）。重复页号仍按条 11 走 `E_DATA`。

**条 29** 段内去连字符：逐行去首尾空白；行末为 `-`、U+00AD、U+2010、U+2011 时去掉该字符，余文作为待接前缀；若下一行首字符为小写字母且是字母，则前缀与下一行直接拼合（不插空格），否则前缀与下一行直接拼合（**连字符已丢**，如 `New-`＋`York` → `NewYork`）；非连字符结尾的行以单空格连接。页末仍挂起的前缀以空格接回（行末连字符丢失）。

**条 30** 跨页合并：只处理 `status=ok` 且投影文本非空的页；仅当上一流 `to_scan_page + 1 =` 本页 `scan_page`、且上一流末字符不是终止标点（`. ! ? : ; 。 ！ ？` 及 `" ' ” ’ ) ] }`）、且本页首字符为小写时合并；合并时若上一流以连字符结尾则去连字符直接接（首字符为字母）或补空格，否则补单空格。其余情况起新流。

**条 31** 输出：每条 `{from_scan_page,to_scan_page,text}`，LF、尾随换行、原子写；非 `ok` 页（`empty`／`garbage`，含 `garbage` 带文本者）整页丢弃、不进入投影。确定性：无时间戳、无环境信息，排序与拼接全由输入决定；本轮实测卷 I 12 页双跑字节一致（`8a6a397f…3272`），卷 VI 全空输入双跑同为 0 字节（`e3b0c442…b855`），退出 0、`written=true`、`records=0`。

## 7 `check` 谓词与不校验项

**条 32** 登记册谓词（逐条独立报错，不短路）：`schema`／必填顶层字段／`copies` 非空（不满足即退出 3）；每个副本的 `copy_id` 唯一非空、`volume 1–8`、`scope` 枚举、`text_layer` 枚举、三组对象字段齐备、`path` 归目录与扩展名、文件存在、`sha256` 格式与实测、`pdf_pages` 实测、source 与 textfree 页数守恒、`from/to/records` 合法性、`scope=full` 全覆盖 1–页数、`from=1` 时跨度＝`records`、`to` 不超页数。

**条 33** 页文件谓词（逐行）：`scan_page` 从 `from` 起连续、不超 `to`、末尾覆盖到 `to`；`status` 枚举与文本／notes 自洽；`chars`／`lines` 与实测一致；`text` 无尾随换行、为 NFC、`nfc_sha256` 重算相符、双哈希格式合法；无控制字符（`\r` 会以 `E_WIT_CONTROL` 命中）、无私用区、无 U+FFFD；`text_layer=no` 的副本每页必须 `empty`；非空行数＝登记 `records`。

**条 34** 目录互查：`textfree_dir`／`pages_dir` 必须存在可读；目录内每个 `.pdf`／`.jsonl` 都必须登记（否则 `E_WIT_UNREGISTERED`），每个登记项都必须在磁盘（否则 `E_WIT_FILE`）。非 `.pdf`／`.jsonl` 文件不参与互查。

> **2026-12-28 修订（归档校验）**：`textfree` 明文已删并归档到 tar 包（`_sources/archive/derived-pdfs.tar`，`_sources/` 下明文不再存在）时，须给 `--archive <tar>`：
>
> * tar 成员路径＝`textfree.path` 去掉 `_sources/` 前缀并统一 `/`；顺序扫描一次 tar（支持 POSIX ustar／GNU 长名 `L`／跳过 PAX 头，校验头校验和与截断），只对明文不在盘上的登记项流式算 SHA-256，比对 `textfree.sha256`；不符报 `E_WIT_SHA`，缺成员报 `E_WIT_FILE`；账号入 `data.archive_verified`。
> * 给出 `--archive` 时 `textfree_dir` 可以不存在；已归档条目不再报 `W_WIT_ARCHIVED`，目录互查亦不因明文缺件报错（由逐条归档校验替代）。未给 `--archive` 时维持旧口径：明文缺件只告警 `W_WIT_ARCHIVED`、目录缺省报 `E_WIT_FILE`。
> * 归档成员只校验 SHA-256 与成员存在性：**不**读回 PDF 核对页数（故 `textfree.pdf_pages` 实测比对与 `--textfree` 残留审计仍只对盘上明文生效；对已归档件做 `--textfree` 抽检须先从 tar 取回明文）。
> * `data.archive` 为归档包相对 `--root` 路径，仅给出 `--archive` 时出现；`data.archive_verified` 恒出现（未给时 0）。
>
> **2026-12-28 修订（正本归档校验）**：原始正本已按文件名平铺归档到 `_sources/archive/originals.tar`（不压缩）并删除散落原件后，须给 `--originals <tar>`：
>
> * 成员名＝`source.path` 的最后一个路径段（文件名）；只对明文不在盘上的 `source` 条目流式计算 SHA-256，比对 `source.sha256`；不符报 `E_WIT_SHA`，缺成员报 `E_WIT_FILE`；计数入 `data.originals_verified`，路径入 `data.originals_archive`（仅给 `--originals` 时出现）。
> * 给出 `--originals` 时不要求原件在盘上，也不读回 PDF 核对 `source.pdf_pages`（页数守恒仍按登记的 `source.pdf_pages` 与 `textfree.pdf_pages` 比对）；未给 `--originals` 时原件缺失仍报 `E_WIT_FILE`。

**条 35** `--textfree <pdf>` 剥离后残留审计（本契约 2026-12-24 新增，同日扩为五类谓词）：目标须存在（否则退出 2；已归档明文须先取回，`--archive` 不代替抽检对象）且必须是登记册中**任一** `textfree` 条目（以规范化路径比较）；未登记即 `E_WIT_UNREGISTERED`、退出 1、不跑任何谓词。已登记者对**副本本身**判五类，逐类独立报错、不短路：

| # | 谓词（实现） | 违例码 |
| --- | --- | --- |
| 1 | 整本逐页重抽（与 `extract` 同一解码器与 128 MiB 单流上限），任一页 `text` 去空白非空 | `E_WIT_RESIDUAL_TEXT`（累计 10 页残留即停，消息注「已达上限」） |
| 2 | 页面 `/Annots` 条目总数 > 0（注释外观流 `/AP` 可藏文字） | `E_WIT_TEXTFREE_ANNOT` |
| 3 | `/Root /Names /EmbeddedFiles` 名称树条目 > 0（`/Names` 成对数组取半，`/Kids` 递归；深度上限 8） | `E_WIT_TEXTFREE_EMBED` |
| 4 | 页面与可达 Form XObject 内容流出现带 `/ActualText` 的标记内容（`BDC`／`DP`，属性可内联或经 `/Resources /Properties` 命名；解不开的流退回字节探测） | `E_WIT_TEXTFREE_ACTUALTEXT` |
| 5 | `--original` 给定时，副本与原件逐页比对 `MediaBox`／`CropBox`／`BleedBox`／`TrimBox`／`ArtBox` 直接值（`f64` 精确相等，同条 22 口径）；页数不等亦判违例 | `E_WIT_TEXTFREE_BOX` |

`--original` 缺省时第 5 类跳过：`box_check="skipped"`、`boxes_match=null`；给定时 `box_check` 为 `ok`／`mismatch`／`error`（原件载入失败，另报 `E_WIT_PDF_LOAD`）。页框先算原件、算完即放，再载副本，避免同时持有两份整本 PDF。`garbage` 且文本为空的页只报 `W_WIT_TEXTFREE_UNDECODED` 告警；某页或 Form 内容流解压／解析失败致 `/ActualText` 无法扫描时报 `W_WIT_TEXTFREE_SCAN` 告警。五类只判「副本上是否可疑」，**不证明文字已被清除**：`strip` 只删 `Tj`／`TJ`／`'`／`"`，注记、附件、`/ActualText` 与页框原样保留，故带这些载体的副本必被判违例（条 38）。

`data.textfree_audit`＝`{path,registered,audited,original,pdf_pages,pages,annots,embedded_files,actualtext,boxes_match,box_check,residual_pages,residual_chars,undecoded_pages}`：`pages`＝`pdf_pages`＝副本页数，`annots`／`embedded_files`／`actualtext` 为计数，`boxes_match` 为 `true`／`false`／`null`，`residual_pages`／`residual_chars` 为残留文本页数与字符数，`undecoded_pages` 为 `garbage` 空文本页数，`original` 为对照原件路径（相对 `--root`，缺省 `null`）。未登记或副本载入失败时只回 `{path,registered,audited:false}`，其余字段不出现。

**条 36** 明示**不**校验（调用方不得据此推定）：① 不重抽 `textfree` 内容（除非给 `--textfree`），故「含文字的 PDF 连同其哈希登记」可蒙过不带抽检的 `check`；`--archive`／`--originals` 只验归档成员 SHA-256，不重读 PDF；② 不核对图像、字体、页内容的任何结构（唯一例外：`check --textfree --original` 逐页比对页框直接值）；③ 不校验登记册是否覆盖某卷或全部应有副本（无期望清单，`copies` 可为任意子集）；④ 不校验 ADR-0150 条 2.2 的 `strip` 状态、词级覆盖率、标定状态、`cross_witness`、producer 族（v1 无这些字段）；⑤ `raw_sha256` 只验格式；⑥ `notes` 只要求 `garbage` 非空，不验内容；⑦ `copy_id` 只要求非空唯一；⑧ 不校验产物由哪一版工具生成（无工具版本字段）；⑨ 不探原件字体数以核对 `text_layer=yes/no` 的登记真伪；⑩ `from>1` 时不比对「`to-from+1` 与 `records`」（只比非空行数＝`records`），故 5–9 只写 5 行也能通过；⑪ 不查 `_sources/` 原件 mtime、是否入库（W7 属 K3）；⑫ 不查加密标记、不查 PDF 线性化或对象流形式；⑬ `--original` 只比页框，不比注记、附件、`/ActualText`、图像或字体（要判这些须对副本本身跑第 2–4 类谓词，见条 35）。

## 8 已知边界（照实列，均为未覆盖项）

**条 37** `/ToUnicode` 整段损坏：lopdf 会静默回退 `/Encoding` 或 `StandardEncoding`，工具**无法区分**；已拦的只有「Type0 + Identity-H/V 且完全无 `/ToUnicode`」（判 `garbage`，回归测试 `extract_marks_identity_font_without_cmap_as_garbage_not_guessed`）与部分 CMap 缺口产生的 U+FFFD（记 notes）。

**条 38** 未覆盖载体：注记外观流 `/AP`、AcroForm 字段与表单外观、Type3 字体 `CharProcs`、`/ActualText` 标记内容、Pattern 内容流、加密 PDF（带口令／AES；`Document::load` 预计直接 `E_DATA` 或 `E_WIT_PDF_LOAD`，未实证）。上述载体中的文字可能漏抽；`strip` 也不会清除这些位置的文字。**2026-12-24 起**：`check --textfree` 已能对副本的注记总数、嵌入附件、`/ActualText`（页与 Form 内容流）报违例（条 35 第 2–4 类），`--original` 另可比对页框；但 `strip` 仍不清除这些载体，AcroForm／Type3 `CharProcs`／Pattern／加密 PDF 仍无谓词。

**条 39** 页框继承式未覆盖：`page_boxes` 只读页面字典直接值，不解析 `/Pages` 节点继承；对继承式页面，条 22 的守恒检查可能空转（比较双方均缺项即相等）。本轮两卷 886／796 页 `MediaBox` 均显式、`CropBox` 均缺省，PyMuPDF 全量比对 0 差异。

**条 40** Form 内剥离缺真实书证据：卷 VI 796 个 Form 内均无文字、卷 I 无 Form，故「Form 内文字被剥离」仅有单测证据（`strip_recurses_into_form_xobjects`、`strip_prunes_orphaned_text_stream_without_breaking_other_content`）。

**条 41** 内联图像与其他：内容流内 `BI`／`ID`／`EI` 内联图像两卷均为 0 页，未实测；`Content::decode` 对其余非常规算子的容错未逐项验证。

**条 42** 版式装配为启发式：行聚类容差 `max(0.3×最大字号, 2.0)`，同片段推进用 `estimate_width`（按字符类估算，非字体度量）；多栏、竖排、表格、脚注互插可能错序或错并。空格/连字符的吸附规则（句读前置、开括号后置）只处理常见情形。

**条 43** 写盘与资源：`extract`／`project` 不创建父目录；`strip --out` 与源只做字面同路径比较（同文件不同写法／符号链接不拦）；`strip` 运行期需同时持有源文档与重载副本（峰值内存约为两者的解压对象总量；卷 I 397 MB 实测约 11.7 s）。

**条 44** `strip` 字节确定性未实测：只承诺语义守恒（条 21–25），不承诺同输入两次产出字节相同（lopdf 写出可能含不影响渲染的差异）。`extract` 的确定性为构造保证，`project` 已双跑实测（条 31）。

**条 45** `check` 的登记完整性：不校验卷覆盖完整性、不校验 `from>1` 的页跨度与 `records` 一致（条 36⑩），故登记册自身写窄也能全绿；ADR-0150 条 8.3 的 W1／W4／W5／W9 目前只有 W1（部分）、W2、W3 落地。

**条 46** 抽检成本与上限：`check --textfree` 逐页重抽整本（886 页量级需分钟级），只设「10 页残留即停」的上限；不提供页范围抽样（需要抽样时改用 `extract --pages` 后人工判读）。注记／附件为字典级计数（近零成本）；`/ActualText` 需再解压一遍页面与可达 Form 内容流，与重抽同量级；`--original` 另整本载入原件一次算页框（算完即放，不与副本同时驻留内存）。

## 9 回退

**条 47** 回退：删本契约与 `thorndike-core` 中 `witness` 四子命令（`WitnessWhat`、`run`、CLI 注册及其单测）即回到未引入状态；`pages.jsonl`、`registry.json`、剥离副本均为衍生数据，删除不影响 `_sources/` 原件与任何正本（ADR-0150 条 9.1）。单副本层面：该副本禁用、回退原件，登记册记 `text_layer=no`／`strip=no-op`。

## 10 关联

* `rules/00-book-project.md` §2.1（文本层禁作底稿）、§2.2（第二见证）；ADR-0150 条 4.1（A 轨命令）、条 6（归一化）、条 7（体积）、条 8.3（门禁）、条 9（回退）。
* 产物与登记：`baseline/witnesses/textlayer/`（`pages.jsonl`＋`registry.json`，K2／K3 落位）；剥离副本原在 `_sources/critical/textfree/`，**2026-12-28 起明文已删**，归档于 `_sources/archive/derived-pdfs.tar`（tar 成员 `critical/textfree/<名>`，本地 gitignore；`--archive` 校验）；原始正本归档于 `_sources/archive/originals.tar`（成员为文件名；`--originals` 校验）；活动渲染正本在 `_sources/clean/`（58 本，ADR-0158）。
* 复现门禁：`cargo fmt --check`；`cargo clippy -p thorndike-core --all-targets --locked -- -D warnings -D unsafe_code`；`cargo test -p thorndike-core --locked`；`cargo deny check`；F4 边界核验（`witness check baseline/witnesses/textlayer/registry.json --archive _sources/archive/derived-pdfs.tar --originals _sources/archive/originals.tar`，2026-12-28 K3 并入，判据 0 error／0 warning）。

## 变更记录

* 2026-12-24：首版。按 `witness.rs` 实际行为落文（含 `notes` 字段、`garbage` 可带文本、`strip` 违例走退出 3、`project` 重复页号走退出 3）。新增两条加固并入本文：`check --textfree` 抽检（条 35、`E_WIT_RESIDUAL_TEXT`）、`project` 断页报 `E_WIT_PAGE_SEQ`（条 28）。已知边界 37–46 按实测照录，未修项不写成承诺。
* 2026-12-24（二次）：`check --textfree` 扩为**五类谓词**——新增 4 个错误码（`E_WIT_TEXTFREE_ANNOT`／`_EMBED`／`_ACTUALTEXT`／`_BOX`）与 1 个告警（`W_WIT_TEXTFREE_SCAN`）、`--original` 参数（须与 `--textfree` 同用）；条 5、6、7、12、35、36（②→并入例外、新增⑬）、38、46 相应改写。条数仍 47（不新增条，避免连带改号；新增内容并入条 35）。原条 35 的「只判抽得出非空文字」不再是完整口径。
* 2026-12-28（归档校验）：新增 `check --archive <tar>`（F4 收口，ADR-0155）：明文已归档时从 tar 流式校验 `textfree.sha256` 与成员存在性；补齐 `W_WIT_ARCHIVED` 告警条目；条 5、6、7、12、18、34、35、36、10 相应改写。条数仍 47。
* 2026-12-28（正本归档校验，ADR-0158）：新增 `check --originals <tar>`：正本归档后从平铺 tar 校验 `source.sha256`；`data` 增 `originals_verified`／`originals_archive`；条 5、6、7、12、34、36、10 相应改写。条数仍 47。
* 2026-12-28（K3 收口）：`witness check` 并入 F4 边界核验（`ren-wu-shu-001.md` F4 条、`tasks.md` F4 行）；§10 复现门禁补本命令；证据 `results/2026-12-28-k3-f4-witness-gate.md`。条数仍 47。
