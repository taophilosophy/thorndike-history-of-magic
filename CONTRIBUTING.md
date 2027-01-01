# 参与贡献

本项目是林恩·桑代克《A History of Magic and Experimental Science》的原文逐页转写、校勘与后续中译工程。当前阶段翻译流程暂停，`zh/` 仅保留骨架；工作重点是 `en/` 原文逐页转写与原文治理（台账、版式记录、勘误、第二见证）。

## 开工前必读

1. `AGENTS.md` 与 `rules/00-book-project.md`
2. `rules/08-intent-first.md`（先写清意图、目标/非目标、验收判据与作废条件）
3. `baseline/README.md`（页级台账与版式台账格式）
4. `thorndike-core/README.md`（检查器与开发环境）

## 原文转写纪律

* **零信任**：禁止以任何既有 OCR、PG/IA/DLI 文本或他人转录作底稿；必须由当前模型直接读取 `_sources/` 扫描页图逐页转写。
* 原书拼写、标点、大小写、变音符、引文与页界一律照录；原书错字不静默改正，登记 `baseline/errata/`。
* 页界用 `<!-- p.N -->`（罗马页 `<!-- p.xii -->`，无印刷页码 `<!-- scan.N -->`）；脚注键 `fn<印刷页>-<页内序号>`；跨页续接须在 `pages.jsonl` 与 `layout.jsonl` 同时记录。
* 页边短注按原书段落归属转写为该段开头的加粗短句，并在 `layout.jsonl` 记录侧别、原印刷行与段落锚点。
* 每完成一页，同步追加 `baseline/transcription/<volume>/pages.jsonl` 与 `layout.jsonl`。
* 底本 PDF 存本地 `_sources/`（不上传、不入库）；禁止修改 `C:\Users\ykla\Documents\SEP-CN`。

## 本地验证

要求：Rust stable、`rustfmt`、`clippy`、`llvm-tools`；无需 Node.js / Python / Bun。工具链为 LLVM 原生（ADR-0156）：Windows 用 `x86_64-pc-windows-gnullvm` 宿主，并把 llvm-mingw 的 `bin`（`x86_64-w64-mingw32-clang`、`llvm-ar`）置于 PATH；Linux 链接驱动 clang（默认 lld）。

```sh
cargo fmt --all -- --check
cargo clippy --all-targets --locked -- -D warnings -D unsafe_code
cargo test --locked
cargo doc --no-deps --locked
cargo deny check
cargo llvm-cov --locked --workspace --exclude sep-core --ignore-filename-regex 'sep-core' --summary-only
./target/release/thorndike --json check toolchain
# 仓库门禁（CI 同口径，不含底本 PDF 哈希）
cargo run --locked --release -- check repo
# 目录布局单一事实源（rules/layout.json ≡ rules/01 目录表；2026-12-30 审计 P-02，ADR-0172）
cargo run --locked --release -p sep-core --bin sep -- check layout
# 本地全量门禁（需 _sources/ 内八卷 PDF 在位）
cargo run --locked --release -- check all
```

> **改目录、改标题、改规则时另跑**：`cargo run --locked -p thorndike-core --bin thorndike -- summary build --check`（`toc.json` 是结构唯一事实源）、`cargo run --locked -p sep-core --bin sep -- check layout`（根级条目/容器 index）、`cargo test --locked -p thorndike-core --test adr_index`（ADR 状态与索引）。三条都是 CI 实拦项，本地先跑可避免“推上去才知道红”。
>
> 回归防线与常见误判（Pages 点目录、ruleset 拦截直推、`root-dir` 白名单、CodeQL 缓存判定）见 `specs/083-full-audit-and-remediation/results/2026-12-30/audit/05-regression-guard.md`。

## 提交规范

* 小步提交，提交信息用中文一行简述本次变更（例如：`补齐第 8–11 页版式台账并重构检查内核`）。
* 只提交与本次工作相关的文件；`_sources/`、`state/`、`script/`、`target/` 不入库。
* 行为变更须同时提交测试；修改台账格式须同步 `baseline/README.md` 与 `thorndike-core/README.md`。
* 发现缺陷请附复现命令、期望行为、实际输出与受影响的页码/文件。

## Windows 路径与 `core.longpaths`

* 仓内最长相对路径为 **189 字符**（`en|zh/Volume_I_…/31_Anglo_Saxon_…Twelfth_Century.md`）；在本机默认克隆目录下绝对路径 **247 字符**，距经典 `MAX_PATH`（260）余量仅 13 字符。
* Windows 克隆后如发现个别深路径文件缺失，先执行 `git config core.longpaths true` 再 `git checkout -- .`；无此设置时部分 git／工具会静默漏检深路径文件（本仓 2026-12-30 审计复现）。
* 新建章／节文件名请控制长度：仓内相对路径建议 ≤150 字符，避免嵌套克隆（如 `target/audit-work/...`）超过 260；CI（ubuntu）不受此限，但维护者本机需要。

## 报告问题

* 原文/校勘问题：在 issue 中注明卷、印刷页、扫描页、原文行与依据。
* 工具与供应链安全问题：参见 `SECURITY.md`，不要公开披露未修复漏洞。
