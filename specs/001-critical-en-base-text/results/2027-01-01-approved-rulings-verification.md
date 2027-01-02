# 已批裁定勘误清单 7 条核准与落地报告（2027-01-01）

日期：2027-01-01 | 执行：主会话本人（未派发子代理） | 授权：用户 2026-12-30 Q3“B 的轻量版”（建清单并于 E0 前逐条核准）＋ 2027-01-01“复核后执行全部建议” | 基线：`HEAD` `c5b6b2b`（开工时与 `origin/main` 一致、工作树干净；工作中途有并发会话改动 `rules/reference/translation-methodology/**`，本批一律不触碰、不提交）

## 0 方向声明（`rules/08-intent-first.md` §1）

* **意图复述**：用户原话“复核后执行全部建议”（报告列出 7 条待核准勘误等未决项）。就本批而言，意图是把“已获用户批准但被怀疑有误的 7 条裁定”回到原书扫描页图，由当前模型亲眼核准印本读法，并按各条获批后续动作改正受控台账、`en/` 偏离与勘误登记，留可独立复算的凭证。
* **目标**：7 条全部取得二值核准结论（成立／有误／部分成立并精确修正）；`en/` 已知误读按两印共同读法或 D-16 重印默认改正且全部入分片勘误表；伪脚注 `fn7-2` 从有效台账与裁定结论中清除；历史原始轮次不被改写。
* **非目标**：不重转 p.1–11 全页（E0 范围）、不改写 r04–r06 原始轮次 JSON、不动 `zh/`／`ru/`／术语人名 TBX／`copy-registry.json`／SEP-CN、不推进任何翻译状态机节点、不把 L2–L4 等在途节点标完成。
* **验收判据（二值）**：① 7 条在 `2026-12-30-approved-rulings-errata-list.md` 状态均为“已核准（2027-01-01）”且各有 `resolution` 记录；② `thorndike errata check --shards` exit 0（预期 44 条）且 `errata render --merge --check` `matches:true`；③ `thorndike check pages`／`check transcription` exit 0；④ CI 口径 `markdownlint-cli2@0.25.0 --config .markdownlint-cli2.jsonc --no-globs "en/**/*.md"` exit 0（0 issue）；⑤ 所引裁片 PNG 的 SHA-256 与 `results/2027-01-01-approved-rulings-crops.json` 逐件一致；⑥ `git diff -- zh/` 为空且提交不含并发会话文件。
* **作废条件**：裁片坐标错页（页眉／页码与目标印刷页不符）、把 OCR 或文本层当读字依据、用脚本改原始轮次 JSON、静默改正 `en/` 而未入勘误表、混入并发会话改动。
* **约束与代价**：`state/` 下 PNG 不入库，故以“来源 PDF 哈希＋页序＋裁切框＋缩放＋输出 PNG 哈希”入库 JSON 保证重渲可复算；`state/` 损坏时重渲裁片可能因 PDF 解码器版本差异产生字节差，故同时登记来源 PDF 与渲染参数供像素比对。

## 0.1 标准筛查结论（`rules/08` §13，查 `rules/standards.json` 命中即引）

| 域 | 命中标准（版本钉） | 本任务适用条款／方式 | 结论 |
| -- | ------------------ | -------------------- | ---- |
| 字符编码与比较 | Unicode UAX #15（Unicode 18.0.0，C94）；ISO/IEC 10646:2020（C93，版本待核项沿用登记注） | 原书合字 `Æ`（U+00C6）／`æ`（U+00E6）为真实字母，**不以 NFKC 或兼容分解折叠成 `AE`／`Ae`**；拉丁变音符 `ü` 等保持 NFC 预组合；比较键 NFC 与原始串并存 | 适用；本次正是恢复被误拆／误替的合字码位，无新偏离 |
| 语言文字代码 | ISO 15924:2022（C62）；BCP 47（RFC 5646，C102） | 德／拉丁文书名文字仍为 `Latn`，语言标签沿用既有 `de`／`la`／`fr` 判断，不因合字码位改变文字分类 | 适用（元数据不变） |
| 记录与凭证 | ISO 15489-1:2016（记录管理）、GB/T 26162-2021；ISO 8601-1:2019／GB/T 7408.1-2023 | 前后哈希、时间 `2027-01-01`、不可改写原始轮次、`original_ruling` 留原值 | 适用（过程），无新偏离 |
| 机器可读存储 | ISO/IEC 21778:2017；JSON Schema 2020-12（契约 `contracts/errata-jsonl.md`） | 分片 JSONL 单行一 JSON，字段受 Schema 与 `errata.rs` 双重校验 | 适用，已机检验证 |
| 校勘与体例 | ISO 24229:2022（引文转写，登记参照）；TEI P5 v4.12.0（行业事实标准）；CY/T 266-2023（校对，参照）；CY/T 170-2019（表格，仅人读 `errata.md` 生成器体例参照） | 原文照录保留原拼写合字，不现代化为 `Ae`／`E`；人读勘误表由 `thorndike errata render --merge` 生成 | 参照，不宣称 ISO／国标合规 |
| 本阶段翻译标准 | ISO 17100／ISO 5060／GB/T 19363.1 | `zh/` 冻结、未翻译 | 不适用 |

