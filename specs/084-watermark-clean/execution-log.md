# 执行日志：扫描件水印的文件层清洗（W 组）

> 只追加，不改写历史。每条记：日期、动作、产出、验收结果、阻塞。

## 2026-12-26

* 复核 WorkBuddy AI 会话（00:33–09:45）与上游普查产物 `state/wm-audit-2026-12-26/`：49,859 页台账 `bad=0`；四类载体页数与逐本分类复核一致（合计＝49,859）。
* ZCode 独立目视复核 8 张核对图（`sheet2_01–03`、`sheet2_15–19`）：MRC／DLI／IGNCA／对开抽样页无 Google 水印；PDFKit 六本底本全部页面带水印（含反白封面与灰阶书票页）。结论与上游 07:42–08:12 记录一致。
* 联网核实 HathiTrust Access & Use Policy 原文（2026-12-03 快照）：Google 请求图像与 OCR 不再托管／不再分发／不作商业用途；转写／翻译文本无限制。
* 用户四项裁定（2026-12-26）：①新建 `specs/084` ＋ ADR-0155；②烘焙类用 bedrosian `/Wm` 模板配准＋逐页反解；③MRC 全量补扫 `SMask`＋前景层；④清洗副本落 `_sources/critical/wmfree/`、仅本地转写渲染源。
* 产出：`specs/084-watermark-clean/spec.md`、`plan.md`、`tasks.md`、本日志；`rules/adr/0155-扫描件水印的文件层清洗.md`。
* 状态：阶段 0 执行中（T-01 done、T-02 pending 索引）；阶段 1–6 待执行。

### 2026-12-26 追加：归档与渲染源链裁定

* 用户裁定（本轮问答）：
  1. 归档范围＝**只归档派生件，原件 58 本保持明文**（`check sources` 逐本核 SHA-256，压了门禁就断）。
  2. 压缩方式＝**直接 `tar` 不压缩**（实测 `xz -1` 对已压缩 PDF 只到 64.7%、4.3 MiB/s，11 GiB 需 45 分钟，不值）。
  3. 归档后**删明文＋留 README 说明页＋登记 layout**。
  4. `textfree` 处置＝删明文，改 `witness check` 支持从 tar 校验。
  5. 最终渲染源＝**对 `textfree` 清洗得 `wmfree`**（`wmfree` 同时无文字层、无水印）。
* 已完成：`state/archive-2026-12-26/derived-pdfs.tar`（5.935 GiB，sha256 `8c05a079ec18207af8e87eaf521381f3ca57488f38a5833eee273ef893d7f6f8`）含 `critical/textfree`、`critical/wcheck`、`reference`、`witnesses` 共 101 个 PDF；解包比对 **101/101 哈希逐字节一致**。
* **实测更正**：`wcheck/stage` 的 45 个 PDF 与 `textfree` 是**同一 inode 的硬链接**（49 唯一 inode／95 路径），删 `wcheck` 只回收 0.5 MB，不是 5.35 GiB。真正可回收的 5.8 GiB 全在 `textfree`。
* **新发现（阻塞点）**：`baseline/witnesses/textlayer/registry.json`（入库）46 条登记 `_sources/critical/textfree/*.pdf`，`thorndike witness check` 逐本校验存在与 SHA-256（`E_WIT_FILE`／`E_WIT_SHA`）；删明文必先改该门禁。未登记仅 3 本：`vol1_1929_dli`、`vol2_1929_arlima`、`vol6_1941_ignca38123`（无文本层，`strip=no-op`）。
* **执行顺序（因 5 号裁定而调整）**：①归档（已完成）→ ②`textfree` 明文暂留 → ③实现 `wm` 工具 → ④对 `textfree` 清洗得 `wmfree` → ⑤验证 `wmfree` → ⑥删 `textfree` 明文并改 `witness check`。任一步失败可退回。
* 范围随之收窄：`wm clean` 的输入由“58 本原件”改为“46 本 `textfree` 剥离副本＋若需 3 本 no-op 走原件”，原件保持只读不写。

### 2026-12-26 归档执行结果

