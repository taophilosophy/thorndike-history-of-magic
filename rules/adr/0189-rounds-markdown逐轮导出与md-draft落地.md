# 0189. `rounds markdown` 逐轮 Markdown 导出与 V1.2 二十一份草稿落地

状态：accepted | 日期：2027-01-02 | 用户授权：2027-01-02“批准所有建议”（ADR-0186 待裁定 2 之“立项 Rust 导出命令”与 T-4 保留期不豁免） | 关系：落实 ADR-0153（OCR 产物即 Markdown，逐轮必产）；补 `specs/088` T-4 的 `md_rounds.py` 职能缺口；承接 ADR-0186／ADR-0188

## 背景

* ADR-0153 要求每一轮 OCR 产出对应语言 Markdown；V1.1 B0 的 33 份逐轮草稿（`baseline/transcription/vol1/md-draft/en/_rounds/vol1_1923_umich/r04–r06/`）由本地 Python 脚本 `state/001-lane-V1.1/md_rounds.py` 生成，该脚本已于 2027-01-01 随 088 T-4 可逆隔离出 lane 目录（`state/_quarantine/088-t4-2027-01-01/`）。
* V1.2 批 A 重做 21 份轮次记录（`_sources/ocr/vol1_1929_dli/rounds/`）此前**没有**对应逐轮 Markdown 草稿；不新增 Python 工具的纪律下，缺一个 Rust 导出子命令（ADR-0186 待裁定 2、088 §8“职能缺口如实保留”）。
* 用户 2027-01-02“批准所有建议”：**立项**并以 Rust 实现该子命令；同时明确 T-4 隔离脚本的 30 天保留期**不豁免**（不即时物理删除），隔离清单与恢复命令维持原样。

## 决策

1. **新增 `thorndike rounds markdown` 子命令**（`thorndike-core/src/rounds.rs`，纯 Rust、禁 `unsafe`、无新依赖）：
   * 参数：`<PATHS>...`（轮次 JSON 文件或目录，目录递归收集 `*.json`）、`--out <DIR>`（输出根，相对 `--root` 或绝对）、`--batch <LABEL>`（可选批次标签）、`--check`（只读核对）。
   * 落点：`<out>/<copy_id>/r<RR>/<scan:%04d>.md`（与既有 V1.1 草稿布局一致）。
   * 投影规则（与 `md_rounds.py` 同格式）：首行 `# Scan <scan> · printed <printed> · round <RR>`；HTML 注释 `<!-- copy <copy> | [batch <b> | ]status <status> | model <model> -->`（`batch` 取 `--batch`，缺省取记录 `batch` 字段，均无则省略该段）；`heading`→`##`＋空格＋标题行（行以空格拼）；`body`／其他 kind（`table`／`caption` 等）→块 `text`（缺则 `lines` 换行拼）；`quote`→每行 `>`＋空格；`margin`→`**…**`；`list`→每项 `*`＋空格；`footnote`→`[^key]:`＋空格＋注文（`key` 按序取 `layout.footnotes[i].key`，耗尽回退 `fn<printed>-x<n>`）；块间空行、文末单换行。
   * 行为：同字节不重写（幂等，`written:false`、`unchanged` 计数）；`--check` 只读比对，缺失或内容不同报 `E_ROUNDS_MD_DRIFT`（exit 1）且不写盘；不改记录、不辨字。
