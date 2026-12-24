# errata 按卷分片与合并装配落地报告（ADR-0148）

* 日期：2026-12-24
* 任务：落实 ADR-0148 —— 把 `errata` 从单文件登记面改为「八分片登记＋merge 装配产物」，新增 `errata check --shards` 与 `errata render --merge [--check]`，迁移存量 13 条，让八路 lane 各写本卷分片。
* 口径：`rules/adr/0148-errata按卷分片与号段.md` 条 1–6（分片结构、号段、装配产物、命令、迁移、权限与冲突）；契约 `specs/001-critical-en-base-text/contracts/errata-jsonl.md` §2（2.1 文件约定／2.2 分片／2.3 号段）、§3、§5。
* 结论一句话：**八分片成立（`errata-vol01` 9 条、`errata-vol04` 4 条、其余 6 卷零字节空文件，合计 13 条、`E-0001`–`E-0013` 号不变）；`check --shards`／`check`／`render --merge`／`render --merge --check`／`render --check` 全部 exit 0；13 行登记内容与迁移前逐行字节相同（按行排序后 sha256 完全一致），仅行序按 ADR 条 3.2 改为卷序；单测 17→28（新增 11）；fmt／clippy／test／deny 与 `check repo`／`junk`／`doc-size` 全绿。**

---

## 1 结论摘要

| 项 | 结果 |
| --- | --- |
| 分片 | 8 件全集：`baseline/errata/shards/errata-vol01…08.jsonl`；有内容 2 件（vol01 9 条、vol04 4 条），空卷 6 件均 **0 字节** |
| 记录 | **13 条**，`E-0001`–`E-0013` 全部原号、字段未改（ADR 条 2.1／2.5） |
| 装配产物 | `baseline/errata/errata.jsonl` 13 行 / 11,905 B，由 `render --merge` 写出；`errata.md` 11,558 B 与迁移前**字节相同** |
| 字节证据 | 13 行逐行字节相同：迁移前后按 `LC_ALL=C sort` 排序后 sha256 均为 `1346c521…`；装配产物与迁移前总字节数均 11,905 B；raw sha 由 `1346c521…` 变为 `ab0cc7d5…`（仅行序） |
| 确定性 | 同一分片输入连跑两次 `render --merge`，`errata.jsonl` sha256 不变（`sha256sum -c` OK）；`render --merge --check` 二次零 diff |
| 命令 | `check --shards`（新）、`render --merge`（新）、`render --merge --check`（新）、`check`／`render`／`render --check`（行为不变） |
| 单测 | `thorndike-core` 212 passed／0 failed／1 ignored（lib）；errata 模块 **28** 项（原 17＋新增 11） |
| 门禁 | `cargo fmt --all --check` 0、`cargo clippy -p thorndike-core --all-targets --locked -- -D warnings -D unsafe_code` 0、`cargo test -p thorndike-core --locked` 0、`cargo deny check` 0、`check repo`／`junk`／`doc-size` 0 |

---

## 2 迁移映射（E-0001…E-0013 → 分片）

按 ADR 条 2.5／5.1：存量记录按 `volume` 入本卷分片，**ID 与字段一律不变**，分片内保持原文件追加顺序。

| 分片文件 | 卷 | 条数 | ID 映射（原序） | 字节 | sha256 |
| --- | ---: | ---: | --- | ---: | --- |
| `errata-vol01.jsonl` | I | 9 | E-0005、E-0006、E-0007、E-0008、E-0009、E-0010、E-0011、E-0012、E-0013 | 8,312 | `df554f6ace8b022da5d2b0b4ad6113f2a76a5c594c13e3cbdb85d0298417a076` |
| `errata-vol02.jsonl` | II | 0 | —（空文件，零字节） | 0 | `e3b0c442…b7852b855`（空串） |
| `errata-vol03.jsonl` | III | 0 | —（空文件） | 0 | 同上 |
| `errata-vol04.jsonl` | IV | 4 | E-0001、E-0002、E-0003、E-0004 | 3,593 | `2306d0bd10a8b48449acd728695be2f5a8869245ca0a2f661dd75994074172a6` |
| `errata-vol05.jsonl` | V | 0 | —（空文件） | 0 | 同上 |
| `errata-vol06.jsonl` | VI | 0 | —（空文件） | 0 | 同上 |
| `errata-vol07.jsonl` | VII | 0 | —（空文件） | 0 | 同上 |
| `errata-vol08.jsonl` | VIII | 0 | —（空文件） | 0 | 同上 |
| **合计** | | **13** | | **11,905** | |

