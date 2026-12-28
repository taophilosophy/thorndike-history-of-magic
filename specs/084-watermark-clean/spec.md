# 规格：扫描件水印的文件层清洗（W 组）

**Spec ID**：`084-watermark-clean`｜**日期**：2026-12-26｜**状态**：**已完成（2026-12-28 复验收口）**（阶段 0–3 已批，2026-12-26 用户四项裁定；终验证据 `results/2026-12-28-overlap-fix-acceptance.md`）

## 0 方向声明

| 字段 | 内容 |
| ---- | ---- |
| 意图复述 | 用户原话：**“对所有 PDF 进行分析，目的：清洗水印：其每页底部都标记的 digitized by google 或者 original form UNIVERSITY OF XX（具体学校），能否进行 PDF 文件层的清理而非直接的裁剪。联网查询”**（2026-12-26 00:33）。范围经用户 02:08 亲自收窄为**58 本唯一登记扫描件**。转述：用 PDF 文件层手段（对象剥离／图像流样本改写），而不是屏幕裁剪或掩码遮盖，把每页底部的 Google 数字化水印从 58 本登记扫描件中真正移除，且页框、书签、文本层、渲染像素守恒。 |
| 目标 | ①58 本逐页水印载体普查台账（已完成，见 §1）；②纯 Rust 清洗工具（禁 `unsafe`），对四类载体分别处置并留旁车清单；③清洗副本落 `_sources/critical/wmfree/`（不入库、不外发），作为原文转写的唯一渲染源；④逐本独立复算与取证级验收（物理删除、零像素回归、文本层不变）。 |
| 非目标 | 不裁剪、不涂白、不用 `/Redact` 注释、不加 `/Watermark` 注释、不用 OCG 隐藏；不改 `en/`、`zh/`、`baseline/transcription/`、`baseline/sources.json`、`baseline/alt-sources.json`；不重排或重编码非水印图像；不追查仓储内派生 PDF（textfree／wcheck／specs 暂存件）与 ABBYY／电子书参考件；不把清洗图像入库或外发。 |
| 验收判据 | 见 §4：逐本页数／页框／旋转／书签／元数据守恒；水印容器物理删除且原始码流在全文检索为假；水印框外 150 dpi 渲染 0 像素差；Xpdf `pdftotext -layout` 逐字节相同；幂等（二次清洗空 diff）。 |
| 作废条件 | ①任一真实页试金石出现水印框外像素改动、文本层变化或页数／书签变化即停该本；②发现某类载体无法在不损伤原件的前提下清除（如叠印在不可分离的灰阶照片上）即改判该本为 `non_cleanable`，不硬清；③若后续查明 Google 图像不可再处理（条款解释变化），本规格整体作废，只保留普查台账。 |
| 约束与代价 | 清洗副本体积约 1.5 GB 量级，占本地磁盘；计算代价为 58 本全量写盘＋逐本复算（预估 2–4 小时）；成品不可入库（体积与再分发条款双重限制）；W 组与 001 的 B lane 存在渲染源依赖顺序，须先清后读。 |
| 适用规范基线 | ISO 32000-2:2020（PDF 2.0）§7.5.6／§7.5.7／§7.7.3.3／§7.8.2／§7.8.3／§8.9／§8.10／§8.11／§12.5.6／§14.6／§14.8.2.2.2，Table 31／34／87／93／144／193／194／195／363／385（经 PDF Association 勘误索引与 `pdf-raku` 结构库逐条核实）；ISO 32000-1:2008 §12.5.6.23／Table 192（Redact，含“图像像素必须销毁，禁止仅用裁剪或图像掩码遮盖”原文）；HathiTrust Access & Use Policy（2026-12-03 快照，Google 图像与 OCR 不再托管、不再分发、不作商业用途；转写／翻译文本无限制）；`rules/05/rust-engineering.md` R4.2（禁 `unsafe`）、R8.4（禁新增 Python 工具）；`rules/08-intent-first.md` §10／§14。 |

