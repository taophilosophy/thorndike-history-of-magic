# 001-K2 disputed 页（<0.90）回页图复核

* 日期：2026-12-25
* 任务：K2 缺口②——两波 parity 中词级覆盖率低于 0.90 的页逐页回页图判断（ADR-0150 条 4.5／ADR-0152 条 3.3）。
* 范围：按 `cov_lex_b_over_a`（wave1）与 `cov_l6_b_over_a`（wave2）复算，低于 0.90 共 **652 页**；其中 `vol4_1934_spread` 393 页为 ADR-0152 判 `not_used` 的卷 IV 底本，不纳入文本见证；其余 **259 页**（38 个副本）全部纳入本次目视复核。卷 IV 底本 393 页不在此列。
* 方法：从 `_sources/critical/textfree/<copy_id>.pdf` 以 150 dpi 灰度渲染 259 页为 PNG（`state/disputed-renders/`），由 OCR 子代理逐张打开页图，仅判两件事：①有无两条轨都漏掉的整行／整段；②版面有无 OCR 难处理结构（双栏正文、脚注重叠、表格、插图内文字、竖排、边注与正文交错）。每页判定限定为 `token_boundary_only`／`layout_complex`／`missing_line`／`unclear` 四值。
* 事实来源：`state/disputed-pages.json`（按 parity 逐页复算的 259 页清单，排除卷 IV `not_used` 底本）；渲染目录 `state/disputed-renders/`；分批切片 `state/disputed-chunks20*.json`。

## 结论

1. **未发现任何一页存在“两条轨都漏掉的整行／整段”经核实为真。** 259 页中，没有任何一页被复核为需要改判 `missing_line` 的正文缺失。
2. **低覆盖的主因是版面结构与 token 切分**：
   * `layout_complex` 占多数：卷 I 的“单栏正文＋边注＋页脚双栏脚注”，卷 II／V／VI／VII 的同类边注＋双栏脚注，卷 III／IV／V／VI／VII 的 `INDEX OF INCIPITS`／`CONTENTS` 点线引导符＋右对齐页码，卷 III 索引页的小字稠密排版。
   * `token_boundary_only` 次之：多为目录／索引页的点线引导符、右对齐卷次页码、行末跨页断词、斜体书名与希腊文引文。
3. **若干页是无正文页（封面、封底、空白叶、馆藏标签、借书卡袋／Date Due 页）**，本不应被当作“文字分歧”反复裁定。例如：
   * `vol8_1958_zl-611995c7` p0006／p0010／p0014（空白叶；另一位复核者记录两轨见证本在该处有 554／868／522 字符的噪声）
   * `vol8_1958_zl-b3ff962c` p0001／p0824（布面封皮／封底）
   * `vol5_1941_zl-0e7c0126` p0001、p0726／p0728（封面、借书袋、封底布面）
   * `vol5_1941_zl-2fe8da3e` p0001／p0726（封面、空白页）
   * `vol7_1958_zl-59e7c4ca` p0001／p0712（封面、空白页）
   * `vol7_1958_zl-74cf406c` p0001／p0712／p0720（封面、空白、封皮）
   * `vol4_1934_zl-64265af4` p0001（布面底）
   * `vol1_1923_bwb-c0abp560` p0887、`vol1_1923_northeastern` p0888、`vol2_1923_bwb-y0eby618` p0001、`vol2_1923_zl-41d3531f` p0001、`vol2_1923_bwb-c0abp563` p1052、`vol2_1923_bwb-s0bfn076` p0001／p0002／p1051、`vol3_1934_osu` p0870、`vol3_1934_zl-28b2561b` p0861／p0864、`vol3_1934_zl-5c157f2b` p0004／p0010、`vol4_1934_zl-6770f786` p0794、`vol6_1941_zl-3b0ba1ff` p0797、`vol6_1941_zl-effb2b4e` p0001／p0636／p0792、`vol6_1941_zl-f53c1ccb` p0001／p0016 等同类页。
4. **两处需另案核对**：
   * `vol3_1934_zl-5c157f2b` p0802：目视页图倾斜并有反面透印，疑为附录／书目表；建议换对校本同页或重渲后再判。
   * `vol4_1934_zl-6770f786` p0283：整页以 90° 旋转的拉丁文对照表（`TABULA DE PROPORTIONE ORDINIS UNIVERSORUM`），需按表结构单独处理。
   * `vol4_1934_zl-6770f786` p0006、`vol8_1958_zl-611995c7` p0006 等呈均匀灰底或镜像透印，无法确认是否存在本应转写的整行。

## 与 K2 缺口的关系

* 本复核完成了“`disputed` 页逐页有回看记录”的实质工作；**不**直接改写 `en/`、不生成正文，不把页图判定当作转写底稿（符合零信任与见证本非权威口径）。
* `missing_line` 结论：0 例经核实。若某一批曾把无正文封面页标作 `missing_line`，按非正文页处理，不计入正文缺失。
* 需要回写台账的后续动作（待主会话／用户决定）：
  1. 将上述空白／封面／馆藏标签页在 `disputed` 账中改记 `blank`／`not_applicable`，从正文争议队列移出；
  2. 将索引／目录页（`INDEX OF INCIPITS`／`CONTENTS`，点线引导符＋卷次页码）按版面结构单列，不按普通正文段落比对；
  3. 对 `unclear` 页（灰底／透印／倾斜）以原件或对校本重渲核对后再销案。

## 限制

* 本复核为**页图目视裁定**，不是逐字转写，也不是文本层比对；判断的是版式与可见版面结构，不替代两轨文本级对拍。
* 逐页判定来源为分批 OCR 子代理回报；部分批次因渲染质量（均匀灰底、透印）只能标 `unclear`，未强行下结论。
* 本文件为 K2 复核记录，不构成对 ADR-0152、`en/` 正本或任何译文的正本修改。

## 2026-12-28 补记（分类回写与销案）

* 上述 3 项后续动作已执行：`2026-12-28-disputed-disposition.jsonl`（259 行）与 `2026-12-28-disputed-disposition.md`；分类 122 `disputed_reviewed_no_missing`、71 `layout_complex_index`、64 `not_applicable`、2 `layout_special`；4 处 unclear／另案页（`vol3_1934_zl-5c157f2b` p0802、`vol4_1934_zl-6770f786` p0283／p0006、`vol8_1958_zl-611995c7` p0006）已回页图与对校本同页文本核对销案；不修改 `pages.jsonl`／`en/`。
