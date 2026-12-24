# 001-K1 工具试金石验收报告（2026-12-23）

* 任务：`thorndike witness extract｜strip｜project｜check` 的独立验收与试金石补完（K1）
* 结论：**通过**。四项门禁全绿；两本试金石页数守恒、页框全量一致、指定页页图 SHA-256 逐页一致；剥离副本整卷复抽文字为零；`project` 双跑字节一致；`check` 对 registry 通过、对负控报错。
* 代码处置：修复 2 条实质缺陷（F1、F2），追加 1 条防御性加固（F3），新增 2 项回归测试。
* 契约缺口：`specs/001-critical-en-base-text/contracts/textlayer-witness.md` **不存在**（ADR-0150 标注"待建"），本报告只记缺口，不代写。

## 1 环境与二进制

| 项 | 值 |
| --- | --- |
| 仓库 | `C:/Users/ykla/Documents/GitHub/thorndike-history-of-magic`，全部命令以 `--root .` 从仓库根执行 |
| 工具链 | `rust-toolchain.toml`：`stable`；`rustc 1.100.1 (20ddd017e 2026-11-25)`；`cargo 1.100.1 (3acc79c0c 2026-11-05)` |
| 二进制 | `target/release/thorndike.exe`，`thorndike 0.1.0`，4,557,824 字节 |
| 二进制 SHA-256 | `e3abef1ac452858ae32c54b187781a9328fa60d3c4f758abf7d8a7921efc1d44` |
| 依赖 | `lopdf 0.48.0`（`default-features = false`），`sha2 0.11.3`，`unicode-normalization 0.1.26` |
| 独立渲染 | PyMuPDF 2.2 / MuPDF 1.28.6，Python 3.15（仅只读渲染比对，不改 PDF） |
| 数据 | `_sources/vol1_1923_umich.pdf`（886 页，423,182,832 B，SHA-256 `c67286b4…d477`）；`_sources/vol6_arlima.pdf`（796 页，461,179,545 B，SHA-256 `eee87ee9…3e2e`）；两本均未加密（`needs_pass=0`） |

所有产物写入 `specs/001-critical-en-base-text/results/001-k1-tool/`；`_sources/` 只读，未改动。

## 2 门禁（最终代码，全绿）

| 命令 | 结果 |
| --- | --- |
| `cargo fmt --check` | 通过（先执行 `cargo fmt` 统一格式，复跑无差异） |
| `cargo clippy -p thorndike-core --all-targets --locked -- -D warnings -D unsafe_code` | 通过（`Finished` 无 warning） |
| `cargo test -p thorndike-core --locked` | 通过：库 169 passed；CLI 集成 6 passed；TEI 集成 2 passed；0 failed，合计 177 |
| `cargo deny check` | `advisories ok, bans ok, licenses ok, sources ok` |

未降任何门禁；依赖侧仅补登 `lopdf`（见 §7 F4）。

## 3 代码审查

审查对象：`thorndike-core/src/witness.rs`（2,443 行 → 修复后 2,682 行）、`thorndike-core/src/cli.rs`（`Command::Witness` 已注册，子命令解析测试存在）。

### 3.1 `strip`：只删文字算子，保留图像与页框

* 页面内容流：`retain(|op| !is_text_show(op))`，仅移除 `Tj`／`TJ`／`'`／`"`；`BT`／`ET`／`Tf`／`Td` 等文字状态算子保留（无文字算子时它们不产生绘制），其余算子原样保留。
* Form XObject：按页面 `/Resources /XObject` 递归收集（`collect_form_ids`，深度不设递归上限但按 `visited` 去重），对每个 Form 内容流执行同一 `retain`；仅当确有算子被删才重写，避免无谓改动。
* 页面字典不动：`MediaBox`／`CropBox` 等页框、`/Resources`、`/Annots` 均未修改；图像 XObject 流字节不动。
* 写盘前 `doc.prune_objects()` 剪除不可达对象；写盘后重新载入，核对页数、页框、图像指纹（页、宽、高、位深、色彩空间、流 SHA-256），并新增**逐页复检文字算子残留**（`residual_text_ops`），有残留即报错、不落盘。

实测（见 §4、§5）：卷 I 删 341,350 个文字算子、886 页守恒；卷 VI 删 0 个（本来无文字层）、796 页守恒；两卷 `residual_text_ops=0`；整卷复抽 886／796 页全部 `empty`、总字符 0。页图抽样 3 页逐页一致，页框全量比对 0 差异。

**边界**：`strip` 不处理注记外观流（`/AP`）、图案（Pattern）、Type3 字体 `CharProcs` 中的文字算子，也未覆盖内联图像（`BI`）所在内容流（后两者在本两卷中不存在：内联图像页 0、注记 0）。这些列为未覆盖项（§8）。

### 3.2 `extract`：无 CMap 判 `garbage`，不猜字