* 归档包：`state/archive-2026-12-26/derived-pdfs.tar`，6,372,208,640 B（5.935 GiB），sha256 `8c05a079ec18207af8e87eaf521381f3ca57488f38a5833eee273ef893d7f6f8`；成员 101 PDF；逐件哈希 `derived-pdfs.sha256`；解包比对 101/101 一致后已删临时解包目录。
* 已删明文：`_sources/critical/wcheck/`（回收 0.5 MB 实测）、`_sources/reference/abbyy/*.pdf`（171 MB）、`_sources/witnesses/ebook/*.pdf`。
* 保留明文：`_sources/critical/textfree/*.pdf`（49 本、5.8 GiB，待 `wmfree` 验收后再删）、`_sources/critical/textlayer_a`／`textlayer_b`（230 MB）、58 本原件（`_sources/*.pdf` 8 本＋`_sources/alt/**` 50 本，`check sources` 依赖）。
* 说明页：`_sources/README.md` 增「派生件已归档」节（含归档包哈希、取回命令、已删／保留对照）。该文件被 `.gitignore` 覆盖，仅作本地防误读提示。
* **既有缺陷登记（非本批引入）**：`thorndike witness check` 要求 registry 顶层 `textfree_dir` 字段，但入库的 `baseline/witnesses/textlayer/registry.json` 自 `0d6a306` 起就没有该字段，实测报 `缺字符串字段 textfree_dir`。该项检查从未真正跑绿。修法二选一：补 registry 字段，或改 `witness check` 使该字段可选（需 ADR 留痕）。待后续处置，不在本批擅改。

### 2026-12-26 T-10／T-20 工具落地与对象类试金石（AC-02 达成）

* `thorndike wm` 四子命令落地于 `thorndike-core/src/wm.rs`（`census`／`extract`／`clean`／`verify`），`#![forbid(unsafe_code)]` 随 crate 生效；`cargo build` 零警告；单测 **12 项全过**（指纹接受与拒绝、`Do` 精确删、无命中不动作、清洗保页、verify 双态、拒覆盖源、baked 未实现、未知类别、census 台账、模板清单、坏 PDF）。
* 对象类真实试金石（输入为 `textfree` 副本，原件未动）：

| 本 | 页 | pages_changed | do_ops_removed | 水印图对象（源→清洗后） | 文本层 |
| -- | -- | -- | -- | -- | -- |
| 卷 I `vol1_1923_bedrosian` | 868 | 867 | 867 | 2 → **0** | 逐字节相同 |
| 卷 II `vol2_1923_bedrosian` | 1,044 | 1,043 | 1,043 | 2 → **0** | 逐字节相同 |

  * 两本 `verify` 均：页数守恒、`boxes_preserved=true`、`residual_wm_do_pages=0`、`watermark_image_objects_left=0`。
  * 独立复算（PyMuPDF 2.2，非本仓工具）逐页 `extract_image` 复核：卷 I 源 1,735 图／867 个 1034×204 → 清洗后 868 图／**0** 个；卷 II 2,087／1,043 → 1,044／**0**。正文图像一张不少（1735−867＝868、2087−1043＝1044 精确对上）。

* **重要缺陷与修复（独立复算发现，自检漏报）**：首版 `clean_object` 只改页面直属 `Resources`，而 bedrosian 的 `Resources` 继承自 Pages 父节点且被多页共享，故内容流 `Do` 虽已删、**水印图像对象仍存活**（复算实测源 1,734 → 清洗后仍 867 个）。改为**写时复制**：为每页构造独立 `Resources` 副本（复制出的 XObject 子字典剔除水印项）后挂回该页，父链与兄弟页不受影响；`verify` 增设全文件对象扫描硬判据 `watermark_image_objects_left==0`。
  * 教训：`prune_objects` 返回空列表即为“对象未被真正切断”的信号，应作实现自检项；页面级资源视图不足以证对象已删。

### 2026-12-26 工具链阻塞（非本批引入）

* 另一会话写入的未跟踪 `.cargo/config.toml`（mtime 15:50，文首标注 ADR-0156）把 gnullvm 链接器指向 `x86_64-w64-mingw32-clang`（llvm-mingw 驱动），本机未装，导致**全仓编译失败**；其中 `-C linker-features=+lld` 为 nightly 专属，stable 直接报错。本机可用为 `clang`＋`lld`＋工具链自带 `rust-lld`。
* 规避：构建时以 `CARGO_TARGET_X86_64_PC_WINDOWS_GNULLVM_LINKER=rust-lld` 覆盖，不修改他人未提交文件。该项须由 ADR-0156 会话自行收口。

### 2026-12-26 烘焙类尺度实测与算法定型

* 用户三项裁定：①尺度处理＝「先实测再逐本自建模板」；②反解数学＝逐像素解合成方程；③`v=151` 奇异点＝邻域投票多数决；不可分离页标 `non_cleanable` 跳过。
* 实测（`state/wm-084/probe_scale.py`、`probe_ink.py`，卷 I `vol1_1923_umich`）：

