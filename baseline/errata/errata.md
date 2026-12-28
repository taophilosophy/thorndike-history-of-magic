# 全局勘误表

> 本文件由 `thorndike errata render` 从 `baseline/errata/errata.jsonl` 生成，禁止手改。
> 机器事实源与字段契约见 `baseline/errata/errata.schema.json` 与 `specs/001-critical-en-base-text/contracts/errata-jsonl.md`。

## 内部原则

1. 以重印或再版的为默认正确文本，通常不必专门加注。
2. 明显的语法疏忽、重复、漏字等“手滑”性质的错误，按翻译通行做法在译文中直接改正，通常不出注。
3. 仅对影响学术理解的实质性差异或残留错误出注。
4. 所有差异（手滑、实质性差异、残留错误与纯排版差异）均登记于本表。
5. **差异来源分两类**：`printing_variant` 为两印（初印与重印／再版）真实异文，按 D-16 取重印读法；`transcription_error` 为两印读法一致而 `en/` 转写偏离，属转写缺陷、按两印共同读法改正。

## 差异性质与处置判定

| 差异性质 | 中文名称 | 处置 | 出注 |
| -------- | -------- | ---- | ---- |
| `slip_grammar` | 手滑：语法疏忽 | 译文直接改正 | 否 |
| `slip_duplication` | 手滑：重复 | 译文直接改正 | 否 |
| `slip_omission` | 手滑：漏字 | 译文直接改正 | 否 |
| `slip_typo` | 手滑：拼写／排印 | 译文直接改正 | 否 |
| `substantive` | 实质性差异 | 出注 | 是 |
| `residual_error` | 残留错误 | 出注 | 是 |
| `typesetting_only` | 纯排版差异 | 仅登记 | 否 |
| `other` | 其他（备注说明） | 待裁定 | 否 |

## 汇总

| 卷 | 差异条数 | 两印异文 | 转写偏离 | 需出注 | 直接改正 | 仅登记 | 待裁定 |
| -- | -------- | -------- | -------- | ------ | -------- | ------ | ------ |
| I | 10 | 1 | 8 | 0 | 9 | 1 | 0 |
| IV | 4 | 4 | 0 | 0 | 4 | 0 | 0 |

## 卷 I（1）