* 字体编码由 `lopdf::Dictionary::get_font_encoding_with_limit`（128 MiB 解压上限）构建；解码含 `U+FFFD` 记「CMap 覆盖缺口」；解码失败记「字体无法解码」；任一错误 + 有文字算子 → `garbage`；无文字算子 → `empty`；否则 `ok`。仅做 NFC 归一化，保留行末连字符。
* **发现并修复 F1**：`lopdf` 对 `Type0 + Identity-H/V` 且**无 `/ToUnicode`** 的字体不报错，而是静默回退单字节 `StandardEncoding`，把双字节 CID 解成"看似合法的拉丁乱码"，页面会被误判 `ok`。现于 `build_encodings` 前置 `identity_font_without_cmap` 检查，直接记为不可解码 → 页面 `garbage`、`text` 为空。回归测试 `extract_marks_identity_font_without_cmap_as_garbage_not_guessed`（构造 Type0/Identity-H 无 CMap 的 PDF，断言 `garbage`、空文本、notes 含 `CMap`）。
* 残余风险：`/ToUnicode` 存在但**整段解析失败**时，lopdf 仍会回退 `/Encoding` 或 `StandardEncoding`，只写日志不报错；本工具无法区分。部分 CMap 缺口会产生 `U+FFFD`，已被捕获。前者列为未覆盖项（§8）。
* 两本试金石：卷 I 全卷 740 `ok`／146 `empty`／**0 `garbage`**；卷 VI 796 页全 `empty`。故真实书未触发 F1 路径，F1 证据为合成用例。

### 3.3 `project`：确定性

* 输入按 `scan_page` 排序、拒绝重复页号；逐页去行末连字符、跨页段落在「上页末非终止标点且下页首为小写字母」时合并；输出按键序字段序列化、LF 结尾、原子写。
* 实测：卷 I 12 页 → 7 条流（5,759 B），两次运行 SHA-256 均 `8a6a397f…3272`；卷 VI 12 页 → 0 条流（0 B），两次均 `e3b0c442…b855`（空文件哈希）。确定性成立。
* 边界：缺页（如 5、7 页输入）不会报错，只在断点处分段；全空输入产出 0 字节文件且退出码 0，调用方无法区分"无文本层"与"投影失败"。契约缺失，无法判定是否应报错；列为缺口（§8）。

### 3.4 `check`：页序缺口与哈希不符确实会报

* 逐条核对：文件存在、`textfree_dir`／`pages_dir` 归属与扩展名、`copy_id` 唯一、`volume 1–8`、`scope full/sample`、`text_layer yes/no`、source／textfree SHA-256 实测、PDF 页数实测与登记一致、source 与 textfree 页数守恒、`pages` 的 `from/to/records` 覆盖、逐行 `scan_page` **连续**（`E_WIT_PAGE_SEQ`）、页号上界、记录数与登记一致（`E_WIT_PAGES_COUNT`）、`chars`／`lines` 声明与实测一致、`text` 为 NFC、`nfc_sha256` 与 `text` 相符（`E_WIT_HASH`）、状态与文本／notes 自洽、目录中未登记／登记缺失文件。
* 正控：主 registry 退出 0（2 copies、2 textfree、2 pages、24 页、`empty 15 / ok 9`）。
* 负控：`check-negative/` 构造 3 页 PDF + 缺第 3 页的 pages + 错哈希 registry → 退出 1，报 `E_WIT_SHA`（textfree 哈希不符）、`E_WIT_PAGE_SEQ`（页序期望 3 实际 4；上界 4 超出 PDF 3 页）、`E_WIT_PAGES_COUNT`（记录 3≠登记 4）。证明两类检查均非空转。
* 边界：`check` 只验哈希与页数，不重新解析 textfree 内容确认"无文字算子"；页框亦不在 check 范围。列入 §8。

### 3.5 静默失败路径

* **已消除**：`change_page_content` 对非常规 `/Contents`（如直接流）会返回 `Ok` 但什么都不改，旧实现只信返回值；现写盘后逐页复检文字算子，残留即报错。
* **仍存在（低风险）**：`draw_xobject`／`collect_form_ids` 对非引用条目、缺失 XObject 静默跳过（PDF 规范要求流为间接对象，正常文件不触发）；`strip` 对重写 Form 时的 `get_object_mut` 失败用 `continue` 跳过，但随后复检会暴露残留文字。
* `extract_cmd` 在全部页 `garbage` 时仍退出 0、写文件；是否符合契约需契约文本裁定（缺失）。

## 4 试金石 A：`_sources/vol1_1923_umich.pdf`（有文本层，886 页）

### 4.1 抽取前 12 页

```bash
./target/release/thorndike.exe --json --root . witness extract \
  _sources/vol1_1923_umich.pdf \
  --out specs/001-critical-en-base-text/results/001-k1-tool/pages/vol1_1923_umich.jsonl --pages 1-12
```

结果：`pages=12`，`statuses={ok:9, empty:3}`，`written=true`，`bytes=8536`；产物 SHA-256 `82766c92bfe8da3590b7d9269b66fd4e6ab0d92ec388d05782f235559da9fb48`。第 1／3／4 页为纯图像页（`empty`，notes「无文字绘制算子（无文本层）」）。

整卷附加核验（不属于任务必做，用于覆盖判断）：886 页中 `ok=740`、`empty=146`、`garbage=0`，总字符 1,655,089。