| 页 | 页图 | 水印像素数 | 水印框 w×h | 底带非二值 |
| -- | -- | -- | -- | -- |
| p1 封面 | 1883×2740 | 1,728 | 1078×50 | 412,377（灰阶 13/14/15） |
| p2 书票 | 1616×2602 | 2,717 | 1544×206 | 180,618（含照片） |
| p10 正文 | 3198×5122 | **10,618** | 1922×120 | 30,909 |
| p500 正文 | 3156×5104 | **10,618** | 1906×120 | 30,909 |
| p886 封底 | 3358×5130 | **10,618** | 1986×120 | 30,909 |

  * **正文页水印像素数恒为 10,618**、字高恒 120 px、宽度约页宽 0.60 → 字模固定、随页宽等比缩放，**与 bedrosian 的 1034×204 完全不同，不可直接套用**。
  * 底带像素分布：`v=151` 10,341（33%）、`v=250…254` 抗锯齿、`v=161/181` 过渡值，共 206 个唯一值。
  * **封面/书票页水印框内无任何纯黑/纯白像素**（p1 全为 13/14/15 连续灰阶；p2 含照片与图案）→ 不可分离，属 `non_cleanable`。
* **算法定型（重大简化）**：合成方程 `v = b*(1-α) + 151*α`（b∈{0,255}）逐像素独立可解——
  `v<151 → b=0`；`v>151 → b=255`；`v=151 → 邻域投票`。**正文页无需模板配准**。
  Python oracle（`probe_solve.py`）在 p10/p500 实测：原 0 改动 **0**、原 255 改动 **0**、残留非二值 **0**、奇异点 10,341 全部经邻域投票解决、失败 0。
* **关键工程陷阱（写入 ADR 与实现）**：PDFKit 扫描件图像带 `/DecodeParms /Predictor 15`（PNG 最优预测）。`lopdf` 的 `decompressed_content` **只做 Flate 解压、不应用预测器**，直接读会得到预测残差流——首版实测非二值像素从 30,909 掉到 **3**，导致 886 页全被判 `non_cleanable`。已补纯 Rust PNG 预测器反演（`Predictor 10–15`、单通道 8 位、5 种行滤波）与写回重编码（`Up` 型，同步清空 `/DecodeParms`）；单测 `predictor_roundtrip_up_filter`／`paeth_matches_png_reference` 覆盖。
* `wm` 单测累计 **20 项全过**（新增烘焙判定 3 项、反解 2 项、预测器 3 项）。

### 2026-12-26 烘焙类卷 I 实跑与第二个独立复算缺陷

* 首跑（预测器修复后）：886 页中 **884 页清洗、2 页 `non_cleanable`**（p1/p2 为 `DCTDecode`/`DeviceRGB` 的 JPEG 封面与书票），非二值像素 27,323,556 → **0**，5 分 08 秒；p10/p500/p886 逐页统计与 Python oracle 完全一致（low 6,999／high 13,569／singular 10,341／vote_failed 0）。
* **第二个独立复算缺陷（自检再次漏报）**：把 `/DecodeParms` 设为 `Null` 的同时，写回的却是**带 PNG 预测前缀**的数据（首字节 2＝Up 滤波标记、长度多出 5,122 行字节）。读取端对无 `/DecodeParms` 的流按原样解释，导致整页错位——独立复算实测底带外 **13–14 百万像素差异**。
  * 修复：写回**已反演、未预测**的原始样本，并同步清空 `/DecodeParms`。移除已无用的 `reencode_with_predictor`，改以 `predictor_inversion_handles_all_filters` 单测覆盖 5 种滤波类型的反演往返。
  * **防线上调（R10.3 同类第二发）**：编码端与解码端参数必须成对写回；`verify` 的判据不得只看“底带内非二值归零”，必须同时证明**底带外逐像素零差异**——否则错位会被误判为成功。

### 2026-12-26／27 烘焙类 AC-03 达成（卷 I umich）

* 重跑（写回改为未预测原始样本＋清空 `/DecodeParms`）：886 页／884 清洗／2 `non_cleanable`（p1 封面、p2 书票，均为 `DCTDecode`＋`DeviceRGB` 的 JPEG），非二值 27,323,556 → **0**，sha256 `40949411…`。
* **独立复算（PyMuPDF 2.2，非本仓工具）**：
  * 抽样 10 页（p10/50/100/300/500/700/800/850/880/886）：`out_band_nonbinary=0`、`outside_diff_px=0`，**10/10 OK**。
  * 全 886 页复算：**0 bad**。