2. **兼容性实证**：对 V1.1 33 份既有轮次以 `--out baseline/transcription/vol1/md-draft/en/_rounds --check` 实跑得 **33/33 逐字节一致**（`unchanged: 33`，0 漂移），证明新命令完整复现原 `md_rounds.py` 输出。
3. **生成 V1.2 逐轮草稿**：以 `--batch V1.2-A` 对 `_sources/ocr/vol1_1929_dli/rounds/` 21 份生成至 `baseline/transcription/vol1/md-draft/en/_rounds/vol1_1929_dli/r01–r03/0060–0066.md`（`written: 21`）；落盘后 `--check` 21/21 一致；`en` 剖面 markdownlint（`en/.markdownlint-cli2.jsonc`）对 `baseline/transcription/vol1/md-draft/en/**/*.md` 54 文件 **0 issue**。
4. **不改轮次与 `raw/`、不重写隔离清单**：`_sources/ocr/vol1_1929_dli/rounds/` 与 `raw-redo-2026-12-30/` 42 件 SHA-256 仍与冻结清单全等；`specs/088/.../2027-01-01-t4-quarantine-manifest.json` 保持原样（隔离记录仍以 01-01 时点为准，状态更新写在本 ADR 与 088 规格 §8／报告追记）。
5. **T-4 保留期不豁免**：16 个隔离脚本继续以 `.py.quarantined` 留于 `state/_quarantine/088-t4-2027-01-01/`，物理删除仍待 lane 归档、2027-01-29／30 保留期届满与仍需职能（`build_ledger.py` 等）收口；`md_rounds.py` 的职能缺口因本命令落地而关闭。
6. **文档与验收**：`thorndike-core/README.md` 命令表与 CLI 行增 `rounds markdown`；`specs/088` 规格 §8 与报告追记、`specs/README.md`、`CHANGELOG.md`、ADR-0186 追记、ADR-0169 补记同步。

## 可判性四件套（`rules/08` §14）

| 件 | 内容 |
| -- | ---- |
| 机检谓词 | ① `rounds markdown _sources/ocr/vol1_1923_umich/rounds --out baseline/transcription/vol1/md-draft/en/_rounds --check` exit 0 且 `unchanged == 33`、`drift == []`；② 同命令对 `_sources/ocr/vol1_1929_dli/rounds --batch V1.2-A` exit 0 且 `unchanged == 21`；③ 篡改任一份草稿后再 `--check` 必报 `E_ROUNDS_MD_DRIFT` 且草稿不被改写；④ 单元测试 `markdown_projects_all_block_kinds_and_is_idempotent` 与 `markdown_uses_record_batch_and_check_detects_drift` 通过；⑤ `rounds/` 与 `raw/` 42 件 SHA-256 复核不变。 |
| 预期命中数 | 既有 33 份一致命中 33；新增 21 份写入命中 21；复跑 `written == 0`；篡改阴性 1 件必红；`md-draft/en` 54 文件 lint 0 issue。 |
| 幂等证明 | 同一输入重跑 `rounds markdown`：同字节不重写（`written:0, unchanged:21`）；输出为输入记录与 `--batch` 的纯函数（无时间戳／随机量）；`--check` 不改任何文件。 |
| 一行回退 | `git revert <本次提交>` 撤代码、测试与文档并删除新增 21 份草稿；V1.1 33 份草稿与轮次／`raw/` 原件不受影响（本批未触碰）；隔离区与保留期口径不变。 |

## 后果

* **正面**：逐轮 Markdown 投影回到 Rust 工具链（无新增 Python）；V1.2 重做批 21 份逐轮草稿补齐入 `md-draft`，落实 ADR-0153；V1.1 33 份逐字节兼容证明迁移无损；088 T-4 的 `md_rounds.py` 职能缺口关闭。
* **代价**：`rounds markdown --check` 本批未接入聚合门禁（同日已由 ADR-0191 的 `check md-draft` 并入 `check repo`／`check all` 补齐）；V1.2 草稿的批次标签 `V1.2-A` 由命令行显式给出（记录内无 `batch` 字段）。
* **验证**：`rounds` 模块单测 31 项通过（新增 2 项）；`clippy -D warnings -D unsafe_code`、`fmt --check`；真实 CLI 端到端（V1.1 check 33／V1.2 生成 21／复跑幂等／`--check` 21）；en 剖面 markdownlint 54 文件 0 issue；`check all` 12 项 0 error。