### 4.2 剥离

```bash
./target/release/thorndike.exe --json --root . witness strip \
  _sources/vol1_1923_umich.pdf \
  --out specs/001-critical-en-base-text/results/001-k1-tool/textfree/vol1_1923_umich.pdf
```

结果：`pdf_pages=886`，`text_ops_removed=341350`，`images=886`，`boxes_preserved=true`，`objects_pruned=0`，`residual_text_ops=0`，`bytes=397,962,370`，SHA-256 `b9084c6f54fd50c9ddc54ca1644fd3721e529ea0f3b7561b0964d2e3d0a13084`，耗时约 11.7 s。

### 4.3 页数与页框守恒

| 项 | 原卷 | 剥离副本 |
| --- | --- | --- |
| 页数（工具 `pdf_pages`） | 886 | 886 |
| 页数（PyMuPDF 独立读取） | 886 | 886 |
| 全 886 页 `rect`／`MediaBox`／`CropBox` 比对 | — | **0 页差异** |

### 4.4 页图 SHA-256（PyMuPDF 150 dpi 只读渲染，原始 pixmap 字节哈希）

| 页 | 像素（宽×高） | 原卷 SHA-256 | 剥离副本 SHA-256 | 一致 |
| ---: | --- | --- | --- | --- |
| 1 | 3923×5709 | `218646a18e21915c65afa3ae647cf4e570027f3675389855fe05e458d9c020d1` | 同左 | 是 |
| 6 | 6775×10692 | `e1a66d6f275a5e771869b039a15b7d1d1d49c7df8f652604576b14d727bd1df2` | 同左 | 是 |
| 12 | 6784×10684 | `1cc813815e2309c6363822e00b496250348497c6e8321b384b5de763ef87dc3c` | 同左 | 是 |

同页文本对照：原卷第 6 页 `get_text()` 首行为 `THE`，剥离副本第 6 页为空串。

### 4.5 整卷文字零残留（外部复检）

对剥离副本按全卷（不使用 `--pages`）再跑 `witness extract`：

* 886 页**全部 `empty`**，总字符 0；
* 原卷同法抽取为 740 `ok`／146 `empty`，总字符 1,655,089。

即 341,350 个文字算子全部移除，整卷无一处残留可抽取文字（不仅限前 12 页）。全卷统计见 `logs/full_extract_summary.json`。

### 4.6 `project` 与 `check`

12 页 pages 投影：

```bash
./target/release/thorndike.exe --json --root . witness project \
  specs/001-critical-en-base-text/results/001-k1-tool/pages/vol1_1923_umich.jsonl \
  --out specs/001-critical-en-base-text/results/001-k1-tool/flow/vol1_1923_umich_run1.jsonl   # 第二遍换 run2
```

结果：`pages=12`、`records=7`、`bytes=5759`；`run1` 与 `run2` SHA-256 均为 `8a6a397f310a83a437fbc201c23a3d02c7b47f88d2aa111b5f3494b9ad383272`（**字节一致**）。

`check`（主 registry，含本卷与卷 VI）：退出 0，`copies=2`、`textfree_files=2`、`pages_files=2`、`pages=24`、`statuses={empty:15, ok:9}`。

## 5 试金石 B：`_sources/vol6_arlima.pdf`（无文本层，796 页）

### 5.1 抽取前 12 页

同 §4.1 命令，输出 `pages/vol6_arlima.jsonl`。结果：`pages=12`，`statuses={empty:12}`，`bytes=3279`，SHA-256 `447ec64ebaf1ff33934c249cc3d498e3efa3985f32886c0f50d1bf356a4e9b9c`；每页 notes 均为「无文字绘制算子（无文本层）」。整卷 796 页亦全部 `empty`（总字符 0）。

### 5.2 剥离（空操作但守恒）

同 §4.2 命令，输出 `textfree/vol6_arlima.pdf`。结果：`pdf_pages=796`，`text_ops_removed=0`，`images=796`，`boxes_preserved=true`，`objects_pruned=0`，`residual_text_ops=0`，`bytes=461,123,524`，SHA-256 `60a502741b1f95089aa05323028d39253a8e1990f2ded8c447c9c07e9afa8ebe`，耗时约 5.4 s。

说明：本卷每页内容经 Form XObject 画一张图像（796 个 `/Subtype /Form`），Form 内无文字算子，故 0 删除、0 重写。

### 5.3 页数与页框守恒

| 项 | 原卷 | 剥离副本 |
| --- | --- | --- |
| 页数（工具 / PyMuPDF） | 796 / 796 | 796 / 796 |
| 全 796 页 `rect`／`MediaBox`／`CropBox` 比对 | — | **0 页差异** |

### 5.4 页图 SHA-256（同 §4.4 方法）

| 页 | 像素（宽×高） | 原卷 SHA-256 | 剥离副本 SHA-256 | 一致 |
| ---: | --- | --- | --- | --- |
| 1 | 791×1264 | `26d295a8d47d4551135a294250ea1f7f248d29be4c2ed2133ef16199266d1881` | 同左 | 是 |
| 6 | 6592×10530 | `90457c9d88a584cdae03fd11c73efaec745fe431249b1f4ac1d89c0802fd11a0` | 同左 | 是 |
| 12 | 6592×10530 | `3242f5f0dc8a8ee6057d769bff3619ed76483b52b8f04978f24a7378a1778233` | 同左 | 是 |

