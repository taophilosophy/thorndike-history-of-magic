# 001-C0 比较工具链试金石报告（2026-12-21）

* 依据：任务书 001-C0（补遗任务，2026-12-20 用户 D-12 全部批准）；`spec.md` §3.3；`contracts/tei-jsonl.md`。
* 范围：在 `thorndike-core/` 以 Rust 实现 TEI P5 校勘正本的校验与 JSONL 机械投影，并以 ≥3 段样本做试金石（含一处结构差异、一处跨页段落、一处多副本同读）。不写 `en/`、`zh/`、`baseline/transcription/`、`_sources/`；不调用本地 OCR/LLM；不改 `sep-core/`。
* 工具：`thorndike-core/src/tei.rs`（新增）；`thorndike-core/src/lib.rs`、`cli.rs` 接入 `thorndike tei check|project`；禁 `unsafe`、无新增依赖、无 Python。

## 1 样本

* 文件：`results/c0-trial/variants.tei.xml`（卷 I 虚拟样本，3 见证 `vol1_1923_a/b/c`；4 个 `<app>`、3 个 `para_id`）。
* 段落与覆盖点：
  1. `v1-12-01`（wording，多副本同读）：`lem` 含 2 见证（a、b）读 "magic"，`rdg` c 读 "magicke"；`verdict=printing_correction`、`status=decided`，含 `authority_basis`／`evidence`。
  2. `v1-12-02`（structure，结构缺段）：`lem` a、c 读 "the text survives"；`rdg` b 为 `<gap reason="omitted"/>`（投影 `text=""`、`gap=true`）；`verdict=unresolved`、`status=escalated`。
  3. `v1-12-03`（跨页段落，`from="p12" to="p13"`）：p12 上 `v1-p12-03` 与 p13 上 `v1-p13-01` 两个 `<app>` 共用同一 `para_id`；分别含多副本同读（2 见证）与 `author_revision`／`decided`。
* 覆盖矩阵：多副本同读（`v1-p12-01`、`v1-p12-03`、`v1-p13-01`）；结构差异 `gap`（`v1-p12-02`）；跨页段落 `page_span`（`v1-12-03`）；三种 verdict 与 `decided`／`escalated`；`resp`/`cert` 可选字段另由单元测试覆盖。

## 2 命令与结果

```sh
target/debug/thorndike --json tei check specs/001-critical-en-base-text/results/c0-trial/variants.tei.xml
# exit 0；ok=true；data: witnesses=[vol1_1923_a,vol1_1923_b,vol1_1923_c], apps=4, paragraphs=3, jsonl_records=4
target/debug/thorndike --json tei project specs/001-critical-en-base-text/results/c0-trial/variants.tei.xml \
  --out specs/001-critical-en-base-text/results/c0-trial/variants.jsonl
# exit 0；written=true；bytes=1662；jsonl 4 行；SHA-256 a3cca32f388b7a107973ef56752159d0f2625ca6bc7e233bb821baa9a7d4ac6c
```

* **投影确定性**：同命令连续两次写出 `variants.jsonl`，`cmp` 结果 `IDENTICAL`（字节一致）。
* **排序**：四行按 `(para_id, variant_id)` 排序：`v1-12-01/v1-p12-01`、`v1-12-02/v1-p12-02`、`v1-12-03/v1-p12-03`、`v1-12-03/v1-p13-01`。
* **字段**：每行均含 `variant_id`、`volume`、`printed_page`、`para_id`、`kind`、`readings`（`role`/`text`/`witnesses`，缺段加 `gap`）、`verdict`、`authority_basis`、`chosen_reading`、`status`、`evidence`、`tei_xpath`；可选 `resp`/`cert`。
* **错误路径**（单元测试覆盖）：坏 XML→exit 3；缺见证/重复见证/坏 wit 引用/缺 lem/缺 rdg→exit 1；锚点卷号或页不符、from/to 不配套→exit 1；未知 kind/verdict/status→exit 1；`project` 校验失败→`written=false` 且不写盘；缺失文件→exit 2。

## 3 自动化与门禁

* `cargo test --locked -p thorndike-core`：121 通过、0 失败（含 `tei::tests` 16 个新增用例＋CLI 解析用例）。
* `cargo clippy --all-targets --locked -p thorndike-core -- -D warnings -D unsafe_code`：通过。
* `cargo fmt --all -- --check`：通过。
* 契约：`specs/001-critical-en-base-text/contracts/tei-jsonl.md`（生效，2026-12-21）。

## 4 边界与未做

* 不做 TEI RNG/XSD 级模式验证；只按契约检查 XML 良构、必需元素/属性、见证引用、锚点与计数守恒（如实声明，不宣称 TEI 全模式符合）。
* 不承担辨字、语义裁定与翻译；`verdict`／`chosen_reading` 等字段由 D 组人工/会话裁定后写入 TEI，工具仅机械投影。
* 未生成任何真实卷的 `baseline/witnesses/<vol>/variants.tei.xml`（C1–C8 待真实 B 组转写产物与 D 组裁定后另行执行）。
* 未修改 `sep-core/`、`baseline/termbase/`、`tools/data/`、`en/`、`zh/`、`baseline/transcription/`、`_sources/`、`copy-registry.json`。

## 5 结论

C0 验收判据全部满足：Rust 工具落 `thorndike-core/`；TEI→JSONL 机械投影与结构/计数校验可运行；≥3 段试金石通过（含结构差异、跨页段落、多副本同读）；同 TEI 两次投影字节一致；无 unsafe、无 Python、未改 `sep-core/`。**001-C0 记完成（2026-12-21）**；C1–C8 仍待执行。
