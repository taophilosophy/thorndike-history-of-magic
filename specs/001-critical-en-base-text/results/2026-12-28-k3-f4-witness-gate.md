# 001-K3 F4 边界核验：`witness check` 并入（2026-12-28）

* **任务**：K3 余项——把 `witness check` 并入 F4 边界核验门禁（ADR-0150 条 8.3）。
* **命令**：`./target/release/thorndike.exe --json witness check baseline/witnesses/textlayer/registry.json --archive _sources/archive/derived-pdfs.tar --originals _sources/archive/originals.tar`
* **结果**：退出 0；`ok: true`；`errors: []`；`warnings: []`；`data`：`copies=48`、`textfree_files=0`、`archive_verified=48`、`originals_verified=48`、`pages_files=45`、`pages=39444`、`statuses={empty:1736, ok:37708}`。
* **判据**：退出 0 且 0 error、0 warning；`copies=48`（45 本有页见证＋3 本 `text_layer=no` 补登）、`archive_verified=48`、`originals_verified=48`、`pages_files=45`、`pages=39444`（与 086／084 2026-12-28 归档校验一致）。
* **边界核验配套**：`git ls-files '_sources/**'` 输出 0 行（`_sources/` 未入库）；`thorndike --json check repo` 退出 0（含 `toolchain` 违例 0）。
* **并入位置**：`ren-wu-shu-001.md` F4 条与 `tasks.md` F4 行增列本命令与判据；契约 `contracts/textlayer-witness.md` §10 与变更记录同步；F4 整体执行仍随 F 组。
* **说明**：`_sources/archive/*.tar` 不入库，故该命令不并入 `check repo`／CI 常规门禁；F4 执行时在本地 `_sources/` 就位前提下运行。
* **限制**：`witness check` 不校验卷覆盖完整性（契约条 45），该口径照录不改。