两卷页 1／6／12 渲染像素尺寸不同，系原卷页面物理尺寸不同所致（如卷 VI 页 6 的 `MediaBox` 为 3164×5054 pt，约 44×70 英寸；卷 I 页 6 为 3252×5132 pt），并非渲染管线差异。原卷与副本同页尺寸逐一相同。

### 5.5 整卷文字零残留

剥离副本整卷复抽：796 页全部 `empty`、总字符 0；原卷同法亦 796 页全部 `empty`。与"无文本层"预期一致。

### 5.6 `project` 与 `check`

12 页 pages 投影两次：`records=0`、`bytes=0`，两次 SHA-256 均 `e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855`（空文件，**字节一致**）。该卷在 registry 中 `text_layer=no`，`check` 要求每页 `empty`，通过。

## 6 负控：`check` 确实查缺口与哈希不符

构造 `check-negative/`：3 页空白 PDF（PyMuPDF 生成）、textfree=同字节副本、pages.jsonl 故意缺第 3 页（登记 `records=4`、`from=1`、`to=4`）、textfree 登记 SHA-256 置 64 个 `0`。

> PDF 不入库（`.gitignore` 已忽略 `*.pdf`）：`check-negative/source.pdf` 与 `textfree/copy.pdf` 为本地夹具，仓库只保留其余文件与 `check-output`；复现时用 PyMuPDF 新建 3 页空白 PDF 保存为 `source.pdf`，复制同字节为 `textfree/copy.pdf` 即可（`pages.jsonl`／`registry.json` 已在库）。

`witness check check-negative/registry.json` 退出 **1**，报错：

```text
E_WIT_SHA          textfree.sha256 与实测不符
E_WIT_PAGE_SEQ     页序不连续：期望 3，实际 4
E_WIT_PAGE_SEQ     页范围上界 4 超出 PDF 页数 3
E_WIT_PAGES_COUNT  记录数 3 与登记 4 不符
```

输出见 `logs/check_negative.json`。

## 7 缺陷与处置

| 编号 | 缺陷 | 影响 | 处置 |
| --- | --- | --- | --- |
| F1 | `Type0 + Identity-H/V` 无 `/ToUnicode` 时，lopdf 静默回退 `StandardEncoding`，双字节 CID 被当成单字节拉丁字母，页面可误判 `ok` | 无 CMap 页"猜字"，违背 K1 约定 | **已修**：`build_encodings` 前置 `identity_font_without_cmap`，直接记不可解码 → `garbage`、`text=""`；新增回归测试 |
| F2 | `strip` 只信 `change_page_content` 返回值，写盘后不验证文字算子是否真的消失；非常规 `/Contents`（直接流等）会静默不替换 | 可产出"声称已剥离、实际仍含文字"的副本且自检通过 | **已修**：新增 `residual_text_ops`，重载后逐页 + 逐 Form 复检，有残留即报错并删临时文件；输出增 `residual_text_ops` 字段 |
| F3 | 多内容流页面换流后旧流不可达；若写出器保留不可达对象，文字层字节会残留 | 副本可能夹带原文（渲染不可见但可取证） | **防御性加固**：写盘前 `doc.prune_objects()`，输出 `objects_pruned`；实测两卷均为 0（lopdf 保存本身只写可达对象），新增多流页回归测试 |
| F4 | `DEPENDENCIES.md` 未登记新增直接依赖 `lopdf` | 违反 `rules/05` R3.1 依赖登记 | **已修**：补 `lopdf 0.48.0` 行（用途、许可证 MIT、替代方案、构建影响） |
| F5 | `contracts/textlayer-witness.md` 缺失 | CLI／JSON 字段、状态阈值、退出码无契约可依 | **只报缺口，不代写**（ADR-0150 已标"待建"）；本报告以源码注释与 ADR 草案为临时判据 |
| F6 | `page_boxes` 只读页面字典直接值，不解析 `MediaBox`／`CropBox` 的父节点继承 | 对继承式页面，页框守恒检查可能空转 | **未修**（本两卷 886／796 页 `MediaBox` 均显式、`CropBox` 均缺省，PyMuPDF 全量比对 0 差异；列为缺口） |
| F7 | `check` 不重新解析 textfree 内容验证"无文字算子"，只验哈希／页数 | 若有人把含文字的 PDF 连同其哈希登记进来，`check` 可通过 | **未修**，建议后续在 `check` 复用 `residual_text_ops` |
| F8 | `extract` 未覆盖注记外观流、AcroForm 字段、Type3 `CharProcs`、`ActualText` 标记内容、加密 PDF；`/ToUnicode` 整段解析失败时 lopdf 仍会静默回退 | 上述载体中的文字可能漏抽或误抽 | **未修**，列入未覆盖项；两本试金石均无注记、无表单、无加密 |
| F9 | `project` 对缺页不报错、全空输入产出 0 字节且退出 0 | 调用方难区分"无文本层"与"异常空投影" | **未修**，待契约裁定 |