## 1 背景与问题

2026-12-26 00:33–09:45 的 WorkBuddy AI 会话（`~/.workbuddy-ai/projects/C-Users-ykla-…/529a1ad1-….jsonl`）已完成普查，产物在 `state/wm-audit-2026-12-26/`（gitignore）。本轮（ZCode）复核了台账、核对图与 Rust 概念验证，结论如下。

**范围**：8 底本（`baseline/sources.json`）＋50 对校（`baseline/alt-sources.json`），58 本、49,859 页。

**逐页普查**（`summary58_per_pdf.json`，合计＝49,859 页）：

| 载体类别 | 页数 | 本数 | 判定 | 处置 |
| ---- | ---- | ---- | ---- | ---- |
| `mrc_jpx`（IA／Lura 双层 MRC） | 29,863 | 34 | 抽样未见水印 | 全量补扫确认 → 预期零改动 |
| `b1_img`（单主图、底带未测得灰阶水印） | 10,506 | 22 | **混合类**：内含 bedrosian 对象水印 1,910 页、PDFKit 数字封面／书票、DLI／IGNCA／ABBYY 干净页 | 按本下钻分类 |
| `g_wm151`（灰阶油墨众数 C=151） | 9,460 | 11 | 烘焙水印 | 模板配准＋逐页反解 |
| `g_other`（深色封面／照片底） | 17 | 7 | 烘焙水印（反白） | 同上，单独验收 |
| `g_wm_otherC`（书票／浅色页） | 11 | 9 | 烘焙水印 | 同上 |
| `nmain_0`（无主图） | 2 | 2 | 宣传页 | 零改动 |

**最终分类（58 本不重不漏）**：

* **烘焙 11 本／9,506 页**——PDFKit／Quartz 重包件，含**底本卷 I、III、V、VI、VII、VIII 六本**与对校 5 本。水印为 `Digitized by Google` ＋ `Original from UNIVERSITY OF MICHIGAN`（卷 I／VI）或 `THE OHIO STATE UNIVERSITY`（卷 III／V／VII／VIII）；封面为反白水印，压在深色布面上。
* **独立对象 2 本／1,910 页**——bedrosian，内容流 `/Wm Do` ＋ 1034×204 图像 ＋ 显式 `/Mask` 遮罩。
* **MRC 34 本／29,863 页**——IA／Lura，背景层＋前景层＋1-bit JBIG2 `/SMask`。
* **单图无字 1,914 页**——DLI 4 本、IGNCA 6 本、ABBYY 对开 1 本。

**对象级形态全 0**：OCG `/OCProperties` 0/58、`/OC … BDC` 0、`/Watermark` 注释 0（仅 2 本 bedrosian 各 1 条 `/Link` 外链注记）、内容流 `/Watermark` 标记 0；页底文本层关键词命中全库仅 1 页且为原书正文（`pcls` 台账 `bottom_text_hits`）。

**已完成证据**：

1. 全量页扫描 49,859/49,859 页、1,502 秒、`bad=0`（`census58_final.jsonl`，两轮补扫修 `get_xobjects()` 4 元组误取与 Pillow OpenJPEG `broken data stream`，后者回退 MuPDF `Pixmap` 并记 `bg_dec_mode`）。
2. 纯 Rust 概念验证（`state/wm-audit-2026-12-26/rust-poc/`，lopdf 0.48，`#![forbid(unsafe_code)]`）：两本 bedrosian `strip` 后页数 868／1,044 不变、1,867 页去除 `/Wm Do`、页框与书签逐项一致、150 dpi 43 抽样页水印框外 0 像素差、Xpdf 逐字节相同、水印及遮罩原始码流在新文件全文检索为 `False`、水印字典 2→0（`verify_rust_poc.json`）。
3. 目视核对 19 张新鲜底带拼图（`verify_sheets/sheet2_01..19`）：MRC／DLI／IGNCA／对开抽样页无 Google 水印（底带只有原书页码、书脊签名如 `10 9 8 7`）；PDFKit 六本底本全部页面（封面、书票、正文、封底）带水印，含压在灰阶照片与书票图案上的情形。

