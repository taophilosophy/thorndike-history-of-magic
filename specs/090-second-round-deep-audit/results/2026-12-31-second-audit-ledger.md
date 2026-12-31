# 2026-12-31 第二轮逐模块深审台账

基线：`955349b`（089 与 088 五门／C-10／D-06 提交后）；方法：静态全量扫描（`let _ =`、`.ok()`、`unwrap_or_default`、`fs::write`／`remove_dir_all`、`Command::new`、`#[allow]`、`TODO/FIXME`、`expect("`、`static mut`，区分非测试区）＋重点模块逐段深读＋文档交叉。严重度沿用 089：S2 High／S3 Medium／S4 Low／Info。

## 1 代码发现

| 编号 | 位置 | 证据 | 严重度 | 影响范围 | 修复建议／状态 |
| --- | --- | --- | --- | --- | --- |
| D2-01 | `sep-core/src/checks/cite.rs:522-524,552-553` | 非测试区 `let _ = fs::create_dir_all(&dir);` 与两处 `let _ = fs::write(...)`（`--init` manifest、`--out` 报告）；写失败静默、exit 仍 0 | S3 Medium | C-01 同类：审计证据丢失而调用方以为成功 | **已修（ADR-0175）**：错误记入 `problems` 并以 `E_WRITE` exit 3 |
| D2-02 | `sep-core/src/checks/grammar.rs:194-199,365-368` | `save()` 内 `let _ = create_dir_all`／`let _ = fs::write`；`--out` 写盘 `let _ = fs::write` 静默失败 | S3 Medium | 同 D2-01 | **已修（ADR-0175）**：`save()` 返回 `Result` 并传播；`--out` 失败 `E_WRITE` exit 3 |
| D2-03 | `sep-core/src/checks/en_source.rs:545-555` | 链接缓存写失败被 `let _ =` 吞掉，无任何痕迹 | S4 Low | 缓存旁证丢失难察觉 | **已修**：改 `std::io::Result`，失败 stderr 告警 `W_LINK_CACHE`（不阻断审计） |
| D2-04 | `sep-core/src/checks/grammar.rs:290-300`（`fs::read(p).map(\|b\| sha256_hex(&b)).unwrap_or_default()`） | 读取失败回退空串哈希，随后 gate 以哈希不符报错，掩盖真实 I/O 错误 | S4 Low | 诊断误导，非放行 | 保持登记；建议后续改为传播 `E_INPUT`（未改，避免影响上游测试断言） |
| D2-05 | `sep-core/src/**` 非测试区 | 835 处 `.unwrap(`、50 处 `.expect(`、0 处 `panic!`（独立复算） | S3 Medium | 冻结副本潜在 panic 面，C-14 存量 | **已建立 Tier B 棘轮**（`sep-core/tests/unwrap_ratchet.rs`，只许下降）；存量随再基线消化 |
| D2-06 | `thorndike-core/src/wm.rs:591` | `serde_json::to_string(&value).unwrap_or_default()`：序列化失败写空行且不报错 | S4 Low | 台账行静默损坏（对 `Value` 实际几乎不触发） | 登记；建议改 `map_err` 传播（未改） |
| D2-07 | `thorndike-core/src/wm.rs:595,677,1172,1578,1775` | `let _ = std::fs::create_dir_all(parent)` 后由 `write_atomic` 兜底报错 | S4 Low | 错误诊断不精确，不静默成功 | 登记；建议改 `?` 传播（未改） |
| D2-08 | `thorndike-core/src/{content.rs,checks/transcription.rs}` | 非测试区 10 处 `.unwrap()`（9 静态正则 `LazyLock`＋1 正则捕获组） | S4 Low | 逻辑安全但无增量防线 | **已修**：改 `.expect("静态正则合法")`；`lib.rs` 增 `#![cfg_attr(not(test), deny(clippy::unwrap_used))]`，非测试区 `.unwrap()` = 0 |
| D2-09 | `sep-core/src/termbase/render.rs:240-243`；`cli` `TermbaseCommand::Render` | 无 `--dry-run`／`--out`（C-13 后置） | S4 Low | 写盘不可预演、不可另存 | **已修（ADR-0175）**：`--dry-run`、`--out`（与 `--check` 互斥 `E_TB_ARGS`）；2 单测 |
| D2-10 | 全仓非测试区 | `static mut` 0、`TODO/FIXME/XXX/HACK` 0、`unsafe` 0、硬编码盘符 0；`Command::new("git")` 27 处（`clean.rs` 已隔离 `GIT_*` 环境变量，其余按各自既有调用口径） | Info | 正向确认：无未登记不安全面 | 维持；`junk.rs` 已在本批补齐环境隔离（089 C-36） |
| D2-11 | `rules/05/rust-engineering.md:25` 等 | 继承 SEP-CN 指针 `results/t065-reproducibility.md` 等在本仓不存在（历史 ADR／继承规则文本） | S4 Low | 文档指针悬空，不影响门禁 | 登记；历史 ADR 只追加不改写；继承规则按 `rules/00` §8 读作参照 |

## 2 文档与交叉核验

* `specs/README.md` 编号连续：088、089、090 均已登记；ADR 索引 174 行与新 ADR-0175 一致（`tests/adr_index.rs` 实跑通过）。
* 089 修复后的 `rules/05/rust-engineering.md` R4.4／R5／R6／R9.3 不再引用不存在的 `results/cache-policy.md` 等文件。
* `sep-core/BOOK-ADAPTATION.md` 已增 §7 登记本批四处受控偏离（`termbase/{render,mod,repair}.rs`、`checks/{cite,grammar,en_source}.rs`、`tests/unwrap_ratchet.rs`）。
* README／`thorndike-core/README.md` 命令表已同步 `rounds write`／`lane log`／`--require-r17`／`--validate`。

## 3 正向确认

* `sep-core/src/atomic_file.rs`：同目录唯一临时文件 `create_new` → fsync → 读回校验 → rename，失败清理，符号链接目标不跟随（单测覆盖）。
* `thorndike-core/src/tei.rs`、`checks/toolchain.rs`、`checks/sources.rs` 非测试区无 `unwrap/expect/let _`（0 命中），错误路径均返回 `AppError`。
* `thorndike-core/src/termbase.rs` 仅 3 处非测试 `let _`（临时文件清理与 `write!` 格式化，均为无副作用失败），无静默吞错。