## 1 取证方法与独立性保证

1. **渲染源**：`_sources/clean/<copy_id>.pdf`（ADR-0158 唯一活动渲染正本：无文字层、无水印；`clean/manifest.json` 记录 `kind` 为 `wmfree` 或 `textfree`）。因渲染源本身无文字层，**物理上不可能读取 PDF 文本层**。
2. **纯机械渲染**：仅用 PyMuPDF `page.get_pixmap(matrix=..., clip=..., alpha=False)` 把指定页区域渲染为 PNG，不调用 `get_text`、不运行任何 OCR／本地模型；个别行先用低倍整页图定位、再用行墨量阈值 `>=40` 的行投影与列投影求精确词墨块边界（纯像素计数，不识别字符内容，属 R-02 允许的机械操作）。
3. **放大方式**：局部字形放大一律采用 `PIL.Image.Resampling.NEAREST`（最近邻纯像素复制），无插值平滑、不引入新字形信息；关键判定（如 `²` vs `³`、逗号 vs 句点、`A` vs `Æ`、`ea` vs `æ`、`9` vs `0`）均在最近邻放大图上由主会话目视完成。
4. **两印核验**：所有拟写入 `en/` 的 `transcription_error` 均实际渲染并核对了 1923 初印（`vol1_1923_umich`）与 1929 订正二印（`vol1_1929_dli`）对应页，确认两印读法一致；两印不一致处（`1914.` vs `1914,`）改走 `printing_variant` 与 D-16 重印默认。
5. **哈希与重渲**：`results/2027-01-01-approved-rulings-crops.json` 收录 25 张正本裁片；本报告撰写前已程序化复算 25 件 PNG 实测 `sha256` 与清单登记 100% 一致，且 4 本活动渲染正本 PDF 实测 `sha256` 与 `_sources/clean/manifest.json` 登记 100% 一致。

## 2 七条核准结论速览

