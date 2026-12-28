# 规格：witness 登记册与检查器契约对齐（K 组补正）

**Spec ID**：`086-witness-registry-align`｜**日期**：2026-12-27｜**状态**：**已完成（2026-12-27；2026-12-28 续 `--archive` 收口）**（2026-12-27 用户裁定“Rust 重建 registry 向契约对齐”）

## 0 方向声明

| 字段 | 内容 |
| ---- | ---- |
| 意图复述 | 用户在 084-W 收口中追问 `witness check` 与入库 `registry.json` 的 schema 割裂，裁定“**先弄清原因再给不计成本最佳方案**”，选定 **Rust 重建 registry 向契约对齐**。 |
| 目标 | 以契约 `specs/001-critical-en-base-text/contracts/textlayer-witness.md` 为准，用纯 Rust 重建 `baseline/witnesses/textlayer/registry.json`，使 `thorndike witness check` 在该登记册上**全绿**；并把已越界的 Python 生成器 `build_registry.py` 退役。 |
| 非目标 | 不改契约条款（契约是对的）；不改 `witness check` 的校验逻辑；不重抽文本层（`pages.jsonl` 内容不动，只重塑目录与登记字段）；不改 001 的 K 组判据与 ADR-0150 决策。 |
| 验收判据 | 见 §4：`witness check` 退出 0 且 `warnings` 为空或仅 `W_WIT_ARCHIVED`；57/58 条登记齐备（3 本无文本层记 `text_layer=no`）；`textfree_dir`／`pages_dir` 目录互查通过。 |
| 作废条件 | 若重建后发现现有 registry 与实际页面数据不符（页数／哈希对不上），须先回查 K1／K2 原始证据，不得以重建掩盖。 |
| 约束与代价 | `registry.json` 是入库文件，改动幅度大（46 条全部字段重塑）；须保留旧版为 `state/` 备份并逐条比对，可回退。 |
| 适用规范基线 | `rules/05/rust-engineering.md` R8.4（禁新增 Python 工具、Python 生成器属违约）；`rules/08-intent-first.md` §10／§14；契约条 12／19／20／32／34。 |

## 1 背景与问题

### 1.1 现象

在 084-W 收口中执行 `thorndike witness check baseline/witnesses/textlayer/registry.json`，报：

```text
error: baseline/witnesses/textlayer/registry.json: 缺字符串字段 textfree_dir
```

补上可选推导后继续报：

```text
fail
error [E_WIT_SCOPE]: #0: scope 须为 full/sample，实际 ""
error [E_WIT_REG_FIELD]: #0: 缺对象字段 source
…（46 条同样错误）
```

### 1.2 根因（已查实）

| 项 | 事实 |
| -- | -- |
| 契约 | `textlayer-witness.md` 条 12 明定顶层 `textfree_dir`／`pages_dir` 为**必填字符串**；条 19 明定 `copies[]` 须含 `source`（`path`／`sha256`／`pdf_pages`）、`scope`（`full`／`sample`）、`pages`（对象，含 `path`／`records`／`from_scan_page`／`to_scan_page`）。 |
| 检查器 | `witness.rs` `check_cmd` **完全按契约实现**，无偏差。 |
| 实际 registry | 由 `specs/001-critical-en-base-text/results/001-k3/build_registry.py`（**Python 3**）于 2026-12-24 生成，schema 标 `thorndike-textlayer-registry/v1`，但字段为 `source_file`（字符串）＋`source_sha256`、`pages`（**整数**）、`archive_path`、`status_counts`、`calibration` 等，**缺** `textfree_dir`／`pages_dir`／`source` 对象／`scope`，且 `pages` 不是对象。 |
| 结论 | **契约与检查器一致且正确，registry 生成器违约**。该 Python 生成器本身亦违反 `rules/05` R8.4（禁 Python 工具）。故 `witness check` 自该登记册入库（`0d6a306`）起从未跑绿。 |

### 1.3 数据可得性

现有 registry 每条已含重建所需的全部**事实数据**：`source_file`、`source_sha256`、`pages`（整数，可作 `pdf_pages`）、`textfree.path`／`sha256`／`pdf_pages`、`archive_path`（即 `pages.path`）、`status_counts`（可推 `records`）、`page_label_start`（可推 `from_scan_page`）、`text_layer`。故重建是**纯机械的 schema 重塑**，不需重抽或重算哈希。

## 2 需求

### 2.1 功能要求

