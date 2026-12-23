# 全局勘误表

> 本文件由 `thorndike errata render` 从 `baseline/errata/errata.jsonl` 生成，禁止手改。
> 机器事实源与字段契约见 `baseline/errata/errata.schema.json` 与 `specs/001-critical-en-base-text/contracts/errata-jsonl.md`。

## 内部原则

1. 以重印或再版的为默认正确文本，通常不必专门加注。
2. 明显的语法疏忽、重复、漏字等“手滑”性质的错误，按翻译通行做法在译文中直接改正，通常不出注。
3. 仅对影响学术理解的实质性差异或残留错误出注。
4. 所有差异（手滑、实质性差异、残留错误与纯排版差异）均登记于本表。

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

| 卷 | 差异条数 | 需出注 | 直接改正 | 仅登记 | 待裁定 |
| -- | -------- | ------ | -------- | ------ | ------ |
| IV | 4 | 0 | 4 | 0 | 0 |

## 卷 IV（4）

| 编号 | 印刷页 | 章 | 位置 | 初印读法（版本） | 重印／再版读法（版本） | 默认正确文本（来源） | 差异性质 | 处置 | 状态 | 凭证 | 登记与备注 |
| ---- | ------ | -- | ---- | ---------------- | ---------------------- | -------------------- | -------- | ---- | ---- | ---- | ---------- |
| `E-0001` | `395` | （待逐段比较补全） | 页脚（foot） | `Paris, 1547`（First edition, first printing, Columbia University Press, 1934；`vol4_1934_spread`） | `Paris, 1549`（Third printing, Columbia University Press, 1960；`vol4_1960_dli`） | `Paris, 1549`（重印／再版） | 手滑：拼写／排印 | 译文直接改正（不出注） | 已登记 | 2026-12-22 页图核验记录（baseline/sources.json 卷 IV verification.notes；_sources/audit/baseline_verification-vol4-2026-12-22.md）；state/vol4_diff 页图裁片 | 登记 2026-12-22；1960 三印订正年份。具体章、段落与语境待 C／D 组逐段比较补全。 |
| `E-0002` | `430` | （待逐段比较补全） | 页脚（foot） | `de comete`（First edition, first printing, Columbia University Press, 1934；`vol4_1934_spread`） | `cometa`（Third printing, Columbia University Press, 1960；`vol4_1960_dli`） | `cometa`（重印／再版） | 手滑：拼写／排印 | 译文直接改正（不出注） | 已登记 | 2026-12-22 页图核验记录（baseline/sources.json 卷 IV verification.notes；_sources/audit/baseline_verification-vol4-2026-12-22.md）；state/vol4_diff 页图裁片 | 登记 2026-12-22；1960 三印订正拉丁文词形。具体章、段落与语境待 C／D 组逐段比较补全。 |
| `E-0003` | `483` | （待逐段比较补全） | 页首（top） | `Pietromellaria`（First edition, first printing, Columbia University Press, 1934；`vol4_1934_spread`） | `Pietramellaria`（Third printing, Columbia University Press, 1960；`vol4_1960_dli`） | `Pietramellaria`（重印／再版） | 手滑：拼写／排印 | 译文直接改正（不出注） | 已登记 | 2026-12-22 页图核验记录（baseline/sources.json 卷 IV verification.notes；_sources/audit/baseline_verification-vol4-2026-12-22.md）；state/vol4_diff 页图裁片 | 登记 2026-12-22；1960 三印订正人名拼写。具体章、段落与语境待 C／D 组逐段比较补全。 |
| `E-0004` | `605` | （待逐段比较补全） | 正文中部（mid） | `Montagna`（First edition, first printing, Columbia University Press, 1934；`vol4_1934_spread`） | `Montagnana`（Third printing, Columbia University Press, 1960；`vol4_1960_dli`） | `Montagnana`（重印／再版） | 手滑：漏字 | 译文直接改正（不出注） | 已登记 | 2026-12-22 页图核验记录（baseline/sources.json 卷 IV verification.notes；_sources/audit/baseline_verification-vol4-2026-12-22.md）；state/vol4_diff 页图裁片 | 登记 2026-12-22；1960 三印订正人名漏字。具体章、段落与语境待 C／D 组逐段比较补全。 |