| 条目 | 印本真实读法（主会话直读） | 原裁定／原 `en/` 状态 | 核准结论 | 落地结果 |
| ---- | -------------------------- | --------------------- | -------- | -------- |
| R-01（p.7 `fn7-2`） | 单上标 `¹` 脚注跨左右栏；`The following later…` 为无编号缩进第二段，无 `²`（两印同） | 第三读裁 2 条（`fn7-1`＋`fn7-2`）；`en/` 与 `baseline/transcription/vol1/` 原本即单 `fn7-1` | **原裁定有误**（共同误读，r04 方向对、r05/r06 幻觉拆注误导第三读） | 删本地副本台账 `_sources/ocr/vol1_1923_umich/layout.jsonl` 的 `fn7-2`；更正第三读 `.md`/`.json` 并记共同误读；`en/` 无需改 |
| R-02（p.10 `² Budge…`） | `² Budge, pp. xi, 170-1.`（短横 `-`，`²` 后有空格）；页底原书自带 `¹`–`⁷` 共 7 条 | 原裁读法对，但“编号顺延”与“三轮均漏（暗含原稿缺注）”措辞有误 | **读法成立，措辞修正**；连带确认 `Holmes`（非 `Holmès`）、`Material,`（逗号非句点） | `en/` 原本就有 `fn10-2` 且 `Holmes`／`Material,` 对；改第三读措辞；新发现 `1914.`（初印）vs `1914,`（二印）异文按 D-16 改 `en/` 为 `1914,`（`E-1008`） |
| R-03（p.8 `Chaldean`） | `Chaldean`（`d` 后 `e`、`a`、`n` 各自独立，`ea` 非 `æ`） | 原裁 `Chaldean`，`en/` 一致 | **原裁定成立** | 无改动 |
| R-04（`Æ`／`æ` 合字） | p.7 `Ægypten`／`Ægypter`（`Æ` U+00C6）；p.10 `Ægypter`（`Æ`）；p.9 `Altægyptischen`（`æ` U+00E6）；p.11 `ægypt.`、`Palæopathology`（`æ`）；对照 `formulae` 确为 `ae` | `en/` 原 `Ägypten`／`Ägypter` 及连带 `Altägyptischen`、`Aegypter`、`aegypt.`、`Palaeopathology` 错；第三读 `Altaegypti`、`Aegypter` 把合字展开成 `Ae` | **原 `en/` 有误**；两印同读，逐处改正、不全局替换；清单“p.71”坐标系笔误（实为 p.7） | `en/01_Introduction.md` 精确改 6 词形，入分片 `E-1002`–`E-1007`（`transcription_error`）；更正第三读 2 项 |
| R-05（卷六 p.v） | `The Aristotelians:`（有 `s`；`vol6_arlima` 与 `vol6_1941_osu` 两本 1941 印本均确认） | `en/` 卷六漏 `s` 作 `The Aristotelian:` | **`en/` 有误** | `00_Front_Matter.md` 补 `s`（不动单数形容词），入 `errata-vol06` 首条 `E-6001` |
| R-06（p.12 `Havell`） | `E. B. Havell`；范围号 `232-3`、`vi-vii` 用短横 `-`（卷八 `25-27`、`363-68` 亦 `-`） | 旧预览 `F. B. Jevons` 已于 C-15 改 `E. B. Havell`；预览仍残留 `–` en dash | **C-15 改判成立**；残留 en dash 修正 | 本地 `preview_v1.md` 与 `preview_v8.md` 共 4 处 `–`→`-`；`trial-stones.md` 追加核准补记与断词表述澄清；`en/` 无 p.12 内容不改 |
| R-07（`29-51` vs `20-51`） | `pp. 29-51.`（第二位为长尾 `9`，与 `1891` 的 `9` 同形；两印同）；唯一位置在 p.7（scan 53）左栏 Groff 条 | 原裁 `29-51` 对；r04–r06 共读 `20-51`；清单位置栏混写“p.10／扫描页 53” | **原裁定成立**；澄清唯一位置为 p.7（p.10 无此串） | `en/` 第 69 行原本已是 `pp. 29-51.`，不改；第三读注记补位置澄清 |

## 3 补充发现与证据链说明

### 3.1 斜体 `Æ`／`æ` 合字是反复误读源（与 ADR-0149 既有教训同源）

* 斜体 `Æ` 的 `e` 部横画自 `A` 腰横右伸、右侧竖画不直达底线，导致两类误读：① 第三读与 r04／r06 把它展开为两个字母 `Ae`（`Aegypten`／`Aegypter`）；② 000 旧试点把它认成变音符 `Ä`（丢 `e` 加两点）或把小写 `æ` 认成 `ä`（`Altägyptischen`）。
* ADR-0149 背景已记 H1 时子代理曾把合字读作 `Aegypten` 无变音符的教训；本次以 4 倍最近邻放大、并与同页 `Alten` 单 `A` 对比后确认印本是 **`Æ`／`æ` 合字本身**。同书同时并存 `formulae`（分写 `ae`）、`Chaldean`（分写 `ea`）、`æsthetic`（`æ`）——证明 R-04“逐处核、不做全局替换”是完全必要的。

### 3.2 r04 `scan_0056` 漏注的精确机理与 088 T-2 对 V1.1 旧批的判据冲突（新发现，已登记待后续裁定）