**问题清单**：①烘焙类无验证过的清洗方法——灰阶闭式模型（白页油墨众数 C=151：`v<151` 判黑、`v>151` 判白、`v=151` 邻域插值）识别不了原纯黑 0 的 “Google” 字芯；②Rust `replace-image` 从未在真实烘焙页上跑过；③MRC 遮罩层仅每本抽样 80 页；④全部产物在 gitignore 目录、无规格、无 ADR、无提交；⑤15 个 Python 探针（`script/wmprobe/`）与 R8.4 冲突，最终实现须 Rust。

## 2 需求

### 2.1 功能要求

| 编号 | 要求 | 验收方法 |
| ---- | ---- | ---- |
| FR-01 | 应提供纯 Rust 清洗入口 `thorndike wm`，子命令至少含 `census`（普查／补扫）、`clean`（清洗）、`verify`（复算）、`extract`（水印模板抽取）；crate 级 `#![forbid(unsafe_code)]`。 | `cargo clippy --all-targets --locked -- -D warnings -D unsafe_code` 零告警；`thorndike --help` 列出子命令。 |
| FR-02 | `wm clean --kind object` 应只删内容流中定位到的水印 `Do` 算子与资源字典项，并全量重写（`prune_objects`，不保留增量链）；页框、图形状态配对、书签、元数据不动。 | 对两本 bedrosian 复算：`/Wm` 资源键 0 页、`/Wm Do` 0 页、页数／页框／书签一致。 |
| FR-03 | `wm clean --kind baked` 应逐页读取主图样本（须反演 `/DecodeParms /Predictor 10–15`），按合成方程 `v = b*(1-α) + 151*α`（`b∈{0,255}`）逐像素反解底带：`v<151→b=0`、`v>151→b=255`、`v=151→邻域投票多数决；**水印另含 “Google” 字标（黑色油墨，观测值域 9..255；标准尺度 356×121 px、墨色 min 49，放大变体 446×152 px、墨色 min 9，全量实测 108 页），字标区内改用阈值 9**（字标区：水平 0.25–0.45×页宽、距底 ≤220 px）：区内 `v≥9→255`、`v<9→0`；区外仍用 151 判据。写回时重编码预测器并清空 `/DecodeParms`，保持 `Width`／`Height`／`ColorSpace`／`BitsPerComponent` 不变。**不修改任何原有 0／255 像素，不修改底带外像素**。 | ≥3 真实页试金石（含 1 灰阶照片页、1 深色封面页、1 反白水印页）：原 0／255 像素改动数＝0，水印框外改动＝0，清洗后非二值残留＝0，**字标区内无深色残留（区内清洗后 `<151` 像素不多于源中 `<9` 像素）**。 |
| FR-04 | 无法无损分离的页（水印压在不透明灰阶照片／图案上；或水印/字标压在深色内容上、反解后会在深色区留下白色字形残痕——以字标区深色掩码 `<9` 的半径 20 px 方形闭运算检出 `>0` 个被包围的非二值像素为判据）应标 `non_cleanable` 并跳过，不硬清、不近似，台账逐页登记理由。 | 台账 `non_cleanable` 页与目视核对一致；报告单列；`wm verify` 逐页确认不可清洗页主图像素未被改动。 |
| FR-05 | `wm census --kind mrc` 应对 34 本 MRC 全量解码 `/SMask` 与前景层（不再抽样），任一层检出即标阳性。 | 34 本 × 全部页 `sm_done=true`、`fg_sampled=true`；`bg_dec_mode` 逐页登记。 |
| FR-06 | 应输出旁车清单：源路径与 SHA-256、清洗输出 SHA-256、逐页改动统计、载体类别、`non_cleanable` 页清单、工具版本与 `rustc -V`。 | 清单文件逐本存在，哈希可独立复算一致。 |
| FR-07 | `wm verify` 应做四项独立复算：页数／页框／旋转／书签、150 dpi 渲染像素差（框外）、Xpdf `pdftotext -layout` 逐字节、原始码流全文检索；另做幂等复算。 | 四项全绿；二次 `clean` 对已清洗件输出空 diff 或显式“已无载体”。 |
| FR-08 | 清洗副本应落 `_sources/critical/wmfree/`，`census`／`clean`／`verify` 应拒绝写入源文件所在目录之外的白名单路径。 | `git status` 不显示 `wmfree/`（gitignore）；越界路径返回 `E_DATA` 退 3。 |

### 2.2 非功能要求

| 编号 | 要求 | 验收方法 |
| ---- | ---- | ---- |
| NFR-01 | 全过程只读原件；输出另存；原子写。 | 源文件 mtime／SHA-256 前后一致。 |
| NFR-02 | 并发：58 本按本并行，单本内页级并行；不得让内存峰值超单本图像尺寸的若干倍。 | 峰值内存记录；无 OOM。 |
| NFR-03 | 可复现：同 `rustc` 版本、同输入，清洗输出字节一致。 | 两次净跑 SHA-256 相同。 |
| NFR-04 | 长时任务须可中断续跑（按本粒度断点），失败显式化（宪法第五条）。 | 中断后重跑只补未完成本；失败页登记不得静默。 |

## 3 标准与规范基线

| 领域 | 标准／规范（版本） | 条款／要点 | 本规格落地 | 适用判定 |
| ---- | ---- | ---- | ---- | ---- |
| PDF 结构与图像 | ISO 32000-2:2020 | Table 31 页面对象、Table 34 资源字典、Table 87 图像字典、Table 93 表单字典、Table 144 软掩码；§7.8.2／§7.8.3 XObject 与图像 | `wm clean` 只动 `/XObject` 资源项与内容流 `Do`；图像流样本改写保 Width／Height／ColorSpace／BitsPerComponent／Decode | 适用 |
| PDF 注释与水印 | ISO 32000-2:2020 | Table 193 Watermark、Table 194 FixedPrint、Table 195 Redact；§12.5.6 | 明确**不用**注释形态；若发现既有 `/Watermark` 注释须登记而不删 | 参照（禁用项） |
| 涂黑语义 | ISO 32000-1:2008 | §12.5.6.23／Table 192：图像像素必须销毁，禁止仅用裁剪或图像掩码遮盖 | 清洗必须物理删除码流，不得用遮盖／掩码／裁剪 | 适用（作为“不算清洗”的判据） |
| 可选内容 | ISO 32000-2:2020 | §8.11 OCG／OCMD | 全库 `/OCProperties` 0；不引入 OCG 隐藏水印 | 参照 |
| 增量更新与线性化 | ISO 32000-2:2020 | §7.5.6 交叉引用表、§7.5.7 增量更新 | 清洗全量重写、`trailer.remove(b"Prev")`，不保留旧增量 | 适用 |
| 数字化图像使用 | HathiTrust Access & Use Policy（2026-12-03 快照） | Google 图像与 OCR 不再托管、不再分发、不作商业用途；转写／翻译文本无限制；建议 `courtesy of HathiTrust` 引注 | 清洗副本不入库、不外发；`RIGHTS.md` 与旁车清单记来源链 | 适用（约束） |
| Rust 工程 | `rules/05/rust-engineering.md` | R4.2 禁 `unsafe`；R8.4 禁新增 Python 工具；R10.2 新工具 ≥3 件试金石 | `#![forbid(unsafe_code)]`；工具落 `thorndike-core`；试金石先于全量 | 适用 |