* Xpdf 4.06 `pdftotext -enc UTF-8 -layout`：源与清洗件 **逐字节相同**（`6e05ae6e…`）。
* 自家 `verify`（含新增底带外硬判据）：页数守恒、页框守恒、`residual_wm_do_pages=0`、底带外差异 0、底带非二值 0。
* 试金石三类页型覆盖：白底正文页（p10/500）✔、深色封面页（p1，判 `non_cleanable` 未硬清）✔、灰阶书票页（p2，判 `non_cleanable` 未硬清）✔。

### 2026-12-26／27 批量烘焙类 9 本验收通过（AC-03 扩展达成）

| 本 | 页 | 已清 | 保留原状 | bad | 文本层 |
| -- | -- | -- | -- | -- | -- |
| 卷 I `umich`（底本） | 886 | 884 | 2 | 0 | SAME |
| 卷 III `osu`（底本） | 870 | 867 | 3 | 0 | SAME |
| 卷 V `osu`（底本） | 728 | 724 | 4 | 0 | SAME |
| 卷 VII `osu`（底本） | 720 | 716 | 4 | 0 | SAME |
| 卷 VIII `osu`（底本） | 824 | 821 | 3 | 0 | SAME |
| 卷 I `umich-39015004052919` | 882 | 878 | 4 | 0 | SAME |
| 卷 I `umich-39015019194565` | 894 | 887 | 7 | 0 | SAME |
| 卷 II `umich-39015019175507` | 1,056 | 1,048 | 8 | 0 | SAME |
| 卷 VI `osu-32435027039791` | 796 | 793 | 3 | 0 | SAME |

* 已清页数**逐本精确吻合**清洗统计；`bad=0`（底带非二值归零且底带外逐像素零差异）；Xpdf `pdftotext` 全部 `SAME`。
* `thorndike check sources` = `ok`：58 本原件哈希完好，清洗全程只读。

### 2026-12-27 arlima 类三个结构陷阱（真实格式兼容事实）

清洗 `vol6_arlima`（底本，无文本层，直接用原件）与 `vol2_1929_arlima`（对校）时连中三处，均已修复并补单测：

1. **主图在 Form XObject 内**：arlima／Quartz 每页为 `/FmN` 包装单张整页 `/ImN`，`main_image_of` 只看页面直属 `XObject` 会一律 `no_main_image`（首测 796 页全中）。改为**递归进 Form 的 `Resources`**（带 `visited` 防环、取面积最大图像）。
2. **`ColorSpace` 为间接对象**：`/ColorSpace 18 0 R` → 18 号对象是**数组** `[ /ICCBased 19 0 R ]` → 19 号才是 `/N 1` 的 ICC 流。原实现按名字判 `DeviceGray` 得 `None`，把 792 页 Flate 页误判彩色。改为 `image_is_gray` 递归解析：直接名／间接引用／数组（`/ICCBased` 时取第二项）／`N==1` 判定，深度上限 4。
3. **`bpc` 取整陷阱**：`as_float_f64` 统一取数值，避免整数字段被当 0。

* 说明：arlima 两本各 4 页为 `DCTDecode`（JPEG 封面），无 JPEG 解码器，按裁定标 `non_cleanable`；其余 792／1050 页为 `FlateDecode`，可正常清洗。**故不为 8 页 JPEG 引入新依赖**。

### 2026-12-27 arlima 验收与 45 本零改动登记（AC-01 收口）

* `vol6_arlima`：796 页、清洗 **792**、`non_cleanable` 4（JPEG 封面），非二值 25,116,129 → **0**。
* `vol2_1929_arlima`：1,054 页、清洗 **1,050**、`non_cleanable` 4，非二值 33,298,612 → **0**。
* 独立复算：两本已清页均 `out_band_nonbinary=0`、`outside_diff_px=0`；JPEG 封面页 `outside_diff_px=0`（像素全未动）。
* 全 13 本 Xpdf 文本层比对：**13/13 SAME**。
* 45 本无载体登记（`state/wm-084/no-change-ledger.json`）：`registered=45 missing=0`，含 **MRC 34 本／29,876 页**；构成 IA 29＋Lura 5（＝MRC 34）＋DLI 4＋IGNCA 6＋ABBYY 1。
* **页数总核对**：45 本 38,441 ＋ 13 本 11,418 ＝ **49,859**，与普查总数精确一致。