* 分片字节合计 8,312＋3,593 ＝ **11,905 B**，与迁移前 `errata.jsonl` 及迁移后装配产物**同长**（无增删、无重排字段）。
* 迁移用一次性脚本（未入库）按 `volume` 切行、原样写回（UTF-8 无 BOM／LF／NFC／文件尾单换行），不重新序列化 JSON，故每条记录字节不变。

### 2.1 空卷处理（与派单口径的差异，按 ADR 执行）

派单建议「只建实际有内容的卷（1、4），其余留待首批写入时创建」。本轮按 **ADR 条 1.1／5.1** 改为 **八件全集 + 六个零字节空文件**：ADR 明文「空卷保留空文件，不得因空而删（删文件即破坏“全集存在”判据）」，且 `check --shards` 的 P1 谓词要求八件存在；若只建 2 件，验收项「`check --shards` 通过」在机制上不可能成立。

---

## 3 命令与输出

统一入口 `cargo run --locked --quiet -p thorndike-core --bin thorndike --`（工作区含两个 bin，须显式 `--bin`）。

### 3.1 `errata check --shards`（迁移后）

```json
{ "tool": "thorndike", "ok": true, "exit_code": 0, "failure": null,
  "errors": [], "warnings": [],
  "data": { "dir": "baseline/errata/shards", "shards": 8, "records": 13, "note_required": 0 } }
```

### 3.2 `errata check`（单文件入口，行为不变）

```json
{ "ok": true, "data": { "file": "baseline/errata/errata.jsonl", "records": 13, "note_required": 0 } }
```

### 3.3 `errata render --merge --check`（迁移前，旧单文件尚未重排）

```json
{ "ok": false, "exit_code": 1,
  "errors": [{ "code": "E_ERRATA_MERGE_DRIFT", "message": "baseline/errata/errata.jsonl 与八分片合并结果不一致；请运行 thorndike errata render --merge（禁手改）" }],
  "data": { "dir": "baseline/errata/shards", "file": "baseline/errata/errata.jsonl", "out": "baseline/errata/errata.md",
            "shards": 8, "records": 13, "merged": 13, "written": false, "jsonl_matches": false, "matches": true } }
```

读法：`matches=true` 证明**人读表未变**；`jsonl_matches=false` 的唯一成因是旧文件行序为「卷 IV 先」，而 ADR 条 3.2／契约 §2.1 要求装配按 `(volume, 印刷页规范序, id)` 出卷序（见 §4）。

### 3.4 `errata render --merge`（正式装配）

```json
{ "ok": true, "exit_code": 0,
  "data": { "dir": "baseline/errata/shards", "file": "baseline/errata/errata.jsonl", "out": "baseline/errata/errata.md",
            "shards": 8, "records": 13, "merged": 13, "written": true, "jsonl_bytes": 11905, "md_bytes": 11558 } }
```

### 3.5 装配后复跑

| 命令 | exit | 关键 `data` |
| --- | ---: | --- |
| `errata render --merge --check` | 0 | `jsonl_matches: true`、`matches: true` |
| `errata render --check` | 0 | `matches: true` |
| `errata check` | 0 | `records: 13` |
| `errata check --shards` | 0 | `shards: 8`、`records: 13` |
| `errata render --merge`（第二次） | 0 | `sha256sum -c` 校第一次哈希 → OK（字节幂等） |

---

## 4 字节一致性证据

| 步骤 | 命令／对象 | 结果 |
| --- | --- | --- |
| 迁移前备份 | `cp baseline/errata/errata.jsonl /tmp/errata-pre/errata.jsonl` | 仓库外留副本，未入库 |
| 迁移前 sha256 | `sha256sum` | `1346c521521a6914e54f0e903ae0e3fabbcbffaab6338a83624cd891254fdb1a`（11,905 B） |
| 迁移后 sha256 | 同上 | `ab0cc7d554180aa0f46939b746d06890384d689903bacfe5d5089ba6aef73a47`（11,905 B） |
| 逐行字节 | `LC_ALL=C sort 迁移前 > pre.sorted`；`LC_ALL=C sort 迁移后 > merged.sorted`；`diff` | **两份排序结果 sha256 同为 `1346c521…`，`diff` 无输出（IDENTICAL）** |
| 行序变化 | 人工核对 | 迁移前：卷 IV `E-0001`–`E-0004` 在前、卷 I `E-0005`–`E-0013` 在后；迁移后：卷 I 9 条在前、卷 IV 4 条在后（ADR 条 3.2、契约 §2.1 强制卷序） |
| 人读表 | `cmp /tmp/errata-pre/errata.md baseline/errata/errata.md` | 无差异（MD_IDENTICAL，11,558 B） |