## 4 验收判据（二值）

| 判据 | 条件 | 证据 |
| ---- | ---- | ---- |
| AC-01 普查完备 | `wm census` 对 58 本输出 49,859 行唯一页、`bad=0`；逐本合计与 `summary58_per_pdf.json` 一致 | `results/084-census.md` ＋ 台账文件 |
| AC-02 对象类零残留 | 2 本 bedrosian：`/Wm` 资源键 0 页、`/Wm Do` 0 页、水印图像与遮罩 xref 0、原始码流全文检索 `False` | `results/084-verify-bedrosian.md` |
| AC-03 烘焙类零回归 | ≥3 真实页试金石原 0／255 像素改动 0、框外改动 0、非二值残留 0、字标区内无深色残留（区内清洗后 `<151` 像素不多于源中 `<9` 像素）；全量烘焙 9,506 页逐页统计同一判据 | `results/084-verify-baked.md` ＋ 旁车清单 |
| AC-04 非清洗页显式 | `non_cleanable` 页清单逐页有理由与目视图链接 | 台账列 |
| AC-05 守恒 | 全 58 本：页数、页框、旋转、书签、Info 元数据与源一致 | `results/084-verify-conservation.md` |
| AC-06 文本层不变 | 全 58 本：Xpdf 4.06 `pdftotext -enc UTF-8 -layout` 输出与源逐字节相同 | 同上 |
| AC-07 MRC 全量 | 34 本全部页 `sm_done`、`fg_sampled` 为真；阳性页全部登记 | `results/084-census-mrc.md` |
| AC-08 幂等 | 对已清洗件二次 `wm clean` 输出空 diff 或显式“已无载体” | `results/084-idempotence.md` |
| AC-09 门禁 | `fmt`／`clippy -D warnings -D unsafe_code`／`test`／`deny`／`check repo` 全绿；`git ls-files '*.pdf'`＝0 | CI 与本地日志 |