| 编号 | 印刷页 | 章 | 位置 | 初印读法（版本） | 重印／再版读法（版本） | 默认正确文本（来源） | 差异性质 | 差异来源 | 处置 | 状态 | 凭证 | 登记与备注 |
| ---- | ------ | -- | ---- | ---------------- | ---------------------- | -------------------- | -------- | -------- | ---- | ---- | ---- | ---------- |
| `E-0013` | `2` | I Introduction | 脚注 fn2-1 左栏（Hansen 书名） | `Hexenprocess`（First edition, first printing, Macmillan, 1923；`vol1_1923_umich`） | `Hexenprocess`（Second Printing with corrections, Macmillan, 1929；`vol1_1929_dli`） | `Hexenprocess`（重印／再版） | 手滑：拼写／排印 | 转写偏离 | 译文直接改正（不出注） | 已核实 | 2026-12-23 双印直读比对：1923 初印 state/audit-vol1-1923/ 与 1929 二印 state/audit-vol1-1929/ 页图；specs/001-critical-en-base-text/results/2026-12-23-d1-vol1-ch1-adjudication.md | 登记 2026-12-23；两印均 process（c）；en 的 prozess 系按现代德语正字回改，非原书读法。 |
| `E-0005` | `4` | I Introduction | 正文 “Definition of magic” 段（Sumerian/Turanian 词） | `unga`（First edition, first printing, Macmillan, 1923；`vol1_1923_umich`） | `unga`（Second Printing with corrections, Macmillan, 1929；`vol1_1929_dli`） | `unga`（重印／再版） | 手滑：拼写／排印 | 转写偏离 | 译文直接改正（不出注） | 已核实 | 2026-12-23 双印直读比对：1923 初印 state/audit-vol1-1923/ 与 1929 二印 state/audit-vol1-1929/ 页图；specs/001-critical-en-base-text/results/2026-12-23-d1-vol1-ch1-adjudication.md | 登记 2026-12-23；初印与二印均作 unga；en 的 umga 系转写误读。 |
| `E-0006` | `7` | I Introduction | 脚注 fn7-1 左栏（Groff 条目内） | `l’institut égyptien`（First edition, first printing, Macmillan, 1923；`vol1_1923_umich`） | `l’institut égyptien`（Second Printing with corrections, Macmillan, 1929；`vol1_1929_dli`） | `l’institut égyptien`（重印／再版） | 手滑：拼写／排印 | 转写偏离 | 译文直接改正（不出注） | 已核实 | 2026-12-23 双印直读比对：1923 初印 state/audit-vol1-1923/ 与 1929 二印 state/audit-vol1-1929/ 页图；specs/001-critical-en-base-text/results/2026-12-23-d1-vol1-ch1-adjudication.md | 登记 2026-12-23；两印均小写 institut；en 大写系转写规范化过头。 |
| `E-0007` | `8` | I Introduction | 脚注 fn8-3 | `Budge, pp. xiii-xiv.`（First edition, first printing, Macmillan, 1923；`vol1_1923_umich`） | `Budge, pp. xiii-xiv.`（Second Printing with corrections, Macmillan, 1929；`vol1_1929_dli`） | `Budge, pp. xiii-xiv.`（重印／再版） | 手滑：拼写／排印 | 转写偏离 | 译文直接改正（不出注） | 已核实 | 2026-12-23 双印直读比对：1923 初印 state/audit-vol1-1923/ 与 1929 二印 state/audit-vol1-1929/ 页图；specs/001-critical-en-base-text/results/2026-12-23-d1-vol1-ch1-adjudication.md | 登记 2026-12-23；两印均 xiii-xiv；en 的 xxiii-xxiv 多一个 x。 |
| `E-0008` | `9` | I Introduction | 脚注 fn9-5 右栏（Breasted 页码） | `pp. 309-70`（First edition, first printing, Macmillan, 1923；`vol1_1923_umich`） | `pp. 369-70`（Second Printing with corrections, Macmillan, 1929；`vol1_1929_dli`） | `pp. 369-70`（重印／再版） | 手滑：拼写／排印 | 两印异文 | 译文直接改正（不出注） | 已核实 | 2026-12-23 双印直读比对：1923 初印 state/audit-vol1-1923/ 与 1929 二印 state/audit-vol1-1929/ 页图；specs/001-critical-en-base-text/results/2026-12-23-d1-vol1-ch1-adjudication.md | 登记 2026-12-23；两印真实异文：1923 初印 309-70，1929 二印订正为 369-70；按 D-16 取二印。 |
| `E-0009` | `10` | I Introduction | 脚注 fn10-6 右栏（Holmes & Kitterman 书名） | `Medicine in Ancient Egypt; the Hieratic Material`（First edition, first printing, Macmillan, 1923；`vol1_1923_umich`） | `Medicine in Ancient Egypt; the Hieratic Material`（Second Printing with corrections, Macmillan, 1929；`vol1_1929_dli`） | `Medicine in Ancient Egypt; the Hieratic Material`（重印／再版） | 手滑：拼写／排印 | 转写偏离 | 译文直接改正（不出注） | 已核实 | 2026-12-23 双印直读比对：1923 初印 state/audit-vol1-1923/ 与 1929 二印 state/audit-vol1-1929/ 页图；specs/001-critical-en-base-text/results/2026-12-23-d1-vol1-ch1-adjudication.md | 登记 2026-12-23；两印均分号；en 冒号系转写误。 |
| `E-0010` | `10` | I Introduction | 脚注 fn10-6 右栏（出版项标点） | `Cincinnati, 1914. 34 pp.`（First edition, first printing, Macmillan, 1923；`vol1_1923_umich`） | `Cincinnati, 1914. 34 pp.`（Second Printing with corrections, Macmillan, 1929；`vol1_1929_dli`） | `Cincinnati, 1914. 34 pp.`（重印／再版） | 手滑：拼写／排印 | 转写偏离 | 译文直接改正（不出注） | 已核实 | 2026-12-23 双印直读比对：1923 初印 state/audit-vol1-1923/ 与 1929 二印 state/audit-vol1-1929/ 页图；specs/001-critical-en-base-text/results/2026-12-23-d1-vol1-ch1-adjudication.md | 登记 2026-12-23；两印均 1914 后句点；en 逗号系转写误。 |
| `E-0011` | `10` | I Introduction | 脚注 fn10-7 姓氏 | `H. L. Lüring`（First edition, first printing, Macmillan, 1923；`vol1_1923_umich`） | `H. L. Lüring`（Second Printing with corrections, Macmillan, 1929；`vol1_1929_dli`） | `H. L. Lüring`（重印／再版） | 手滑：拼写／排印 | 转写偏离 | 译文直接改正（不出注） | 已核实 | 2026-12-23 双印直读比对：1923 初印 state/audit-vol1-1923/ 与 1929 二印 state/audit-vol1-1929/ 页图；specs/001-critical-en-base-text/results/2026-12-23-d1-vol1-ch1-adjudication.md | 登记 2026-12-23；两印均 Lüring（u 加变音）；en 的 Löring（o）系转写误读。 |
| `E-0012` | `11` | I Introduction | 脚注 fn10-7 续文（G. Ebers 文章标题） | `Ein Kyphirecept aus dem Papyrus Ebers`（First edition, first printing, Macmillan, 1923；`vol1_1923_umich`） | `Ein Kyphirecept aus dem Papyrus Ebers`（Second Printing with corrections, Macmillan, 1929；`vol1_1929_dli`） | `Ein Kyphirecept aus dem Papyrus Ebers`（重印／再版） | 手滑：拼写／排印 | 转写偏离 | 译文直接改正（不出注） | 已核实 | 2026-12-23 双印直读比对：1923 初印 state/audit-vol1-1923/ 与 1929 二印 state/audit-vol1-1929/ 页图；specs/001-critical-en-base-text/results/2026-12-23-d1-vol1-ch1-adjudication.md | 登记 2026-12-23；两印均 Kyphirecept（跨行 Ein Ky-/phirecept）；en 的 Kopferecept 系词形误读。 |
| `E-1001` | `vi` | Front Matter（Contents） | 目录页第 1 条章题（CONTENTS） | `II. Neo-Platonism and Its Relations to Astrology and Theurgy`（First edition, first printing, Macmillan, 1923；`vol1_1923_umich`） | `II. Neo-Platonism and Its Relations to Astrology and Theurgy`（Reprinted with corrections, August 1929；`vol1_1929_dli`） | `11. Neo-Platonism and Its Relations to Astrology and Theurgy`（初印） | 手滑：拼写／排印 | 目录排印错误 | 仅登记（不出注） | 已核实 | 页图核验：卷 I 底本 scan 10（印刷 p.vi）与 1929 订正二印同印 II.；该条位于第 10 章与第 12 章之间，章序实为 11；baseline/toc.json 卷 I 该条 chapter=11、heading 保留原印 II. | 登记 2026-12-29；原书目录误印章号 II.，实为第 11 章；初印与 1929 二印同误，不属异文；正文与章文件按第 11 章，目录页照录原印并加此登记（D-23／ADR-0162） |