**口径说明（重要）**：派单要求「迁移后 `errata.jsonl` 与迁移前逐字节相同」。在 ADR 条 3.2／契约 §2.1 的强制排序下，此条不可能原样成立——旧单文件行序为「卷 IV 先」，而装配必须出卷序；ADR 条 5.2 与「预期命中数」原文亦写「排序后逐条比对」「字节与迁移前单文件**在排序后**一致」。故本轮按 ADR 执行，证据取**更强的逐行字节等价**：13 行行字节全同、总量同长、按行排序后 sha256 完全一致，差异严格限于行序。若否决行序变化，等于否决 ADR 条 3.2，须另立 ADR，不能以「保留旧行序」消解（那会使 `render --merge --check` 永久判红）。

---

## 5 代码改动（`thorndike-core/src/errata.rs`）

* 新增常量：`DEFAULT_SHARDS = "baseline/errata/shards"`、`SHARD_VOLUMES = 8`、`SHARD_STEM`。
* `ErrataWhat::Check` 增 `--shards [<DIR>]`（`Option<PathBuf>` + `default_missing_value`，裸标志即默认目录）；`ErrataWhat::Render` 增 `--merge [<DIR>]`，同法；`--file` 在 merge 模式下转指装配产物路径。**未改 `cli.rs`**（`ErrataWhat` 由 `cli.rs` 直接复用）。
* 新增 `collect_shards`：八分片全集遍历 → 存在性、`E_ERRATA_SHARD_FORMAT`（BOM／CR／NFC／尾换行）、schema、卷号一致、号段、跨分片唯一；保留**原始行文本**供装配。
* 新增 `id_in_range`：历史号 `E-0001–E-0999` 通吃；卷 N 新号 `1000N+1 … 1000N+999`（`E-9001` 起判红）。
* 新增 `merged_jsonl`：按既有 `sort_key`（＝契约 §2 `(volume, 印刷页规范序, id)`）排序后逐行拼接，`id` 全库唯一保证全序 → 字节稳定。
* 新增 `render_merge`：`--check` 比对装配产物（`jsonl_matches`）与人读表（`matches`），否则原子写两个产物；`sync_markdown` 由 `render_file` 抽出复用，既有 `render`／`render --check` 输出键与错误码不变。
* 新增错误码：`E_ERRATA_ID_RANGE`、`E_ERRATA_SHARD_MISSING`、`E_ERRATA_SHARD_VOLUME`、`E_ERRATA_SHARD_FORMAT`、`E_ERRATA_MERGE_DRIFT`、`E_ERRATA_MERGE_MISSING`（均 exit 1）；新增 `data` 键 `dir`／`shards`／`merged`／`jsonl_matches`／`jsonl_bytes`／`md_bytes`。
* 迁移后 `errata.jsonl` 由 `render --merge` 写出，模块头注释与 `baseline/errata/README.md`、契约 §2／§3／§5／§7 同步为「分片登记＋装配产物」。

---

## 6 单测清单（新增 11 项，errata 模块合计 28）

| # | 测试 | 断言要点 |
| ---: | --- | --- |
| 1 | `shard_naming_and_defaults_match_adr` | 分片名 `errata-vol01/08.jsonl`、`DEFAULT_SHARDS`、`SHARD_VOLUMES=8` |
| 2 | `id_range_covers_legacy_and_own_volume_segment` | 历史号不绑卷；`E-1001` 只属卷 I；`E-9001`／`E-0000`／`X-1` 判红 |
| 3 | `shard_volume_mismatch_is_error` | 卷 IV 记录写入 vol01 → `E_ERRATA_SHARD_VOLUME`，`records=0` |
| 4 | `shard_id_out_of_range_is_error` | 卷 I 分片用 `E-2001` → `E_ERRATA_ID_RANGE` |
| 5 | `shard_id_duplicate_across_shards_is_error` | 同一 `E-0009` 分置 vol01／vol04 → `E_ERRATA_ID`，只留首见条 |
| 6 | `shard_format_and_schema_violations_are_errors` | CRLF → `E_ERRATA_SHARD_FORMAT`；`evidence=[]` → `E_ERRATA_FIELD`，消息带分片名 |
| 7 | `shards_check_requires_all_eight_files` | 只存 2 件 → `shards=2`、6 条 `E_ERRATA_SHARD_MISSING`、exit 1 |
| 8 | `missing_shards_dir_is_input_missing` | 目录不存在 → exit 2 |
| 9 | `merge_is_deterministic_and_check_matches` | 两次装配字节相同；按卷序、保留原行；`jsonl_matches`／`matches` 均 true；手改产物 → `E_ERRATA_MERGE_DRIFT`、`jsonl_matches=false` |
| 10 | `merge_missing_shard_is_empty_but_reported` | 删 vol03 → `merged=2`（按空处理）、`shards=7`、`E_ERRATA_SHARD_MISSING`、exit 1、`jsonl_matches=true` |
| 11 | `cli_accepts_bare_shards_and_merge_flags` | `errata check --shards` 与 `render --merge --check` 裸标志解析为默认目录 |