* **r04 漏注机理**：`r04/scan_0056.json` 的 6 个脚注块文本依次为 `¹Brested…`、`²Budge, p. 4.`、`³Budge, pp. 67-70…`、`⁴Budge, pp. 27-28…`、`⁵From the abstract…`、`⁷See H. L. Lüring…`。即 r04 **整块漏掉印本 ²（`Budge, pp. xi, 170-1.`）**，把印本 ³–⁶ 顺次改标为 `²`–`⁵`，又把末条印字 `⁷` 原样读出，形成 `¹ ² ³ ⁴ ⁵ ⁷` 跳号；其 `layout.footnotes` 虽列 `fn10-1`–`fn10-7` 7 个 key，但列归属（`fn10-5` 标 `left,right` 等）与块数（6 块）自相矛盾，故触发 088 新增的 `E_ROUNDS_FN_SPLIT`。三轮在 `blocks` 层确实都漏了脚注 ² 块。
* **T-2 对 V1.1 旧批的追溯判红**：2027-01-01 对 `_sources/ocr/vol1_1923_umich/rounds` 实跑 `thorndike rounds check` 返回 **exit 1、`ok=false`**（`files=33`、`valid=33`、`statuses.ok=33`，`warnings` 33 条 `W_ROUNDS_PAGE_SIZE`）：
  * 33 件全报 `E_ROUNDS_META`：因 2026-12-29 生成的这批历史轮次各含 3 个 R-17 字段（`session_id`、`model`、`image_sha256`），触发 088 T-2（2026-12-31 落地）“凡含任一 R-17 字段即强制全套 `created_at`＋`output_sha256` 并验哈希”规则。这批文件并非 088 之后按 T-1 `rounds write` 写入，按“原始轮次不可改写”铁律**不得用脚本补写元数据**。
  * 另 1 条 `E_ROUNDS_FN_SPLIT` 即上述 r04 `scan_0056` 自带块数矛盾（12-29 原样留存至今，mtime 2026-12-29，非本次修改）。
* **影响与建议**：该红门不在 `check all`／`check repo` 内，故仓库聚合门禁不受影响；但它意味着 **V1.1 `vol1_1923_umich/rounds/` 33 件在当前工具判据下不能直接以“`rounds check` 全绿”放行入 E**。后续在 E0／V1.1 批次归并前须由用户或主会话在合规框架下裁定处置路径（二选一或组合：① 保留这 33 件为 12-29 用户已批历史批次的原始留痕，按已批第三读＋本次核准结论另建合规新轮次／正本台账；② 正式立项明确“088 前部分元数据批次”的迁移路径，但迁移只能用 Rust 工具重新生成带自算哈希的新批次记录而非篡改原件）。本批不擅自改写原件、不擅自放宽 T-2 门。**2027-01-02 追记（处置落定，ADR-0192）**：主会话按“用户或主会话在合规框架下裁定处置路径”授权采用①＋显式验收——33 件原件零改写；新增 `thorndike rounds check --acceptance`，以 `baseline/transcription/vol1/rounds-acceptance.json`（33 文件路径＋SHA-256＋逐码理由）将 `E_ROUNDS_META`（33）与 r04/scan_0056 的 `E_ROUNDS_FN_SPLIT`（1）降级为 `W_*_ACCEPTED`；不带清单仍 34 errors（默认不放宽），带清单 0 errors／34 降级、exit 0；E0 前按此命令验收。新批次仍须经 `rounds write` 写入完整 R-17。

### 3.3 未入库本地文件改动前后哈希（供本地复核）

| 文件（均不入 Git） | 改动内容 | 改前 SHA-256 | 改后 SHA-256 |
| ------------------ | -------- | ------------ | ------------ |
| `_sources/ocr/vol1_1923_umich/layout.jsonl` | scan 53 `footnotes` 去 `fn7-2` 只留 `fn7-1`；scan 53／55／56 `notes` 更正为核准读法 | `2584ac32c49891a520e30c4c4a5f7825492a5ad9aeaddb800ddc888cf9f06613` | `51695a40e3d5f4c4630537fd981c7ce2c50c652d58cdde848c7060b5128bcc94` |
| `_sources/ocr/vol1_1923_umich/pages.jsonl` | scan 53／55／56 `notes` 更正为核准读法（11 行、字段结构不变） | `fc985480c6fb017235436acd59f6803e32fcf5510b2e2a7de595af6b85450613` | `fdf0512dc3362c74b4d0fd661f25a0c321018d6876353d296ac39ce4f1f6c936` |
| `state/trial/preview_v1.md` | `pp. 232–3.`→`pp. 232-3.`、`pp. vi–vii.`→`pp. vi-vii.`（`E. B. Havell` 此前 C-15 已改，本次核正确） | `423cf91b58b92b7df14f244ea5cbd9443ac890cfa493216d6dc320f4f42d287d` | `6549c42d8a2fcbf6fc8e4ccf95da3cc8b0b060d657731cb7e9d98e1e7bafcee5` |
| `state/trial/preview_v8.md` | `25–27.`→`25-27.`、`363–68.`→`363-68.` | `32cfde6514f3ff8b3cd6884ffffb406329ab651945ad1e803291a960ca429184` | `2063fa16d12730498afbaa4341ec96c763fa8d2757bce44253543b09c64255e3` |

