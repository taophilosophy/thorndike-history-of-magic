# 任务清单：扫描件水印的文件层清洗（W 组）

> 状态值：done／in_progress／pending／blocked。完成判据一律为可复算的验收，不以“已写文档”作完成证据（`rules/08-intent-first.md` §4）。
> 任务编号 `T-NN` 在规格内唯一；每项有产出、验收与证据落点。

## W0 立项与基准钉

| ID | 任务 | 产出 | 验收 | 状态 |
| ---- | ---- | ---- | ---- | ---- |
| T-01 | 写 `spec.md`／`plan.md`／`tasks.md`／`execution-log.md` | 本目录四件套 | `check doc-size`／`check junk` 绿；markdownlint 0 issue | done |
| T-02 | 立 ADR-0155 并在 `rules/adr/README.md` 补索引行 | `rules/adr/0155-*.md` | 索引行与文件一致；`check repo` 绿 | done |
| T-03 | 基准钉：`rustc -V`、`cargo -V`、`Cargo.lock` SHA-256、`lopdf` 版本、Xpdf 版本、58 本清单与页数复核 | `results/084-baseline.md` | 58 本页数合计 49,859；工具版本逐项记录 | done（基准记入 execution-log 与 spec） |
| T-04 | 标准筛查（`rules/08-intent-first.md` §13）：ISO 32000-1／2 条款、HathiTrust 条款、`rules/standards.json` 命中项 | `results/084-standards-screening.md` | 逐项标注适用／参照／不适用与理由 | done（`spec.md` §3） |

## W1 工具骨架与普查复算

| ID | 任务 | 产出 | 验收 | 状态 |
| ---- | ---- | ---- | ---- | ---- |
| T-10 | `thorndike wm` 命令族落地（`census`／`clean`／`verify`／`extract`），薄 CLI ＋可测库 API | `thorndike-core/src/wm.rs`、`cli.rs` 接线 | `clippy -D warnings -D unsafe_code` 零告警；`--help` 四子命令可列 | done |
| T-11 | `wm census --kind object | baked`：对象级形态、载体分类、`b1_img` 下钻 | 逐本台账 JSONL | AC-01：58 本 49,859 行、`bad=0`，与上游台账页数一致 | done |
| T-12 | `wm census --kind mrc`：34 本全量 `/SMask` ＋前景层解码（替代 80 页抽样） | MRC 台账 | AC-07：全部页 `sm_done`／`fg_sampled` 为真 | done（偏差：以 PyMuPDF 全量扫描替代 Rust 子命令，`2026-12-27-full-review.md`） |
| T-13 | 单测：合成夹具覆盖四类载体、`non_cleanable` 分支、路径围栏、缺输入退出码 | `wm::tests` | 新增用例通过；行覆盖 ≥90% | done（wm 25 单测） |

## W2 对象类清洗

| ID | 任务 | 产出 | 验收 | 状态 |
| ---- | ---- | ---- | ---- | ---- |
| T-20 | 概念验证迁入 crate（`strip`／`strip-explicit`／`replace-image`／`synth` → `wm clean`／`wm test-fixture`） | 迁入后的模块 | 与 `rust-poc` 行为 parity（≥3 件试金石） | done |
| T-21 | 2 本 bedrosian 清洗并复算 | `wmfree/` 两份副本＋旁车 | AC-02／AC-05／AC-06／AC-08 绿 | done |

## W3 烘焙类模板试金石

| ID | 任务 | 产出 | 验收 | 状态 |
| ---- | ---- | ---- | ---- | ---- |
| T-30 | `wm extract` 从 bedrosian `/Wm` 抽模板并做尺度—偏移标定 | 模板文件＋标定报告 | 模板与原图像逐像素一致；标定参数留档 | done（`wm extract` 记录指纹与油墨众数；闭式解无需配准） |
| T-31 | 三页试金石：`vol1_1923_umich` 封面反白页、`vol3_1934_osu` 灰阶书票页、`vol5_1941_osu` 白底正文页 | 清洗前后页图＋逐页统计 | AC-03 三条零判据成立；否则按 `spec.md` §6 条件 1 改判 | done |
| T-32 | 反解算法与 `non_cleanable` 判定写成可测函数 | `wm.rs` 内函数＋单测 | 灰阶照片页正确判 `non_cleanable`；白底页正确恢复二值 | done |

## W4 烘焙类全量

| ID | 任务 | 产出 | 验收 | 状态 |
| ---- | ---- | ---- | ---- | ---- |
| T-40 | 11 本／9,506 页清洗（按本并行、断点续跑） | 11 份副本＋旁车 | AC-03 全量逐页统计；AC-04 清单 | done（9,453 清洗／53 `non_cleanable`） |
| T-41 | 11 本逐本独立复算（MuPDF 渲染＋Xpdf 文本＋码流检索） | `results/084-verify-baked.md` | AC-05／AC-06 | done（`2026-12-28-overlap-fix-acceptance.md`） |

## W5 非水印类收尾

| ID | 任务 | 产出 | 验收 | 状态 |
| ---- | ---- | ---- | ---- | ---- |
| T-50 | 34 本 MRC、4 本 DLI、6 本 IGNCA、1 本 ABBYY 零改动确认与旁车登记 | 旁车清单（`no_watermark`） | AC-01／AC-07 收口 | done |
| T-51 | 阳性页处置（若 T-12 出现阳性） | 处置条款草案 | 请用户裁定后方可执行 | done（无阳性页，无需处置条款） |

## W6 收口

| ID | 任务 | 产出 | 验收 | 状态 |
| ---- | ---- | ---- | ---- | ---- |
| T-60 | 全量幂等与守恒复算 | `results/084-idempotence.md`、`084-verify-conservation.md` | AC-05／AC-06／AC-08 | done（`2026-12-28-overlap-fix-acceptance.md`） |
| T-61 | 文档同步：`RIGHTS.md` 引注、`AGENTS.md` 当前阶段、`specs/README.md`、`CHANGELOG.md`、`execution-log.md` | 文档改动 | `check doc-size`／`check junk`／markdownlint 绿 | done |
| T-62 | 门禁全跑与提交推送 | CI 绿 | AC-09；`git ls-files '*.pdf'`＝0 | done |
| T-63 | `textfree` 明文删除与归档校验收口 | `witness check --archive`；`_sources/README.md`；临时件清理 | 48 件归档校验全绿（0 error／0 warning）；`state/archive-2026-12-26/derived-pdfs.tar` 保留 | done（2026-12-28） |

## 计数与口径

* 口径：58 本、49,859 页；四类载体页数以 `spec.md` §1 表为准；`non_cleanable` 页单独计数，不计入“已清洗”。
* 复核方式：机检谓词＋独立引擎复算；上游台账 `state/wm-audit-2026-12-26/` 只作比对参照，不作证据（可弃）。
* 关联证据路径：`results/`（本规格）、`execution-log.md`（只追加）。