### 2026-12-27 MRC 掩码层水印判据的证伪（重要方法学更正）

针对 AC-07 做 MRC 全量扫描时，初版判据「SMask 底带 >128 像素数 > 0 即疑似水印」在抽样本 `vol1_1923_bwb-c0abp560` 前 30 页命中 9 页（p8 达 21,848 像素）。

**目视复核证伪**：把 p8 的 SMask 全页导出为图（`state/wm-084/p8_mask_full.png`）后可见——该掩码即整页内容掩码，底带命中的是**页面底部的 JKM Library 馆藏章文字**（`1100 East 55th Street / Chicago, IL 60615`）与版权页正文，**不是 Google 水印**。

* 结论：MRC（IA／Lura）的掩码层**不含 Google 水印**，与上游普查（抽样未见）一致；`sm_dark_hits` 只能作结构观测，不能作水印判据。
* 教训（写入 `verify` 设计原则）：**像素统计命中必须先回图定性**再作结论；形状判据（居中、约页宽 0.60、高约 120 px 的规整条带）比像素计数可靠。
* 全量扫描仍按原计划跑完，其价值在于逐页登记「前景层／背景层／SMask 是否齐备」的结构证据（`state/wm-084/mrc-full-scan.json`），像素命中数降为观测字段。

### 2026-12-27 MRC 水印判据的最终结论（AC-07 证据）

* 全量结构扫描完成：34 本／**29,876 页**，`fg_done=29,863`、`sm_done=29,863`（覆盖 99.96%，13 页异常），`errors=13`。
* 形状判据复扫（`mrc-shape-full.py`）：29,876 页中 `wm_like=437`、`other_non_wm=11,529`、`no_band_dark=17,897`、`errors=0`。
* **437 页「形状命中」逐张回图定性，全部为掩码层内的页面自身内容**：
  * `bwb-c0abp560` p8：著录页整页掩码，底带是 **JKM Library 馆藏章**（`1100 East 55th Street / Chicago, IL 60615`）与版权行；
  * `northeastern` p118／p154：正文页整页掩码，底带是**页脚注释行**（`XXVIII, 63.`／`XXVIII, 56; XXIX, 15.` 等）。
* **决定性判据（改用渲染后油墨众数计数）**：对 MRC 页整页渲染（100 dpi 灰阶）后统计底带 `v=151` 像素数——`northeastern` p119/p201/p501 分别为 **1／1／0**，而 PDFKit 烘焙页恒为 **10,341**。故 **MRC 页确无 Google 水印**。
* 结论：**IA／Lura MRC 34 本（29,876 页）无 Google 水印**，零改动登记成立。掩码层是内容掩码，不是水印载体；`sm_hits`／形状判据都只是观测，唯有渲染油墨计数可判。
* 教训（第三发同类）：**像素统计与形状判据都会假阳，必须用「该载体特有属性＋回图定性」双确认**。PDFKit 页的判据是油墨众数 151 恒定像素量；MRC 页因合成方式不同，同一判据给出 1/0，正好构成判别。

### 2026-12-27 AC-07 结论

* **34 本 MRC 全量结构＋形状＋渲染油墨三重核验，结论为「无 Google 水印」**；零改动登记（`state/wm-084/no-change-ledger.json`）成立。
* 45 本零载体本构成：IA 29＋Lura 5（＝MRC 34）＋DLI 4＋IGNCA 6＋ABBYY 1。

### 2026-12-28 缺陷：水印深色字标未清（用户目视发现）

用户指出「`vol1_1923_umich.pdf` 的水印还在」。复核确认：**11 本烘焙类的正文页底带残留 "Google" 字标（纯黑）**。

