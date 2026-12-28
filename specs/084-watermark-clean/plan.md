# 实施计划：扫描件水印的文件层清洗（W 组）

* 对应规格：`spec.md`；任务清单：`tasks.md`
* 方向声明与验收判据以 `spec.md` §0、§4 为准；本文件只定义阶段顺序、门与回退。

## 1 目标态与边界

| 项 | 内容 |
| ---- | ---- |
| 目标态 | 58 本登记扫描件各有一份水印已物理移除的清洗副本（`_sources/critical/wmfree/<copy_id>.pdf`，不入库），附旁车清单（源／输出 SHA-256、逐页改动统计、载体类别、`non_cleanable` 页）；工具为纯 Rust `thorndike wm`，四子命令各带单测；全部验收判据 AC-01…AC-09 绿。 |
| 适用范围 | 58 本唯一登记扫描件（8 底本＋50 对校，49,859 页）；四类载体分别处置。 |
| 非目标 | 见 `spec.md` §0 非目标；另明确**不**处理仓储内派生 PDF 与 ABBYY／电子书参考件，**不**改 `en/`／`baseline/` 登记面。 |
| 回退 | 规格文档整批 `git revert`；清洗副本为本地派生文件，删除即回退（源文件只读，从未改动）；工具代码改动按提交范围 revert。 |
| 纪律 | 机检为筛、人审为判；禁机械替换；禁 `unsafe`；禁新增 Python 工具（`script/wmprobe/` 的 15 个探针仅作 oracle，用完不迁移、不入库）；SEP-CN 只读；源 PDF 只读。 |

## 2 阶段与门

| 阶段 | 内容 | 输入 | 出口门（全绿才进下一阶段） | 状态 |
| ---- | ---- | ---- | ---- | ---- |
| 0 立项与基准钉 | 规格四件套＋ADR-0155；钉 `rustc -V`、`Cargo.lock` SHA-256、`lopdf` 版本、Xpdf 版本；58 本清单与页数复核 | `baseline/sources.json`、`baseline/alt-sources.json`、`state/wm-audit-2026-12-26/` | `check doc-size`／`check junk`／markdownlint 0 issue；ADR 索引补齐 | done（2026-12-26） |
| 1 工具骨架与普查复算 | `thorndike wm census`：对象级形态、载体分类、MRC 全量 `SMask`＋前景层补扫；与上游台账比对 | 58 本原件 | AC-01、AC-07 绿；`cargo test` 新增用例通过；与 `summary58_per_pdf.json` 逐本页数一致 | done（2026-12-27） |
| 2 对象类清洗 | `wm clean --kind object`（由概念验证迁入 crate）；2 本 bedrosian | 阶段 1 台账 | AC-02、AC-05、AC-06 绿；幂等（AC-08） | done（2026-12-27） |
| 3 烘焙类模板试金石 | `wm extract` 抽模板＋`wm clean --kind baked` 于 ≥3 真实页（`vol1_1923_umich` 封面反白页、`vol3_1934_osu` 灰阶书票页、`vol5_1941_osu` 白底正文页） | 阶段 1 台账＋bedrosian `/Wm` 图像 | AC-03 的三条零判据在试金石页成立；不过即停，改判 `non_cleanable`（`spec.md` §6 条件 1） | done（实测定型闭式解，无需模板配准） |
| 4 烘焙类全量 | 11 本／9,506 页清洗＋逐页统计 | 阶段 3 试金石通过 | AC-03 全量；AC-04 清单；AC-05／AC-06 逐本 | done（2026-12-28 重洗收口：9,453 清洗／53 `non_cleanable`） |
| 5 非水印类收尾 | 34 本 MRC、4 本 DLI、6 本 IGNCA、1 本 ABBYY：确认零改动后**按需**生成清洗副本（无载体本可只登记“无需清洗”） | 阶段 1 台账 | AC-01／AC-07 收口；旁车清单标 `no_watermark` | done（零载体登记 45 本） |
| 6 全量复算与收口 | 58 本独立复算、幂等、守恒、文本层；更新 `RIGHTS.md`／`AGENTS.md`／`specs/README`；提交推送 | 阶段 2–5 输出 | AC-05…AC-09 全绿；CI 通过 | done（2026-12-28，报告 `results/2026-12-28-overlap-fix-acceptance.md`） |

## 3 执行顺序与并行性

1. 阶段 0 先于一切；阶段 2（对象类）先于阶段 3（烘焙类）——对象类已有概念验证，可作工具链的第一次真实演练。
2. 阶段 4 内部按本并行（11 本互不依赖）；阶段 5 的 MRC 补扫与阶段 4 并行（只读，不写同一目标）。
3. 试金石（阶段 3）为 `rules/08-intent-first.md` §10 与 `rules/05` R10.2 的强制门：≥3 件真实样本，样本不过即停并记录替代方案。
4. 本规格为单会话执行；不使用子代理（ADR-0034 默认禁用），如另批须单独登记例外。

## 4 阶段回退

| 阶段 | 失败／返工触发 | 回退动作 | 数据影响 |
| ---- | ---- | ---- | ---- |
| 1 | 复算与上游台账页数不一致 | 停，先查工具再查数据（§14 预期命中数偏差规则） | 无写盘 |
| 2 | 页框／书签／文本层任一变化 | 停该本，登记缺陷；已写出的副本删除 | 不影响源 |
| 3 | 试金石任一条零判据不成立 | 停烘焙类全量，按 `spec.md` §6 条件 1 改判 | 无全量写盘 |
| 4 | 某本出现 `non_cleanable` 页 | 该本继续清洗可清页，`non_cleanable` 页单列；不硬清 | 副本含未清页，台账标明 |
| 5 | MRC 全量补扫出现阳性 | 停，另立处置条款并请用户裁定，不临时扩权 | 无写盘 |

## 5 资源与工具约束

* 工具链：`lopdf =0.48.0`（`default-features = false`，已在本地离线缓存）；`rustc 1.100.1`；`#![forbid(unsafe_code)]`。
* 独立复算引擎：Xpdf 4.06 `pdftotext -enc UTF-8 -layout`（本机实测版本，非 poppler）；MuPDF（PyMuPDF 2.2）仅作渲染参照。
* 禁用：`unsafe`；新增 Python 工具；对源 PDF 的写操作；用裁剪／掩码／OCG／注释冒充清洗。
* 入库边界：清洗副本与图像一律不入库（`*.pdf` 已 gitignore）；`_sources/critical/wmfree/` 只在本地。

## 6 验收清单

1. `cargo fmt --all -- --check`、`cargo clippy --all-targets --locked -- -D warnings -D unsafe_code`、`cargo test --locked`、`cargo deny check`、`cargo run --locked --release --bin thorndike -- check repo` 全绿。
2. `cargo llvm-cov`：新增模块行覆盖不低于 thorndike-core 既有阈值（≥90%）。
3. AC-01…AC-09 逐条留证据于 `results/`；`execution-log.md` 只追加。
4. 独立复算（`rules/08-intent-first.md` §11）：复算由另一引擎完成并记录命令与输出摘要。