* 原始轮次保护证明：`_sources/ocr/vol1_1923_umich/rounds/r04`–`r06` 33 份 JSON 与 `baseline/transcription/vol1/md-draft/` 下 33 份轮次 `.md` **零写入**（`md-draft` 的 `git diff` 为空）。`_sources/ocr/vol1_1923_umich/rounds-pilot-convention-drift/` 亦未动。

## 4 入 Git 文件清单（本批）

1. `en/Volume_I_The_First_Thirteen_Centuries_of_Our_Era/01_Introduction.md`：6 处合字词形 + `1914, 34 pp.`（全部对应 `E-1002`–`E-1008`）。
2. `en/Volume_VI_The_Sixteenth_Century/00_Front_Matter.md`：唯一处 `The Aristotelians:`（对应 `E-6001`）。
3. `baseline/errata/shards/errata-vol01.jsonl`（+7 条）、`errata-vol06.jsonl`（+1 条）与 `baseline/errata/README.md` 进度句；`baseline/errata/errata.jsonl`、`errata.md` 由 `thorndike errata render --merge` 装配（36→44 条），未手改。
4. `specs/001-critical-en-base-text/results/001-lane-V1.1/2026-12-29-b0-third-read-adjudication.{md,json}`：`ruling` 更正 5 处、保留 `original_ruling`、补 `post_ratification_corrections` 与共同误读 §3；`2026-12-29-batch-B0-aggregate.json` 作为 12-29 时点快照**未改**。
5. `specs/001-critical-en-base-text/results/2026-12-30-approved-rulings-errata-list.md`（7 条状态改“已核准（2027-01-01）”＋完整 `resolution` 节）、`results/2026-12-18-trial-stones.md`（2027-01-01 核准补记）、`results/2027-01-01-approved-rulings-crops.json`（25 裁片哈希清单）、本报告及 `execution-log.md` 追加条。

## 5 门禁实测记录

| 检查命令 | 实测结果 |
| -------- | -------- |
| `target/release/thorndike.exe --json check all` | **exit 0，`ok: true`，0 error**；告警 2 条均为非阻断：`W_TR_LEDGER_PRE_EN`（卷四 p.261 预转写台账预期告警）与 `W_TB_SYNC_UPSTREAM_AHEAD`（SEP-CN 上游术语库有新提交提示，不属本批范围，未拉取上游以免触碰 TBX／同步清单） |
| `thorndike --json errata check`／`errata check --shards`／`errata render --check`／`errata render --merge --check` | **四路全部 exit 0**；分片 8／记录 **44**（新增 8 条）；`schema_checks: 7`；merge `matches: true` |
| `thorndike --json check pages` | exit 0（`en_files: 347`、`markers: 17`、`translated_markers: 0`） |
| `thorndike --json check transcription` | exit 0（`ledger_entries: 24`、`footnote_refs: 36`／`defs: 36`；仅预期告警 `W_TR_LEDGER_PRE_EN`） |
| `bun x markdownlint-cli2@0.25.0 --config .markdownlint-cli2.jsonc --no-globs "en/**/*.md"` | **exit 0，`Summary: 0 issues in 0 files`（Linting 346 文件）**——与 CI 硬门同版本同命令 |
| `markdownlint-cli2@0.25.0` 定点只读（本批改动／新增的 6 份 `.md`：两个勘误 README/生成册、四份结果文档） | **exit 0，`Summary: 0 issues`**（在 `.markdownlint-cli2.jsonc` `MD060 compact＋aligned_delimiter` 规则面下零告警） |
| 25 件正本裁片 PNG SHA-256 复算 vs `results/2027-01-01-approved-rulings-crops.json` | 25/25 一致，0 失配；4 本 `_sources/clean` 活动正本哈希与 `clean/manifest.json` 一致 |
| `git diff -- zh/`、`git diff` 于 `baseline/transcription/vol1/md-draft/` 与轮次 JSON | 均为空（`zh/` 与全部原始轮次、轮次稿零改动） |