* 根因：水印不是单一灰阶。`Digitized by … / Original from …` 是灰阶 **151**，但 **"Google" 字标是黑色油墨**——观测值域 **49..255**（逐本实测 min=49、p1=58、中位 89；逐像素 6,999 个、多本完全相同）。原算法恒用 `ink=151`，`v<151 → 底黑(0)` 把字标当成“黑底页内容”保留为纯黑。
* **验证盲区**：`verify` 的判据是「底带非二值=0」＋「底带外零差异」。字标被错映射成**纯黑 0** 后底带确实二值 → 判据通过。**只查“非二值归零”抓不到“错误地变黑”**。
* 影响：11 本烘焙类（`vol1_1923_umich` 7,014 px、`vol3_1934_osu` 7,215、`vol2_1929_arlima` 7,410、`vol1_1923_umich-39015004052919` 29,057 等）。对象类（bedrosian）不受影响（其水印是独立 `/Wm` 对象，已删）。
* 实测几何（跨本一致）：字标固定尺寸 **356×121 px**、不随页宽缩放；水平起点 **≈0.2853×页宽**（各本 0.2842–0.2859）、垂直距底 **42..162**、墨色阈值 **49**。
* 修复（`invert_baked_band`）：新增 `in_logo_box` ——字标框内用 `v ≥ 49 → 255`（白底）／`v < 49 → 0`（黑底）；框外仍用 151 判据。补单测 `logo_dark_ink_pixels_in_logo_box_become_white`（22 项全过）。`verify` 增硬判据：字标框内清洗后 `<151` 像素不得多于源中 `<49` 像素（否则报「字标框内仍有深色残留」）。
* 重跑：从归档恢复 10 本 `textfree` 输入，`vol6_arlima` 用原件，按修复后算法重洗 11 本。

### 2026-12-28 追补：水印存在**放大变体**（108 页），改「字标区」判据

第一轮（固定字标框）重洗后抽样发现 2 本有 `dark<151` 偏高的页 → 查实水印有**两套尺度**：

| 变体 | 尺寸 | 水平起点 | 距底 | 墨色 min | 页数 |
| -- | -- | -- | -- | -- | -- |
| 标准 | 356×121 | 0.2853×w | 42..162 | 49 | 多数 |
| 放大 | 446×152（≈1.25×） | 0.283×w | 51..202 | **9** | **108**（umich-39015004052919 84、vol5 11、arlima2 5、umich-39015019175507 3、umich-39015019194565 2、umich 1、osu3 1、osu-39791 1） |

* 逐页扫描（`state/wm-084/scan_variant2.py`）给出上述分布；另有若干页“左侧 bbox 变宽/变高”系页内容与字标粘连，非变体（已按内容页核对）。
* **修正判据**：统一按「**字标区**」处理 —— 水平 `0.25–0.45×页宽`、距底 `≤220 px`，区内阈值取 **9**（取两套墨色的较小值）：`v≥9→255`、`v<9→0`。该区同时覆盖两套尺度；实测标准页 `v≥49` 已全部 ≥9，放大页 `v≥9`。
* 验证模拟：`vol5 p300/p320`（放大）、`umich p10`（标准）→ 底带全清；`umich p760`（内容+字标重叠）→ 残留 8,731 = 源 0 像素 8,731（内容保留）。
* `verify` 字标区判据同步：区内清洗后 `<151` 像素 ✗ 多于源 `<9` 像素即报。
* 单测更名 `logo_dark_ink_pixels_in_logo_zone_become_white`（覆盖 70／49／9 三值），22 项全过。
* 再重洗：3 进程并行跑 11 本。

### 2026-12-28 复验收口：深色重叠页复核、7 页 non_cleanable 与终验

* **复核更正（推翻前条“17 页重度内容页”估计）**：对 35 页 `bad_dark` 逐页做像素关系分析＋字标区深色掩码（`<9`）形态学闭运算（半径 20 px 方窗）：
  * 28 页的深色像素只是页底黑色扫描边或底部灰度边缘，与水印/字标笔面无重叠（闭运算重叠量 0），清洗后内容完整、无白字残痕；
  * 真正重叠（`>0`）共 **7 页**：`vol7_1958_osu` p26 7,268 px、`vol1_1923_umich-39015019194565` p2 2,239 px、`vol6_arlima` p748 1,050 px、`vol3_1934_osu` p88 716 px、`vol7_1958_osu` p40 229 px、`vol6_1941_osu-32435027039791` p787 43 px、`vol6_arlima` p750 18 px。
* **用户裁定（2026-12-28）**：7 页全部按 `spec.md` FR-04 标 `non_cleanable`（回退为源页原样），不硬清。
* **工具修订（`thorndike-core/src/wm.rs`）**：
  * `baked_page_verdict` 增 `logo_dark_overlap` 判据：字标区深色掩码（`<9`，≥50 像素）经半径 20 px 方形闭运算后，填补区内非二值像素数 >0 → `Err` 理由“水印/字标压在深色内容上（字标区内重叠 N 像素），不可无损分离”；`box_count` 滑窗 O(w·h) 实现；
  * `wm verify` 对 `baked_page_verdict` 为 `Err` 的页改按“不可清洗页”核验：要求源与输出主图像素逐像素相同（改动 0），不计入底带非二值／字标区判据；报告新增 `non_cleanable_pages_skipped`；
  * 单测新增 `baked_verdict_rejects_watermark_over_dark_content`、`baked_verdict_accepts_dark_border_below_watermark`、`clean_baked_marks_dark_overlap_non_cleanable_and_verify_passes`；`wm` 单测 25 项全过。
