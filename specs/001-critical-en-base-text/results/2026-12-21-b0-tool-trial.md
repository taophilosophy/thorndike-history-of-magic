# 2026-12-21 B0 多轮独立直读工具链试金石报告（证据补齐 2026-12-22）

* **任务**：001-B0（多轮独立直读与多语种结构校验工具链；rev 5／D-14／ADR-0143）
* **日期**：2026-12-21 工具与轮次记录；2026-12-22 证据落盘与复核
* **状态**：工具链完成；试金石 3 页均 ≥3 个独立 `ok` 轮次，轮次比较可复算；**3 页均未达共识（`consensus=false`、`needs_extra_round=true`）**，依 R-17 属自动加轮范围，不将任何页面计为转写完成或标 `ok`。

## 工具与证据

| 项 | 路径 | 说明 |
| -- | ---- | ---- |
| 工具源码 | `thorndike-core/src/rounds.rs` | `thorndike rounds check`／`compare`／`alto`；纯 Rust、禁 `unsafe`、无新增 Python |
| 源码哈希 | `0f0619025b11d18dfae9ff922263e73b38208268d737936b4a74da812c002bf8` | 2026-12-22 复核时点 |
| 轮次记录 | `results/b0-trial/rounds/` | 29 个 JSON：p21（8 轮）、p27（9 轮）、p28（12 轮） |
| 比较输出 | `results/b0-trial/rounds-compare.jsonl` | 3 行、10,685 B、SHA-256 `fc74b0a8d7fee225119103f7cf491d33efa0c97e9ca2747453b142fc8eb5c297` |
| ALTO 导出 | `results/b0-trial/alto/p21_r01.xml`、`p27_r01.xml`、`p28_r01.xml` | ALTO XML 4.4；哈希见下 |
| 试金石页 | 卷 VI 底本 `vol6_arlima` 扫描页 21（印刷页 xv，多语种缩略语页）、27（印刷页 3，拉丁文引文页）、28（印刷页 4，正文页） | 覆盖多语种／脚注／正文 |

ALTO 哈希：`p21_r01.xml` `b59c1f3dc8605af374df18c433d4d2447fe9cc58aea5d7e59d8532ff0e7982f3`（11,308 B）；`p27_r01.xml` `36fd961a98428a549d128afe229a244dcf6375296f8bbe37b55d6be0aee76235`（8,571 B）；`p28_r01.xml` `7dca728100885c4f9a17ddbc4e18ec55d713249b60bfa0486a324a72ab0d592c`（503 B）。

## 命令与结果

| 命令 | 结果 |
| ---- | ---- |
| `thorndike rounds check results/b0-trial/rounds` | `ok`，exit 0 |
| `thorndike --json rounds check results/b0-trial/rounds` | `ok=true`；`files=29`、`valid=29`；`statuses: ok=18, unreadable=11` |
| `thorndike --json rounds compare --out results/b0-trial/rounds-compare.jsonl results/b0-trial/rounds` | `ok=true`；`pages=3`、`records=3`、`consensus_pages=0`、`bytes=10685` |
| 连续两次 `rounds compare` 输出比较 | `cmp` 字节一致（确定性） |
| `thorndike rounds alto --out ... <round.json>` ×3 | 均 `ok`，exit 0 |
| `cargo test --locked -p thorndike-core --lib rounds::` | 6 通过 |

## 逐页轮次状态（`rounds-compare.jsonl`）

| 扫描页 | 印刷页 | 总轮次 | `ok` | `unreadable` | 共识 | 判定 | 差异计数 |
| ------ | ------ | ------ | ---- | ------------ | ---- | ---- | -------- |
| 21 | xv | 8 | 7 | 1 | `false` | `needs_extra_round` | wording 285／layout 21／language 4／punctuation 2 |
| 27 | 3 | 9 | 7 | 2 | `false` | `needs_extra_round` | wording 43／layout 2／punctuation 2／language 1 |
| 28 | 4 | 12 | 4 | 8 | `false` | `needs_extra_round` | wording 114／layout 3 |

* 每页均满足 ≥3 个独立 `ok` 轮次（7／7／4）；`unreadable` 轮次按记录保留、未删除。
* 三页轮次间仍存在文字、版式或语言标注差异，工具按 R-17 判定未达共识、需自动加轮；本轮试金石只验证工具链与记录格式可机检、比较可复算、ALTO 可导出，不将任何页面标为转写 `ok`，也不将轮次数据写入 `en/` 或 `baseline/transcription/` 正文。
* 后续：B 组生产转写须继续加轮（无固定上限）直至全部轮次一致或交用户逐条裁定。

## 结论与边界

* B0 工具链（`rounds check`／`compare`／`alto`）与试金石证据已补齐：记录校验 29/29 有效、比较输出确定性可复算、ALTO 4.4 导出成功、单测 6 例通过。
* **未决**：三页轮次共识未达成，属 R-17 自动加轮范围；不得据此宣称试金石页面转写一致。若用户要求，可继续对三页加轮或由用户裁定读法。
* 未改 `en/`、`zh/`、`baseline/transcription/`、`_sources/` 既有台账、A4 `copy-registry.json`、`sep-core/`、SEP-CN；未调用本地 OCR／LLM。