## 5 假设、依赖与风险

* **假设 [须先验证]**：①PDFKit 重包件的页面图像确实由同一 wm 模板以固定灰阶油墨合成，跨馆、跨卷尺度一致（首步以 ≥3 页试金石验证）；②MRC 全量补扫预计零阳性（若出现阳性，须另立处置条款，不得临时扩权）。
* **依赖**：`lopdf 0.48`（已在本地缓存，`rust-version = 1.88`，当前 `rustc 1.100.1` 满足）；Xpdf 4.06 `pdftotext`（本机实测版本）；MuPDF（仅作独立复算参照，不作实现依赖）。
* **风险与缓解**：①烘焙分离不可行 → 标 `non_cleanable`，不硬清；②全量写盘占用磁盘 → 先估算 1.5 GB 余量，按本断点；③复算与清洗同源引擎会掩盖缺陷 → 复算用 MuPDF／Xpdf 独立引擎；④清洗件被误入库 → `.gitignore` 与 `check junk` 的 `.pdf` 谓词双重防护。

## 6 作废与重评条件

1. 任一真实页试金石出现框外像素改动或文本层变化，本规格的烘焙类算法作废，回到 §2.1 FR-04 的 `non_cleanable` 口径。
2. 若对 HathiTrust 条款的解释变化（如允许再分发清洗图像），或若用户改判清洗副本可入库，§0 约束与 §2.2 NFR-01 须重评后改版。
3. 若 001 的 B lane 改用未清洗渲染源，本规格与 001 的渲染源条款须同步改判。

## 7 证据与关联

* 关联 ADR：ADR-0155（本规格决策）；ADR-0150（见证与唯一渲染源，本规格清洗副本扩展其渲染源定义）；ADR-0145（文字基准，不改）。
* 关联规格：`specs/001-critical-en-base-text/`（B lane 渲染源）；`specs/083-full-audit-and-remediation/`（门禁与覆盖率口径）。
* 证据落点：`results/`、`execution-log.md`；上游普查产物 `state/wm-audit-2026-12-26/`（不入库，按本规格 AC-01 复算后可弃）。