* **重洗**：5 本涉事本（vol7、vol1-39015019194565、vol6-arlima、vol3、vol6-osu）按新判据重洗；其余 6 本烘焙类与 2 本对象类副本未动。重洗台账 `non_cleanable` 命中的深色重叠页与 Python 复核值逐页逐像素数一致（7,268／2,239／1,050／716／229／43／18）。烘焙 11 本合计：9,506 页＝**9,453 页清洗＋53 页 `non_cleanable`**（46 JPEG 封面书票＋7 深色重叠），清洗后非二值 0。
* **终验（2026-12-28）**：
  * Rust `thorndike wm verify`：11 本烘焙 + 2 本对象 **13/13 ok**（底带外零差异、底带非二值 0、字标区判定、不可清洗页主图未动；烘焙 `non_cleanable_pages_skipped` 合计 7）；
  * PyMuPDF 独立复算（`state/wm-084/verify_final3.py`）：13 本逐页全部满足 底带外零差异、原 0／255 零改动、清洗后底带非二值 0、字标区输出黑色像素数＝源区内 `<9` 像素数；`non_cleanable` 页与对象类页主图像素完全未动；
  * Xpdf `pdftotext -enc UTF-8 -layout`：13/13 与清洗输入（textfree）逐字节相同；
  * 守恒（`state/wm-084/final_evidence.py`）：13/13 页数、页框、TOC、Info 元数据一致；
  * 幂等（`state/wm-084/idem_final.py`）：13/13 二次 `wm clean` 零页改动且输出与输入逐字节相同；
  * `thorndike check sources`：58 本原件哈希完好（清洗全程只读）。
* 交付报告：`results/2026-12-28-overlap-fix-acceptance.md`（取代 `2026-12-27-baked-object-acceptance.md`；后者加注历史记录）；`spec.md` FR-03／FR-04／AC-03 与 ADR-0155 同步。

### 2026-12-28 阶段 6 收口：`textfree` 删明文、`witness check --archive` 与临时件清理

* **工具**（`thorndike-core/src/witness.rs`）：`witness check` 新增 `--archive <tar>`（可选）：
  * tar 成员路径＝`textfree.path` 去掉 `_sources/` 前缀并统一 `/`；一次顺序流式扫描（支持 POSIX ustar／前缀、GNU 长名 `L`、跳过 PAX；校验头校验和与截断），仅对磁盘明文不存在的登记项计算 SHA-256；
  * 比对 `textfree.sha256`：不符报 `E_WIT_SHA`，缺成员报 `E_WIT_FILE`；`textfree_dir` 允许缺省；已归档条目不再发 `W_WIT_ARCHIVED`；`data` 增 `archive_verified`（恒出现）与 `archive`（仅给参数时）；未给 `--archive` 保持原行为；
  * 新增单测 `tar_member_sha256_reads_only_wanted_members`、`check_verifies_archived_textfree_from_tar`、`check_accepts_missing_textfree_dir_when_archive_covers_all`；`witness` 单测 28 项全过（1 ignored）。