## 卷 IV（4）

| 编号 | 印刷页 | 章 | 位置 | 初印读法（版本） | 重印／再版读法（版本） | 默认正确文本（来源） | 差异性质 | 差异来源 | 处置 | 状态 | 凭证 | 登记与备注 |
| ---- | ------ | -- | ---- | ---------------- | ---------------------- | -------------------- | -------- | -------- | ---- | ---- | ---- | ---------- |
| `E-0001` | `395` | （待逐段比较补全） | 页脚（foot） | `Paris, 1547`（First edition, first printing, Columbia University Press, 1934；`vol4_1934_spread`） | `Paris, 1549`（Third printing, Columbia University Press, 1960；`vol4_1960_dli`） | `Paris, 1549`（重印／再版） | 手滑：拼写／排印 | 两印异文 | 译文直接改正（不出注） | 已登记 | 2026-12-22 页图核验记录（baseline/sources.json 卷 IV verification.notes；_sources/audit/baseline_verification-vol4-2026-12-22.md）；state/vol4_diff 页图裁片 | 登记 2026-12-22；1960 三印订正年份。具体章、段落与语境待 C／D 组逐段比较补全。 |
| `E-0002` | `430` | （待逐段比较补全） | 页脚（foot） | `de comete`（First edition, first printing, Columbia University Press, 1934；`vol4_1934_spread`） | `cometa`（Third printing, Columbia University Press, 1960；`vol4_1960_dli`） | `cometa`（重印／再版） | 手滑：拼写／排印 | 两印异文 | 译文直接改正（不出注） | 已登记 | 2026-12-22 页图核验记录（baseline/sources.json 卷 IV verification.notes；_sources/audit/baseline_verification-vol4-2026-12-22.md）；state/vol4_diff 页图裁片 | 登记 2026-12-22；1960 三印订正拉丁文词形。具体章、段落与语境待 C／D 组逐段比较补全。 |
| `E-0003` | `483` | （待逐段比较补全） | 页首（top） | `Pietromellaria`（First edition, first printing, Columbia University Press, 1934；`vol4_1934_spread`） | `Pietramellaria`（Third printing, Columbia University Press, 1960；`vol4_1960_dli`） | `Pietramellaria`（重印／再版） | 手滑：拼写／排印 | 两印异文 | 译文直接改正（不出注） | 已登记 | 2026-12-22 页图核验记录（baseline/sources.json 卷 IV verification.notes；_sources/audit/baseline_verification-vol4-2026-12-22.md）；state/vol4_diff 页图裁片 | 登记 2026-12-22；1960 三印订正人名拼写。具体章、段落与语境待 C／D 组逐段比较补全。 |
| `E-0004` | `605` | （待逐段比较补全） | 正文中部（mid） | `Montagna`（First edition, first printing, Columbia University Press, 1934；`vol4_1934_spread`） | `Montagnana`（Third printing, Columbia University Press, 1960；`vol4_1960_dli`） | `Montagnana`（重印／再版） | 手滑：漏字 | 两印异文 | 译文直接改正（不出注） | 已登记 | 2026-12-22 页图核验记录（baseline/sources.json 卷 IV verification.notes；_sources/audit/baseline_verification-vol4-2026-12-22.md）；state/vol4_diff 页图裁片 | 登记 2026-12-22；1960 三印订正人名漏字。具体章、段落与语境待 C／D 组逐段比较补全。 |
