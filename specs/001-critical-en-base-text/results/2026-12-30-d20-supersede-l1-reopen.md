# D-20 撤销与 L1 重开（表／图实例实证）

日期：2026-12-30 | 依据：用户裁定 Q1 选项 A（2026-12-30 “全部批准，今天全修”）| 前序：D-20（2026-12-24）

## 事实前提已证伪

D-20 的裁定前提是“八卷 6,271 页三路普查未发现 `table`／`figure`／`formula`／`chemical`／`symbol_run`／`music` 六类实例”。该前提不成立。

**实证实例（本次独立核验，非引用他人结论）**

| 项 | 内容 |
| --- | --- |
| 底本 | `vol4_1934_spread`（卷 IV 1934 初印对开，ADR-0144） |
| 扫描页 | 139（跨页拍：左半印刷 p.260，右半印刷 p.261） |
| 内容 | 右半为**整页 90° 旋转的表** `TABULA DE PROPORTIONE ORDINIS UNIVERSORUM`：六组栏（`ESSE PRIMARUM`／`ESSE ASSISTENS`／`ESSE PROCIDENS`／`ESSE DISTANS`／`ORDO INTELLIGENTIUM`／`ORDO YMAGINABILIUM`／`ORDO SENSUALIUM`／`ORDO MIXTORUM`／`ESSE INFIMUM`／`ESSE SUPREMUM` 等），逐格为拉丁文层级名 |
| 正文指认 | 同页左半印刷 p.260 脚注 32 印有 `* Ibid., fol. 137v. For the chart see opposite page.` |
| 图注文字 | 正文 p.260 倒数第 5 行 `But the chart itself will make matters clearer.` |
| 取证方式 | `pymupdf` 渲染 110 dpi，主会话目视（图见 `state/001-lane-V1.2/` 外的临时目录，已清理）；底本 PDF 该页无文本层（`get_text` 长度 0），故普查的文本层关键词路径天然扫不到 |
| 类型判定 | `table`（旋转整页排表，六组双向层级矩阵）＋`layout_special`（90° 旋转）；不含图版，`figure` 另待查 |

**D-20 漏检根因（逐条）**

1. **只扫 8 本底本**（12.58% 页覆盖率）：`content-forms.md` 要求逐页登记，8 本底本之外的 50 本对校本同样可能有表／图。
2. **卷 II／VI 底本无文本层**（1,850 页）未做图形扫描，文本层关键词路径对它们为零。
3. **候选截断** `rows[:60]`：列间空隙候选各卷 57–60 条，恰好卡在截断边界，真实排表可能被截掉。
4. **墨量阈值 `ink>0.3`**：该表为浅色细线框排表，墨量低于阈值。
5. **卷 IV 正文 0 页目视**：普查的定向目视名单不含卷 IV 正文，p.260／p.261 从未被看过。
6. **`layout_special` 与 `content_types` 割裂**：K2 已把该页判为 `layout_special`（`kind=rotated_latin_table`，见 `results/001-k2/2026-12-28-disputed-disposition.jsonl` 第 218 行），但该判定从未回流到 `content_types`，L1 的 `not_applicable` 与 K2 的 `layout_special` 在同一仓库内并存而不矛盾报警。

## 裁定（Q1 选项 A）

1. **撤销 D-20 的 `not_applicable`**：`results/2026-12-24-l1-not-applicable.json` 改为 `superseded`，保留原文件不删（历史留痕），新增本文件为取代记录。
2. **L1 重开，L2–L4 恢复**：L2–L4 不再是“无对象、保留为保险”，而与 B／E／F 组同步执行；凡 lane 首遇表／图／公式／化学式／符号串／乐谱页，按 `content-forms.md` §1–9 建台账。
3. **卷 IV p.261 立即建表台账**：`baseline/transcription/vol4/content.jsonl` 登记该表（`content_type=table`、`render_mode` 见契约、`scan_page=139`、`printed_page=261`、`rotation=90`、`table_structure` 说明六组栏）。该文件建在转写台账层，`en/` 正文不因本裁定改动。
4. **补检其余卷**：以“图形侧普查”（非仅文本层）重扫 58 本，逐页登记候选；本文件只立方法论与首例，重扫另立批次。

## 需同步的文件

* `spec.md`：D-20 行改“已撤销（见 `results/2026-12-30-d20-supersede-l1-reopen.md`）”并把 L1 状态由“已完成”改“重开”；rev 表增 rev 12。
* `plan.md`：阶段 1.9 与放行门改正（L1 不再“已收口”）。
* `tasks.md`：L1 改“重开（D-20 撤销）”，L2–L4 改“随 B／E／F 执行”。
* `ren-wu-shu-001.md`：L 组状态与 D-20 引用改正。
* `AGENTS.md`、`specs/README.md`、`CHANGELOG.md`：状态同步。
* `results/2026-12-24-l1-not-applicable.json`：加 `superseded_by` 字段（不删原值，保留历史）。

## 边界

未改 `en/`、`zh/`、`ru/` 正文；未改 K2 的 `disputed` 判定（该判定本身正确）；`_sources/`、`state/` 未入库。