* **删明文**：`_sources/critical/textfree/` 余 37 本（1.93 GiB，目录移除）；此前从归档恢复 12 本供终验的暂存件在 `state/wm-084/src-tmp/` 一并删除。
* **归档验证**：`witness check --archive state/archive-2026-12-26/derived-pdfs.tar baseline/witnesses/textlayer/registry.json`：明文删除前 `textfree_files=37`、`archive_verified=11`；删除后 `textfree_files=0`、`archive_verified=48`，`copies=48`、`pages_files=45`、`pages=39,444`，**0 error、0 warning**；证据 `state/wm-084/wcheck-archive-after-delete.json`。
* **临时件清理**：删除 `state/wm-084/src-tmp/`（3.9 GiB）、`state/wm-084/idem-final/*.pdf`（2.3 GiB，保留 JSON 与 `summary.json`）、`idem-vol3.pdf`、`idem-bedrosian.pdf`、`mdlint.out`、`cargo-test.out`、`state/wm-audit-2026-12-26/{cargo-target,rust-out}`（284 MiB）；保留脚本／JSON 证据、`state/archive-2026-12-26/derived-pdfs.tar` 与全部原件。
* **契约与文档同步**：`specs/001-critical-en-base-text/contracts/textlayer-witness.md` 条 5／6／7／12／18／34／35／36／10 与变更记录（新增 `W_WIT_ARCHIVED` 行）；`AGENTS.md`、`specs/README.md`、`CHANGELOG.md`、`_sources/README.md`（本地说明页）、ADR-0147／0150／0152／0155 的渲染源与归档注记（已清洗 13 本用 `wmfree`，其余零载体副本 `textfree` 按需从 tar 取回）。
* **二次清理（2026-12-28 复核）**：`state/wm-084/` 再删 93 项过程件（46 张诊断 PNG／1 个 npy、`view/`、旧 `verify-*` 与 `wcheck*` 输出、过时脚本与 `.out`）；仅留报告引用证据、最终 `baked-*`／`verify-*`（13 本）／`verify-final3`／`final-evidence`／`idem-final`／`wcheck-final` 与复算脚本。删 `script/wmprobe/`（15 个一次性 Python 探针，`__pycache__`）。`state/wm-audit-2026-12-26/` 按“只作比对参照、可弃”移除中间渲染图与台账，仅留被引用的 `summary58_per_pdf.json` 与 `verify_rust_poc.json`。删 `state/zcode-watermark-*.txt` 会话输出、`state/lintprobe.md` 与归档目录的临时 `extracted.sha256`／`inv.s`／`removing.list`。**保留**：`_sources/critical/wmfree/`（13 本，2.3 GiB）、`state/archive-2026-12-26/derived-pdfs.tar` 及哈希清单、58 本原件、`_sources/critical/textlayer_a`／`textlayer_b`。

### 2026-12-28 结构单层化与正本归档（ADR-0158）

* **用户裁定**：①全部 58 本统一；②正本归档为不压缩 tar 并删明文；③删 `_sources/toolchains/`、084 过程与旧结构、渲染/对校目录单层化。
* **活动渲染正本**：`_sources/clean/` 58 本＝13 本 `wmfree` + 37 本零载体 `textfree`（自 `derived-pdfs.tar` 按成员提取，已去文字层）+ 8 本无文字层原件副本（`vol2_1923_dli`、`ignca38120`、`ignca38121`、`vol4_1960_dli`、`ignca38122`、`vol5_1959_dli`、`ignca38124`、`ignca38125`）。逐本验证：文件名集合＝58 个 `copy_id`，页数 58/58 与登记一致，抽样 0 文字层；写本地清单 `clean/manifest.json`（sha256／bytes／pages／kind／original_sha256）。
* **正本归档**：58 本原件按文件名平铺入 `_sources/archive/originals.tar`（不压缩，7,304,048,640 B／6.80 GiB）；逐件 SHA-256／字节与登记一致；生成 `originals.list`／`originals.sha256`／`originals.tar.sha256`（`bee6301a…`）。删除散落原件（8 底本＋50 对校）、`_sources/alt/vol*`、`_sources/critical/`、`_sources/toolchains/`、`state/wm-084`、`state/wm-audit-2026-12-26`、`state/archive-2026-12-26` 与空目录；`alt/manifest.*` 移至 `_sources/audit/alt-manifest.*`。
* **工具验证**：`check sources` 实测 8＋50 全绿、`archive_verified=58`（15.8 s）；`witness check --archive _sources/archive/derived-pdfs.tar --originals _sources/archive/originals.tar baseline/witnesses/textlayer/registry.json` 实测 `archive_verified=48`、`originals_verified=48`、0 error、0 warning（34.2 s）。
* **工具**：`check sources` 读取 `baseline` 的 `originals_archive`，正本不在盘时按文件名从 tar 校验（输出 `archive`／`archive_verified`，新增 `E_SOURCE_ARCHIVE`）；`witness check` 新增 `--originals <tar>`（成员为文件名；输出 `originals_verified`／`originals_archive`）；单测：`check sources` 14 项、`witness` 29 项全过。
* **文档**：新增 ADR-0158 与索引行；契约条 5／6／7／12／34／36／10；`rules/00` §1.3、ADR-0147／0150／0152／0155；`AGENTS.md`、`CHANGELOG.md`、`RIGHTS.md`、`baseline/README.md`、`_sources/README.md`。