计数：**代码缺陷 3 条（F1、F2 实质，F3 防御性）已全部处置；文档缺口 1 条（F4）已补；未修缺口 5 条（F5–F9，其中 F5 为契约缺失）**。

## 8 未覆盖项

1. **CMap 缺口**：真实书未出现无 ToUnicode 的 Type0 排版；F1 用合成 PDF 验证。`/ToUnicode` 整段损坏时的静默回退仍未拦截（需自写 CMap 解析或换解码器）。
2. **表单 XObject**：两本均无 AcroForm；`/AP` 外观流未扫描。
3. **加密 PDF**：两本均未加密；带口令／AES 的 PDF 未测（`Document::load` 预计直接报 `E_DATA`，未实证）。
4. **页框继承**：本两卷页字典均显式给出 `MediaBox`；继承式（`MediaBox` 在 `/Pages` 节点）未覆盖。
5. **Form 文字剥离的真实书证据**：卷 VI 有 796 个 Form 但内无文字；卷 I 无 Form。Form 内文字剥离仅有单元测试（`strip_recurses_into_form_xobjects`）。
6. **逐页全量渲染**：按要求只比对每本第 1／6／12 页；全卷以"页框全量一致 + 图像流字节指纹全量一致 + 整卷复抽零文字"间接覆盖，未逐页渲染 886／796 张图。
7. **`project` 全卷**：只投影前 12 页；整卷 pages（1.9 MB／886 页）未纳入本次双跑。
8. **`check` 负控范围**：只演示缺页／计数／哈希三类；未演示 `scope=full` 页数不符、未登记文件、非 NFC 等（这些由单测覆盖）。

## 9 产物清单与哈希

| 路径（相对 `results/001-k1-tool/`） | 说明 | SHA-256 |
| --- | --- | --- |
| `pages/vol1_1923_umich.jsonl` | 卷 I 前 12 页抽取 | `82766c92bfe8da3590b7d9269b66fd4e6ab0d92ec388d05782f235559da9fb48` |
| `pages/vol6_arlima.jsonl` | 卷 VI 前 12 页抽取 | `447ec64ebaf1ff33934c249cc3d498e3efa3985f32886c0f50d1bf356a4e9b9c` |
| `textfree/vol1_1923_umich.pdf` | 卷 I 剥离副本（886 页，397,962,370 B） | `b9084c6f54fd50c9ddc54ca1644fd3721e529ea0f3b7561b0964d2e3d0a13084` |
| `textfree/vol6_arlima.pdf` | 卷 VI 剥离副本（796 页，461,123,524 B） | `60a502741b1f95089aa05323028d39253a8e1990f2ded8c447c9c07e9afa8ebe` |
| `flow/vol1_1923_umich_run1.jsonl`／`run2.jsonl` | 卷 I 投影双跑（7 条） | 均 `8a6a397f310a83a437fbc201c23a3d02c7b47f88d2aa111b5f3494b9ad383272` |
| `flow/vol6_arlima_run1.jsonl`／`run2.jsonl` | 卷 VI 投影双跑（0 条） | 均 `e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855` |
| `registry.json` | 试金石登记册（2 copies，sample 1–12） | `47a197633e657bfbf2e1958a56bf98175e206492ac311a44ae9d372238cee7a2` |
| `hashes/render_compare.json` | 页数、页框、页图哈希原始证据 | `de406a5feeb76618f51265d7e873029afa7b4829caf4e50bbfc58726c240f322` |
| `check-negative/` | 负控夹具（source/textfree/pages/registry/check-output） | — |
| `logs/*.json` | 各命令 JSON 输出与全卷抽取统计 | — |

原卷哈希：卷 I `c67286b436819f67e34c08a7ce55ae80a4e649f080e61f1da07126a53169d477`；卷 VI `eee87ee90fb0479c0c04ba7996ea710886aeceea9185322c022a90f29e0b3e2e`。
`_p47.jsonl`、`_probe_p47.png` 为上一轮遗留调试文件，未纳入登记，原样保留。`textfree/`、`pages/`、`flow/`、`hashes/` 均已按上文重置为本次最终二进制产物。

## 10 复现命令（仓库根，Git Bash）

```bash
cargo fmt --check
cargo clippy -p thorndike-core --all-targets --locked -- -D warnings -D unsafe_code
cargo test -p thorndike-core --locked
cargo deny check

cargo build -p thorndike-core --release --locked
B=./target/release/thorndike.exe
R=specs/001-critical-en-base-text/results/001-k1-tool

$B --json --root . witness extract _sources/vol1_1923_umich.pdf --out $R/pages/vol1_1923_umich.jsonl --pages 1-12
$B --json --root . witness strip   _sources/vol1_1923_umich.pdf --out $R/textfree/vol1_1923_umich.pdf

$B --json --root . witness extract _sources/vol6_arlima.pdf --out $R/pages/vol6_arlima.jsonl --pages 1-12
$B --json --root . witness strip   _sources/vol6_arlima.pdf --out $R/textfree/vol6_arlima.pdf

for v in vol1_1923_umich vol6_arlima; do
  for n in 1 2; do
    $B --json --root . witness project $R/pages/$v.jsonl --out $R/flow/${v}_run$n.jsonl
  done
done

$B --json --root . witness check $R/registry.json
$B --json --root . witness check $R/check-negative/registry.json   # 预期退出 1
```

