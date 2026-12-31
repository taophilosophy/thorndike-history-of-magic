# 090 第二轮逐模块深审、C-13 渲染选项与 C-14 unwrap 分区治理

状态：已批（用户 2026-12-31 在四条工作线中全选 D 与 C）｜立项：2026-12-31
关系：承接 089（全仓审计）与 083（C-13／C-14 后置项）；新增 ADR-0175；修改 `sep-core` 上游冻结副本（`termbase/render.rs` 等）与 `thorndike-core` 非测试 unwrap 纪律

## 1 方向声明（`rules/08-intent-first.md` §1）

* **意图复述**：对 180 个 `.rs` 中前次未逐行覆盖的模块（`sep-core` 上游专属模块、`thorndike-core` 的 `tei.rs`／`wm.rs`／`termbase.rs`／`witness.rs` 等）与 2,088 个受跟踪文档做第二轮交叉审计；落实 C-13（`sep termbase render --dry-run`／`--out`）与 C-14（`sep-core` unwrap 分区治理）。
* **目标**：①第二轮静态全量扫描＋重点模块逐段深读，形成逐项台账；②C-13 两个选项落地且默认行为不变；③C-14 三层分区治理（Tier A 本书 crate 禁新增 unwrap；Tier B 上游副本棘轮冻结；Tier C 测试代码不管辖）可机检；④修复本批实测缺陷。
* **非目标**：不重写 `sep-core` 全部 885 处存量 unwrap／expect（棘轮冻结，随上游再基线逐步消化）；不改 `en/`／`zh/` 正文；不做 Markdown 批量格式归一。
* **验收判据**：`cargo fmt --check`、`cargo clippy --all-targets -- -D warnings -D unsafe_code`、`cargo test --locked`、`check repo`、`sep check layout`、`sep clean --check --strict` 全绿；`sep termbase render --dry-run` 不改写默认登记册且 exit 0；`--out` 写指定路径且默认登记册不变；`--check` 与 `--out` 同用 exit 3 `E_TB_ARGS`；`sep-core/tests/unwrap_ratchet.rs` 通过；`thorndike-core` 非测试区 `.unwrap()` 为 0 且 clippy 拒新增。
* **作废条件**：默认 `sep termbase render` 行为改变；`--check` 比对口径变化；棘轮基线被静默放宽；新增 Python 或 `unsafe`。
* **约束与代价**：`sep-core` 偏离上游的文件再增 3 处（`termbase/render.rs`、`termbase/mod.rs`、`termbase/repair.rs`、`tests/unwrap_ratchet.rs`）须在 `BOOK-ADAPTATION.md` 与 ADR-0175 登记；Tier B 基线 835／50 为 2026-12-31 实测。
* **标准基线**：沿用 089 已登记 ISO/IEC/IEEE 12207:2026（配置项与变更控制）、15289:2019（信息项）、15939:2017／GB/T 32424-2015（度量与棘轮基线）、ISO/IEC 25010:2023（工具质量），工程实现依 Cargo Book 与 Rust 2024 官方文档；无新增未登记标准域（§13 筛查结论）。

## 2 方法与覆盖

| 层 | 方法 | 覆盖 |
| --- | --- | --- |
| 静态全量 | 自写扫描脚本：`let _ =` 吞错、`.ok()` 吞错、`unwrap_or_default`、`fs::write`／`remove_dir_all`、`Command::new` 环境隔离、`#[allow]`、`TODO/FIXME`、`expect("`、`static mut`；区分非测试区（首个 `#[cfg(test)]` 之前） | 180 个 `.rs`（`thorndike-core` 27、`sep-core` 153） |
| 重点深读 | `thorndike-core/src/{tei,termbase,wm,witness,checks/transcription}.rs`、`sep-core/src/{atomic_file,http,checks/cite,checks/grammar,checks/en_source,termbase/render}.rs` 等逐段检查 | 见台账 |
| 文档交叉 | `rules/`、`specs/` 证据指针、ADR 索引、`specs/README.md` 编号连续性（088／089／090） | 全量引用扫描 |

## 3 落实内容

* **C-13**：`sep termbase render` 增 `--dry-run`（报告 `target`／`bytes`／`entries`，不写盘）与 `--out <path>`（`--check` 互斥，`E_TB_ARGS` exit 3；写指定路径且不动默认登记册）；默认行为与 `--check` 不变；新增 2 项单测。
* **C-14**：`thorndike-core/src/lib.rs` 增 `#![cfg_attr(not(test), deny(clippy::unwrap_used))]`（Tier A），并把非测试区 10 处 `.unwrap()` 改为 `.expect("静态正则合法")` 或 `.expect("RE 捕获组 0")`（现为 0 处 `.unwrap()`）；新增 `sep-core/tests/unwrap_ratchet.rs`（Tier B 棘轮：非测试区 `.unwrap(` ≤835、`.expect(` ≤50、`panic!` = 0，只许下降）；`sep-core` 其余位置不改（Tier C 测试代码不管辖）。
* **设计裁定**：`sep-core` 冻结副本允许为本书安全／可用性做「受控偏离」，每处须登记 ADR-0175 与 `BOOK-ADAPTATION.md`，不追上游；再基线时逐项比对。

## 4 审计台账

见 `results/2026-12-31-second-audit-ledger.md`（位置／证据／严重度／影响范围／修复建议／状态）。要点：`sep-core` 非测试区 112 处 `let _ =` 吞错（其中 `checks/cite.rs`、`checks/grammar.rs`、`checks/en_source.rs` 存在写盘静默失败，属 C-01 同类残留）；`checks/grammar.rs` 读取失败时用 `unwrap_or_default` 使哈希为空串；`wm.rs` 序列化失败写空行风险；均为低到中危，已在台账逐条定位并给出是否本批修复的建议。
