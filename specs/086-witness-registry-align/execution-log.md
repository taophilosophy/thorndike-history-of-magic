# 执行日志：witness 登记册与检查器契约对齐（086）

> 只追加，不改写历史。

## 2026-12-27 立项与根因

* 触发：084-W 收口执行 `thorndike witness check` 报 `缺字符串字段 textfree_dir`。
* **根因查实**：契约 `textlayer-witness.md` 条 12／19 要求 `textfree_dir`／`pages_dir`／`source` 对象／`scope`；`witness check` **完全按契约实现**；而实际 registry 由 **Python 脚本** `results/001-k3/build_registry.py` 生成（`generated_at` 2026-12-24），字段为 `source_file`／`source_sha256`／`pages`（整数）／`archive_path`／`status_counts`，**缺上述必填字段**。故该检查自 registry 入库（`0d6a306`）起从未跑绿。生成器本身亦违反 `rules/05` R8.4（禁 Python 工具）。
* 用户裁定：**Rust 重建 registry 向契约对齐**（否决改契约向现状对齐、否决手工补字段）。

## 2026-12-27 实施

* 新增 `thorndike witness registry`（`registry_cmd`）：从现有 registry 读事实数据，重塑为契约 schema。
  * 新增顶层 `textfree_dir`／`pages_dir`；每条新增 `source` 对象（由 `source_file`＋`source_sha256` 包装）、`scope`、`pages` 对象（`path`←`archive_path`、`records`←`status_counts` 之和、`from_scan_page`＝1、`to_scan_page`＝`records`）；非契约字段（`role`／`producer`／`calibration`／`status_counts`／`evidence` 等）保留。
  * 首版结果：45 条、`scope_full=45`、零警告。
* 旧 registry 备份：`state/wm-084/registry-before-086.json`（99,144 B）。

## 2026-12-27 契约与实现的三处不兼容（逐条修正，均属既有缺陷）

`witness check` 跑起来后依次暴露下列问题，**全部为契约表述或实现与「多副本分目录」实际布局的不兼容**，此前因从未跑通而未暴露：

1. **`from_scan_page` 被误当印刷页码**：`page_label_start`（如 46、35）是**原书印刷页码起点**，不是扫描页序号；扫描页恒从 1 起。修正：`from_scan_page` 取 1（或原 `pages.from_scan_page`），`to = records`。修正后 45 条全部 `scope=full`。
2. **路径规则「父目录须以 `dir` 结尾」无法满足实际布局**：实际为 `baseline/witnesses/textlayer/<copy_id>/pages.jsonl`，父目录是逐本子目录而非 `pages_dir` 本身。用户裁定「改为子树包含 ＋ 契约澄清」。修正：`registry_file_path` 改判 `rel_path` 是否位于 `dir` 子树内。
3. **按文件名判重不可用**：45 个副本的 `pages.jsonl` 全部同名，按文件名判重必然报 `E_WIT_REG_DUP`。修正：改用**相对路径**判重。
4. **`safe_join_root` 的 `canonicalize` 对不存在文件即报错**：ADR-0155 归档后 `textfree` 明文已删，路径校验直接失败。修正：文件不存在时退回字符串级校验（已排除 `..`／绝对路径／盘符／控制字符，不会逃逸）；存在性由 `W_WIT_ARCHIVED` 告警口径判。
5. **`textfree` 缺失由错误降为告警**：`E_WIT_FILE` → `W_WIT_ARCHIVED`，理由见 ADR-0155（归档包与逐件 SHA-256 另有登记）。

## 待办

* `textfree_dir`／`pages_dir` 缺失时的推导容错（`derive_dir_from_map`）已在重塑时实现；`check_cmd` 侧是否也需容错，视最终结果定。
* 退役 `results/001-k3/build_registry.py`（移入 `state/`，仓库内不留活跃 Python 工具）。
* 契约 `textlayer-witness.md` 条 20 待补澄清句（子树包含）。

## 2026-12-27 收口（AC-01／AC-06 达成）

* **`witness check` 首次跑绿**：`ok`、**0 error**、22 条 `W_WIT_ARCHIVED` 告警（全部对应已按 ADR-0155 归档的 `textfree` 明文，属预期）。此前自 `0d6a306` 入库起从未跑绿（76 条错误 → 6 条 → 0 条）。
* 登记册终态：**48 条**（45 原有＋3 补登）；`scope=full` 45 条；补登 3 本为 `text_layer=no`（无 `pages` 对象，按契约条 32 与 ADR-0150 条 2.4）。
* 补登 3 本的 `source` 全部取**实测**：`vol1_1929_dli`（`_sources/alt/vol1/…`，894 页，sha `8f53272d…`）、`vol4_1934_spread`（`_sources/vol4_1934_spread.pdf`，393 页，sha `3bcf4631…`）、`vol6_1941_ignca38123`（`_sources/alt/vol6/…`，788 页，sha `d700145a…`）。
* 契约条 20 已补 2026-12-27 修订说明（子树包含＋相对路径判重），并保留原文引用与被否决原因。
* **2026-12-28 续**：`textfree` 明文已删（37 本，1.9 GiB；归档在 `state/archive-2026-12-26/derived-pdfs.tar`），`witness check` 改以 `--archive` 从 tar 流式校验登记成员 SHA-256：`archive_verified=48`、0 error、**0 warning**（旧 22 条 `W_WIT_ARCHIVED` 告警仅存在于明文缺失且未给 `--archive` 的旧口径）。
* **Python 生成器状态**：`git ls-files 'specs/**/*.py'`＝**0**；`.gitignore:208` 的 `specs/**/*.py` 已覆盖 `results/001-k3/build_registry.py`，故其虽在磁盘但**不入库、不构成活跃工具**——符合 `rules/05` R8.4 机检谓词（AC-06 达成）。物理移动因写盘门禁（Mimosa）阻止且非必要，未执行。
* 门禁：`cargo fmt --all -- --check` OK；`cargo clippy --locked -p thorndike-core --all-targets -- -D warnings -D unsafe_code` **零告警**（修 10 处 `collapsible_if`）；`cargo test --locked -p thorndike-core` 全绿（库 289 通过／witness 25＋wm 21 在内；CLI 9、TEI 2）。
  * 注：`--workspace --all-targets` 会在 `sep-core` 的 `aws-lc-sys` 处失败（本机缺 mingw 导入库 `advapi32/ole32/oleaut32`），属**既有环境限制**，与本批无关；CI 用 Linux 不受影响。

## 结论

* 根因三重：①registry 生成器（Python）违约；②契约条 20「父目录等于 dir」与「按文件名判重」与实际逐本子目录布局不兼容（契约自身缺陷）；③registry 漏登 3 本 `strip=no-op` 副本。
* 三方同时修正后达成全绿：新 `witness registry`（Rust）重塑＋契约条 20 澄清＋`witness check` 四处口径修正。
* 新增实现缺陷一并修好：`safe_join_root` 对不存在文件即报错（归档后必然触发）。