页图复核（只读，Python + PyMuPDF）：

```python
import pymupdf, hashlib
a, b = pymupdf.open("_sources/vol1_1923_umich.pdf"), pymupdf.open(".../textfree/vol1_1923_umich.pdf")
for p in (1, 6, 12):
    ha = hashlib.sha256(a[p-1].get_pixmap(dpi=150).samples).hexdigest()
    hb = hashlib.sha256(b[p-1].get_pixmap(dpi=150).samples).hexdigest()
    assert ha == hb, p
```

## 11 收尾（契约与两项加固，2026-12-24）

前置声明：本节为**追加**记录，与上文 §1–§10 的 2026-12-23 状态并存；上文 F5／F7／F9 与 §3.4、§3.3 的缺口描述按 2026-12-23 当日事实保留，处置见本节。

### 11.1 契约落文

* 新建 `specs/001-critical-en-base-text/contracts/textlayer-witness.md`，**47 条**（197 行 / 23 KB），按 `witness.rs` **实际行为**写成，非按设想。据此关闭 F5。
* 落文时与上文若干表述对齐差异（以上文为准的旧假设在此纠正）：① `pages.jsonl` 有 `notes` 字段；② `garbage` 页允许 `text` 非空（部分 span 可解码）；③ `strip` 的守恒违例走退出 **3**（`E_DATA`），不是 1；④ `project` 的**重复** `scan_page` 仍走 `E_DATA`（退出 3），只有**断页**走 `E_WIT_PAGE_SEQ`（退出 1）；⑤ `extract` 全页 `garbage` 仍退出 0。
* 契约 §8（条 37–46）照实列未覆盖项，与上文 §7 F6／F7／F8、§8 未覆盖清单一一对应，未把未修项写成承诺。

### 11.2 两项缺口处置：**均已修**（各带单测）

| 编号 | 缺口 | 处置 | 新测试 |
| --- | --- | --- | --- |
| G1 | `check` 不重抽 textfree，含文字的 PDF 连同哈希登记即可蒙过（上文 F7） | **已修**：`witness check` 增可选 `--textfree <pdf>`。目标须存在（否则退出 2）、须为登记册中某条 `textfree`（规范化路径比较；未登记报 `E_WIT_UNREGISTERED`、退出 1、不抽取）；整本逐页重抽，任一页 `text` 去空白非空即 `E_WIT_RESIDUAL_TEXT`、退出 1；累计 10 页残留即停；`garbage` 空文本页只报 `W_WIT_TEXTFREE_UNDECODED`。`data.textfree_audit＝{path,registered,audited,pdf_pages,residual_pages,residual_chars,undecoded_pages}` | `check_textfree_audit_flags_residual_text_and_accepts_stripped_copy`、`check_textfree_audit_rejects_unregistered_and_missing_copies`；并扩 `cli_registers_witness_subcommands` 解析 `check --textfree` |
| G2 | `project` 遇缺页静默分段、全空/断页无从区分（上文 F9） | **已修**：排序后校验 `scan_page` 逐页连续（允许起始≠1，以支持抽样区间）；断口报 `E_WIT_PAGE_SEQ`、退出 **1**、`written=false`、**不写输出文件**；互不连续的现状以 `a→b` 列出（超 10 处截断） | `project_rejects_non_contiguous_scan_pages`（1,2,4 → 退出 1、报码、输出不存在） |

改动位置仅 `thorndike-core/src/witness.rs`：`WitnessWhat::Check` 增 `textfree: Option<PathBuf>` 与 `run` 分派、`check_cmd` 增参与前置存在性检查、`RegisteredFiles` 增 `textfree_paths`、新增 `same_path`／`audit_textfree`、`project_cmd` 内断页判定、测试模块。`cli.rs` **未改**（参数定义在 `witness.rs` 的 `WitnessWhat` 枚举内，`Command::Witness` 注册原已存在）。

### 11.3 门禁（最终代码，全绿）

| 命令 | 结果 |
| --- | --- |
| `cargo fmt --check` | 通过（先 `cargo fmt`，复跑无差异） |
| `cargo clippy -p thorndike-core --all-targets --locked -- -D warnings -D unsafe_code` | 通过，无 warning |
| `cargo test -p thorndike-core --locked` | 通过：库 **172** + CLI 集成 6 + TEI 集成 2 ＝ **180**，0 failed（原 177，+3） |
| `cargo deny check` | `advisories ok, bans ok, licenses ok, sources ok` |

未降门禁；无新增依赖（`--textfree` 复用 `extract_page` 与既有 lopdf／sha2）。

### 11.4 未做与遗留

