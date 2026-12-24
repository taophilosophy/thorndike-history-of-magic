# TEI P5 校勘正本与 JSONL 投影契约（001-C0）

* 状态：生效（2026-12-21，001-C0；用户 2026-12-20 全部批准后执行）
* 上位：`specs/001-critical-en-base-text/spec.md` §3.1–§3.4；任务书 C0；TEI P5 Guidelines v4.12.0 第 13 章 Critical Apparatus（学术事实标准，非 ISO/GB）
* 工具：`thorndike tei check <FILE>`、`thorndike tei project <FILE> --out <JSONL>`（`thorndike-core/src/tei.rs`，纯 Rust，禁 `unsafe`）

## 1 目的与边界

本契约固定 `variants.tei.xml`（校勘正本）的机器可读约定与 `variants.jsonl`（禁手改投影）的字段映射，供 `thorndike-core` 校验与投影、C 组批量处理与 F 组独立复算使用。工具只做 XML 结构检查、定位校验与机械投影；不承担辨字、语义裁定或翻译（R-02／R-03）。

## 2 XML 约定（正本）

1. 根：`<TEI xmlns="http://www.tei-c.org/ns/1.0">`；须有 `<teiHeader><encodingDesc><variantEncoding method="parallel-segmentation" location="internal"/></encodingDesc></teiHeader>`。
2. 见证：`<listWit>` 下每个 `<witness xml:id="<copy_id>">` 一枚；`copy_id` 与 `results/copy-registry.json` 一致，文件内唯一。
3. 异文条目：`<app>`，属性：
   * `xml:id`＝`variant_id`：`v<卷>-p<印刷页标签>-<序号>` 或 `v<卷>-scan<扫描页>-<序号>`（卷 1–8；序号为数字）；
   * `loc`＝`para_id`：`v<卷>-p<印刷页标签>-<两位段序>` 或 `v<卷>-scan<扫描页>-<两位段序>`（如 `v1-12-03`；裸数字页同义于 `p<数字>`）；
   * `type` 或 `ana`＝`kind`：取 `wording`／`punctuation`／`numeral`／`name`／`footnote`／`table`／`structure`／`typesetting_only`／`scan_artifact`（`ana` 可带前导 `#`）；
   * 可选 `from`／`to`：跨页段落页跨度（如 `from="p12" to="p13"`），须成对出现；给出时 `from` 须等于 `loc` 的页定位，`variant_id` 的页须落在 `from..=to` 内；未给出时 `variant_id` 页须等于 `loc` 页；
   * 可选裁定字段：`verdict`（`author_revision`／`printing_correction`／`original_misprint`／`later_misprint`／`scan_artifact`／`unresolved`，缺省 `unresolved`）、`status`（`decided`／`unresolved`／`escalated`，缺省按 verdict：非 `unresolved` 为 `decided`，否则 `unresolved`）、`authority_basis`、`evidence`、`resp`、`cert`（原样入投影）。
4. 读数：每个 `<app>` 恰一个 `<lem>`，至少一个 `<rdg>`（直接子元素或置于 `<rdgGrp>` 内）；每个读数的 `wit` 以空格分隔的 `#<copy_id>` 引用，须在 `<listWit>` 中；同一见证在一个 `<app>` 内只可出现在一个读数；同一读数内不得重复。
5. 结构性缺段：改写 `<rdg wit="#…"><gap .../></rdg>`（读数文本为空，投影带 `"gap": true`）。
6. 正文结构：`<text><body>` 内可用 `<p>`、`<pb n="…"/>` 等 TEI 元素；`<pb>` 不参与定位计算（定位由 `variant_id`／`para_id`/`from`/`to` 给出）。

## 3 JSONL 投影字段

每行一个 JSON 对象（UTF-8；无 BOM；LF），按 `(para_id, variant_id)` 字典序稳定排序；同一 TEI 两次投影字节一致。

| 字段 | 类型 | 来源／说明 |
| ---- | ---- | ---------- |
| `variant_id` | string | `app@xml:id` |
| `volume` | number | 从 `variant_id` 卷号解析（1–8） |
| `printed_page` | string | `variant_id` 页标签（`p12`→`12`；`scan4`→`scan.4`） |
| `para_id` | string | `app@loc` |
| `kind` | string | `app@type` 或 `@ana` |
| `readings` | array | 每项含 `role`（`lem`／`rdg`）、`text`、`witnesses`（`copy_id` 列表）；含 `<gap>` 时增 `gap: true` |
| `verdict` | string | `app@verdict`（缺省 `unresolved`） |
| `authority_basis` | string | `app@authority_basis`（缺省空串） |
| `chosen_reading` | string | `<lem>` 文本 |
| `status` | string | `app@status`（缺省由 verdict 推导） |
| `evidence` | string | `app@evidence`（缺省空串） |
| `tei_xpath` | string | 元素路径（本地名＋同名元素 1 起序号，如 `/TEI[1]/text[1]/body[1]/p[1]/app[1]`） |
| `resp`／`cert` | string | 可选；仅在 XML 有非空属性时出现 |

`witnesses` 的值即 `copy_id`（`witness@xml:id`）。

## 4 校验与退出码

| 情况 | 退出码 | 说明 |
| ---- | -----: | ---- |
| 通过（可有告警） | 0 | `--json` 输出 `data`: `file`、`witnesses`、`apps`、`paragraphs`、`jsonl_records`（`project` 另含 `out`、`written`、`bytes`） |
| 结构／引用／定位违例 | 1 | `E_TEI_ROOT`、`E_TEI_NS`、`E_TEI_ENCODING`、`E_TEI_WITNESS`、`E_TEI_WITNESS_ID`、`E_TEI_WITNESS_DUP`、`E_TEI_APP_NONE`、`E_TEI_VARIANT_ID`、`E_TEI_VARIANT_DUP`、`E_TEI_LOC`、`E_TEI_ANCHOR`、`E_TEI_KIND`、`E_TEI_VERDICT`、`E_TEI_STATUS`、`E_TEI_LEM`、`E_TEI_RDG`、`E_TEI_WIT`、`E_TEI_WIT_REF`、`E_TEI_WIT_DUP`、`E_TEI_COUNT`、`E_TEI_NONDET` |
| 文件缺失 | 2 | `E_INPUT` |
| XML 无法解析或读写失败 | 3 | `E_DATA` |

* `project` 在结构校验有 error 时不写盘（`written=false`），不改既有输出文件。
* 告警不改变退出码：`W_TEI_WITNESS_UNUSED`、`W_TEI_RDGGRP_EMPTY`。

## 5 试金石（C0 验收）

见 `results/2026-12-21-c0-tool-trial.md` 与样例 `results/c0-trial/variants.tei.xml`、`results/c0-trial/variants.jsonl`：4 个 `<app>`／3 个 `para_id`，覆盖多副本同读（`witnesses` 2 枚）、结构缺段（`gap`）、跨页段落（`from="p12" to="p13"` 两页各一条 app）、以及裁定三态与 `decided`/`escalated`。