| 编号 | 要求 | 验收方法 |
| ---- | ---- | ---- |
| FR-01 | 应新增纯 Rust 子命令 `thorndike witness registry`，从现有 registry 读事实数据并输出**符合契约条 12／19／20** 的新 registry。 | `witness registry` 可运行；输出 schema 与契约逐字段比对通过。 |
| FR-02 | 新 registry 顶层须含 `schema`＝`thorndike-textlayer-registry/v1`、`textfree_dir`、`pages_dir`、`copies`（非空）。 | `witness check` 不再报 `E_WIT_SCOPE`／缺字段。 |
| FR-03 | 每条 `copies[]` 须含 `copy_id`、`volume`、`scope`（`full`／`sample`）、`source` 对象、`textfree` 对象、`pages` 对象、`text_layer`；`role`／`producer`／`calibration` 等非契约字段可保留（工具忽略不校验）。 | 契约条 19 逐项核。 |
| FR-04 | `pages` 对象须含 `path`（取原 `archive_path`）、`records`（取 `status_counts` 三档之和，须等于页数或标定值）、`from_scan_page`（取 `page_label_start`，缺则 1）、`to_scan_page`（`from + records − 1`）。 | `scope=full` 时须覆盖 1–页数，否则记 `sample`。 |
| FR-05 | `text_layer=no` 的 3 本（`vol1_1929_dli`、`vol2_1929_arlima`、`vol6_1941_ignca38123`）须记 `text_layer=no` 且不要求 `pages` 对象（按契约条 32 与 ADR-0150 条 2.4）。 | `witness check` 对该 3 本不报错。 |
| FR-06 | 应把 Python 生成器 `001-k3/build_registry.py` 退役（移入 `state/` 并登记），仓库内不留活跃 Python 工具。 | `git ls-files 'specs/**/*.py'`＝0；`rules/05` R8.4 谓词通过。 |
| FR-07 | 重建须**幂等**：同输入二次运行输出字节一致。 | 二次运行空 diff。 |

### 2.2 非功能要求

| 编号 | 要求 | 验收方法 |
| ---- | ---- | ---- |
| NFR-01 | 旧 registry 须先备份到 `state/`，重建前后逐条对比事实字段（哈希、页数）不得变更。 | 对比报告：事实字段 46/46 一致。 |
| NFR-02 | 重建只改 schema 形态，**不改任何已核实的哈希与页数事实**。 | 同上。 |
| NFR-03 | 禁 `unsafe`；crate 级 `#![forbid(unsafe_code)]` 已生效。 | `clippy -D unsafe_code`。 |

## 3 标准与规范基线

| 领域 | 标准／规范 | 条款／要点 | 落地 | 适用 |
| ---- | ---- | ---- | ---- | ---- |
| 本仓契约 | `contracts/textlayer-witness.md` | 条 12（顶层必填）、条 19（`copies[]` 字段）、条 20（路径规则）、条 32（登记册谓词）、条 34（目录互查） | `witness registry` 输出严格对齐 | 适用 |
| Rust 工程 | `rules/05/rust-engineering.md` | R8.4 禁新增 Python 工具；`specs/**/*.py` 须 ⊆ 冻结清单 | 生成器改 Rust | 适用 |
| 意图纪律 | `rules/08-intent-first.md` | §10 手段试金石（≥3 件）；§14 可判性四件套 | §4 与 ADR | 适用 |

## 4 验收判据（二值）

| 判据 | 条件 | 证据 |
| ---- | ---- | ---- |
| AC-01 | `thorndike witness check baseline/witnesses/textlayer/registry.json` **退出 0**，`errors` 为空。 | 命令输出 |
| AC-02 | 重建前后**事实字段**（`source_sha256`、`textfree.sha256`、`pdf_pages`）逐条一致，46/46 | `results/086-fact-parity.md` |
| AC-03 | 顶层 `textfree_dir`／`pages_dir` 存在，且目录互查（条 34）通过 | `witness check` 无 `E_WIT_UNREGISTERED`／`E_WIT_FILE` |
| AC-04 | 3 本 `text_layer=no` 记法符合契约，不被要求 `pages` 对象 | `witness check` 对三本无错 |
| AC-05 | 幂等：二次重建空 diff | `results/086-idempotence.txt` |
| AC-06 | `git ls-files 'specs/**/*.py'`＝0；生成器已退役并登记 | `git ls-files` ＋ `execution-log` |
| AC-07 | `fmt`／`clippy -D warnings -D unsafe_code`／`test`／`check repo` 全绿 | 本地日志 |

## 5 假设、依赖与风险

* **假设**：现有 registry 的事实数据可信（其 `sha256` 曾于 2026-24 一次性全量核对 45/45 相符，见 `2026-12-24-witness-registry.md` §8）。若重建时实测不符，**以实测为准并登记差异**，不以重建掩盖。
* **依赖**：`thorndike-core`（`lopdf`／`serde_json`）；`baseline/witnesses/textlayer/` 下 46 份 `pages.jsonl`。
* **风险与缓解**：①registry 是入库文件、改动大 → 旧版备份 `state/`，逐条对比；②`scope` 判定可能误把抽样页当全量 → 以 `records` 与 `pdf_pages` 相等判 `full`；③`textfree` 归档后文件缺失 → 已登记 `W_WIT_ARCHIVED` 告警口径（见 084 记录）。

## 6 作废与重评条件

1. 若契约本身被修订（如 `textfree_dir` 真改为可选），本规格作废，改按新契约重评。
2. 若重建需重抽文本层（而非仅重塑字段），超出本规格范围，须另立卡。

## 7 证据与关联

* 关联契约：`specs/001-critical-en-base-text/contracts/textlayer-witness.md`（条 12／19／20／32／34）。
* 关联 ADR：ADR-0150（见证与唯一渲染源）、ADR-0151（实施状态更新）、**ADR-0155**（本割裂在 084 收口中发现）。
* 关联规格：`specs/001-critical-en-base-text/`（K 组）、`specs/084-watermark-clean/`（发现场景）。
* 证据落点：`results/`、`execution-log.md`。