* 按要求**未重跑**两本试金石全卷；上文 §4–§6 的实测数据仍为 2026-12-23 二进制所产，本轮只改 `check`／`project`，`extract`／`strip` 代码路径未动。
* `check --textfree` **尚未对 886／796 页真书跑**（单测只用合成单页 PDF；整本重抽为分钟级、加上试金石成本约束）。投入运营时建议对 registry 中每份 `textfree` 各跑一次并留日志：预期 0 残留；若有 `garbage` 页，会以 `W_WIT_TEXTFREE_UNDECODED` 暴露而非误判绿。（**2026-12-24 补**：已对两本各跑一次，含五类谓词与 `--original`，见 §12.3。）
* 仍列边界（契约条 37–46）：`/ToUnicode` 整段损坏静默回退、注记/表单/Type3/`ActualText`/加密、页框继承、Form 剥离的真实书证据、内联图像、版式启发式、`strip` 字节确定性、`from>1` 跨度不校验、抽检无页范围抽样。均注原因（缺样本／需自写 CMap 解析／成本），未修。
* 契约条 47 即回退口径：删契约与 `witness` 四命令，原件与正本零影响。

## 12 剥离后残留审计（2026-12-24，扩五类谓词）

前置声明：本节为**追加**记录。上文 §3.4 与 §11.2 G1 所述 `check --textfree` 止于「重抽文字」一类；本节记扩为五类后的实现、单测与真书实测。改动文件仅 `thorndike-core/src/witness.rs`、`contracts/textlayer-witness.md`、本报告；`cli.rs`／`lib.rs`／`content.rs` **未动**（`--original` 定义在 `witness.rs` 的 `WitnessWhat` 枚举内，`Command::Witness` 注册原已存在）。

### 12.1 新增谓词与错误码

| # | 谓词（判违例） | 错误码 | 实现 |
| --- | --- | --- | --- |
| 1 | 副本整本重抽仍有非空文字（原有，不变） | `E_WIT_RESIDUAL_TEXT` | `audit_textfree` 逐页 `extract_page` |
| 2 | 副本页面 `/Annots` 条目总数 > 0（注释外观流 `/AP` 可藏文字） | `E_WIT_TEXTFREE_ANNOT` | `annot_counts`：逐页取 `/Annots`（解一层引用）计长 |
| 3 | 副本 `/Root /Names /EmbeddedFiles` 非空（OCR 结果可作附件嵌入） | `E_WIT_TEXTFREE_EMBED` | `embedded_file_count`：名称树 `/Names` 成对数组取半，`/Kids` 递归（深度上限 8） |
| 4 | 副本内容流（含可达 Form XObject）出现带 `/ActualText` 的标记内容 | `E_WIT_TEXTFREE_ACTUALTEXT` | `actualtext_findings`：`BDC`／`DP` 属性字典（内联，或经 `/Resources /Properties` 命名）含 `/ActualText`；流解不开时退回字节探测并报 `W_WIT_TEXTFREE_SCAN` 告警 |
| 5 | 副本与原件逐页页框不一致（`--original` 给定时） | `E_WIT_TEXTFREE_BOX` | `box_differences`：`MediaBox`／`CropBox`／`BleedBox`／`TrimBox`／`ArtBox` 直接值 `f64` 精确比对（同契约条 22 口径）；页数不等亦报 |

参数：`--original <pdf>`（clap `requires = "textfree"`；运行时只给 `--original` 亦报 `E_DATA`、退出 3；文件不存在退出 2）。`data.textfree_audit` 增 `original`／`annots`／`embedded_files`／`actualtext`／`boxes_match`／`box_check`，并把 `pdf_pages` 同记一份 `pages`。`box_check`＝`ok`／`mismatch`／`skipped`（缺原件）／`error`（原件载入失败，另报 `E_WIT_PDF_LOAD`）；`boxes_match` 为 `true`／`false`／`null`（`skipped` 与 `error` 均 `null`）。页框先算原件、算完即放，再载副本，峰值内存不叠加两份整本 PDF。契约相应改写：条 5、6、7、12、35（扩表）、36（②改为「页框比对为唯一例外」并增⑬）、38、46、变更记录；条数仍 47。

### 12.2 单测（每条谓词至少 1 项，均为合成夹具）

| 测试 | 夹具 | 断言 |
| --- | --- | --- |
| `check_textfree_audit_flags_page_annotations` | 剥离副本加一个 `/Annots` 文本注记 | 退出 1、`E_WIT_TEXTFREE_ANNOT`、`annots=1`、`pages=1` |
| `check_textfree_audit_flags_embedded_files` | 副本 catalog 挂 `/Names/EmbeddedFiles`（含 Filespec 与 EmbeddedFile 流） | 退出 1、`E_WIT_TEXTFREE_EMBED`、`embedded_files=1` |
| `check_textfree_audit_flags_actualtext_marked_content` | 源页内容改为 `/Span << /ActualText (…) >> BDC … Tj … EMC`，先 `strip` | 副本仍含 `/ActualText` 字节且无 `Tj`；退出 1、`E_WIT_TEXTFREE_ACTUALTEXT`、`actualtext=1`、`residual_pages=0` |
| `check_textfree_audit_compares_boxes_with_original` | 同源副本 + 改 `MediaBox` 的副本 | 缺原件→`box_check=skipped`、`boxes_match=null`、退出 0；同框→`ok`／`true`、`original` 记相对路径；改框→`mismatch`／`false`、退出 1、`E_WIT_TEXTFREE_BOX`；只给 `--original`→`E_DATA` 退出 3 |
| `check_textfree_audit_flags_residual_text_and_accepts_stripped_copy`（扩断言） | 原有正控 | 干净副本 `annots`／`embedded_files`／`actualtext` 均 0、`box_check=skipped` |
| `cli_registers_witness_subcommands`（扩断言） | — | `check --textfree --original` 可解析并落到 `original`；缺 `--textfree` 时解析失败 |