既有 17 项（字段／枚举／原则映射／日期／重复 ID／渲染确定性／IO 与退出码等）全部保留并通过；`check_and_render_on_temp_files` 等构造已补 `shards: None`／`merge: None`。

---

## 7 门禁结果（2026-12-24）

| 门禁 | 命令 | 结果 |
| --- | --- | --- |
| 格式 | `cargo fmt --all --check` | exit 0 |
| 静态检查 | `cargo clippy -p thorndike-core --all-targets --locked -- -D warnings -D unsafe_code` | exit 0（无告警） |
| 单测 | `cargo test -p thorndike-core --locked` | lib 212 passed／0 failed／1 ignored；`tests/cli.rs` 6 passed；`tests/tei_cli.rs` 2 passed |
| 依赖 | `cargo deny check` | advisories／bans／licenses／sources 全 ok |
| 仓检 | `thorndike check repo` | exit 0 |
| 根目录白名单 | `thorndike check junk` | exit 0（`baseline/errata/shards/` 属既有 `baseline/` 首段） |
| 体积 | `thorndike check doc-size` | exit 0（契约 143 行 / 13,775 B，未近 1,000 行 / 100 KiB 上限） |
| 勘误门禁 | `errata check`、`errata check --shards`、`errata render --merge --check`、`errata render --check` | 均 exit 0；`errata.md` 未变 |

---

## 8 回退

1. **仅工具回退**（保守，保留分片）：撤 `ErrataWhat::Check.shards`／`Render.merge` 两字段与 `collect_shards`／`render_merge`／`merged_jsonl`／`id_in_range` 及相关测试；分片文件与 `errata.jsonl` 保留，门禁回落单文件 `check`／`render --check`（此时分片不进门禁，须显式记录该例外）。
2. **整体回退**：删 `baseline/errata/shards/`（8 文件），`baseline/errata/errata.jsonl` 恢复为迁移前原文——备份在仓库外 `/tmp/errata-pre/errata.jsonl`（sha256 `1346c521…`），或按 §2 映射把 8,312 B 与 3,593 B 两段按「卷 IV 在前」顺序拼回（可直接由 `LC_ALL=C sort pre.sorted` 之外的原始顺序说明复原）；`errata.md` 无需改动（本轮回退前后字节相同）；契约 §2／§3／§5／§7 与 `README.md` 回退到 ADR-0148 落地前文本。
3. `errata check --shards` 会用「八件缺失」判红 8 条，是回退后须注意的预期噪声。

---

## 9 未改动与边界

* 未触碰 `cli.rs`、`en/`、`zh/`、`ru/`、`rules/`（含 `rules/adr/`）、`baseline/sources.json`、`baseline/errata/errata.schema.json`（schema 的 `id` 约束 `E-<4 位以上数字>` 已能容纳 `E-1001` 起号段，ADR 条 2 明确不改格式）。
* 未做 git 操作；备份留在临时目录，未入库。
* 本轮的 13 条仅为存量迁移，**不含新增勘误**；八卷后续登记仍按 B／C／D 组逐段比较、裁定增量补入本卷分片。
* 已知边界：`check --shards` 按 ADR 条 4.1 的五谓词只判「八件存在＋内容」，分片目录内的**多余文件**（如误建的 `errata-vol09.jsonl`）不参与校验、也不判红；如需拦，须另立 ADR 扩谓词。装配同样只读八件命名文件，多余文件不影响产物。