### 12.3 真书抽检（两本既有剥离副本）

二进制：`target/release/thorndike.exe`（`thorndike 0.1.0`，4,727,808 B，SHA-256 `dd71e23ab8f42b6379ccd3d527dc82377de3b5be3858c301348eb776f664c730`）。命令（仓库根）：

```bash
R=specs/001-critical-en-base-text/results/001-k1-tool
./target/release/thorndike.exe --json --root . witness check $R/registry.json \
  --textfree $R/textfree/vol1_1923_umich.pdf --original _sources/vol1_1923_umich.pdf
./target/release/thorndike.exe --json --root . witness check $R/registry.json \
  --textfree $R/textfree/vol6_arlima.pdf  --original _sources/vol6_arlima.pdf
```

| 卷 | 页 | `annots` | `embedded_files` | `actualtext` | `boxes_match` | `box_check` | 残留页／字符 | `garbage` 页 | 退出 | 耗时 |
| --- | ---: | ---: | ---: | ---: | --- | --- | --- | ---: | ---: | --- |
| I `vol1_1923_umich` | 886 | 0 | 0 | 0 | true | ok | 0／0 | 0 | 0 | 24.3 s |
| VI `vol6_arlima` | 796 | 0 | 0 | 0 | true | ok | 0／0 | 0 | 0 | 17.6 s |

两本均无 error、无 warning。卷 I 的 `textfree_audit` 原样：

```json
{"path":"specs/001-critical-en-base-text/results/001-k1-tool/textfree/vol1_1923_umich.pdf","registered":true,"audited":true,
 "original":"_sources/vol1_1923_umich.pdf","pdf_pages":886,"pages":886,"annots":0,"embedded_files":0,"actualtext":0,
 "boxes_match":true,"box_check":"ok","residual_pages":0,"residual_chars":0,"undecoded_pages":0}
```

独立核对（PyMuPDF 2.2／MuPDF 1.28.6，只读）：四份文件（两本原件＋两份副本）`page.annots()` 合计 0、`doc.embfile_count()` 0；页数 886／796 与工具一致；`page.mediabox` 逐页去重后卷 I 766 种、卷 VI 10 种（页框显式且非均一）；扫描覆盖 886／796 条页面内容流与 0／796 个 `/Subtype /Form` 流，解压后搜 `/ActualText` 均为 0。故「四项全 0」不是空转，且与本轮负面单测（合成夹具逐项触发）互补。

### 12.4 门禁（最终代码）

| 命令 | 结果 |
| --- | --- |
| `cargo fmt --check` | 通过（先 `rustfmt --edition 2024` 只格式化 `witness.rs`，复跑无差异） |
| `cargo clippy -p thorndike-core --all-targets --locked -- -D warnings -D unsafe_code` | 通过，无 warning |
| `cargo test -p thorndike-core --locked` | 通过：库 **182** ＋ CLI 集成 6 ＋ TEI 集成 2 ＝ **190**，0 failed |
| `cargo deny check` | `advisories ok, bans ok, licenses ok, sources ok` |

测试数归属：HEAD 基线 180（库 172＋CLI 6＋TEI 2）；进场时工作树已为 185（另一会话并 `content.rs` 5 项）；本轮 **+4** 库测试（`witness.rs` 14→18）；收尾时 190（另一会话随后在 `cli.rs` 再 +1）。未降低任何既有测试，未新增依赖，无 `unsafe`。

### 12.5 边界与未做

* `strip` **不清除**注记、附件、`/ActualText`、页框，故带这些载体的副本必被审计判违例（不是静默通过）。本项目两卷无这些载体，实测四项全 0。
* 仍无谓词：AcroForm 字段与表单外观、Type3 字体 `CharProcs`、Pattern 内容流、加密 PDF；`/ActualText` 只认 `BDC`／`DP` 的属性字典（`StructTreeRoot` 等其他写法不查）；页框只读直接值，继承式页面仍可能空转（契约条 39 未解）。
* 内容流解不开时 `/ActualText` 走字节探测，可能误报（宁误报不漏报）；扫描失败只告警 `W_WIT_TEXTFREE_SCAN`，不改退出码。
* 未重跑 `extract`／`strip`／`project`（代码路径未动，仅审计侧新增函数）；§4–§6、§11 的既有实测数据仍为 2026-12-23／前一版二进制所产。
* 成本：两卷审计 24.3 s／17.6 s（含两本 SHA-256 与整本页框比对）；`--original` 需多载入原件一次（算完即放）。
