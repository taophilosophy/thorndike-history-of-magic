# V1.2 批 A（重做）用户按 R-17 裁定清单：`vol1_1929_dli` scan 60–66（2027-01-02）

裁定日期：2027-01-02 | 裁定人：用户 | 依据：用户 2027-01-02“批准所有建议”（选项 A）| ADR：ADR-0188（D-25）| 机器清单：`2027-01-02-batch-a-user-adjudication.json`

## 0 结论

* 本清单为**独立裁定记录**（不改写任何轮次 JSON）：`_sources/ocr/vol1_1929_dli/rounds/` 21 份（`r01`–`r03` × scan 60–66）经用户按 R-17“未共识须交用户裁定”分支裁定，**批准其归一后工作读数**为这 7 页的工作底本。
* 明确承认：该 7/7 `consensus` 来自裁定与上标空格归一后写盘，**不是独立盲读三轮天然一致**（未改 `raw/` 原生 `compare` 为 0/7，7 页全 `needs_extra_round`）；`raw/` 21 份未改盲读原件保留为见证。
* R-17 元数据统一盖写缺陷（`session_id`／`model`／`created_at` 全批各 1 个值）如实留档；本批不得作为“独立盲读天然共识”样本引用，且 `rounds/` 保持冻结不改。

## 1 范围与状态

| 项 | 值 |
| -- | -- |
| 副本 | `vol1_1929_dli`（卷 I，1929 订正二印） |
| 扫描页 | 60–66（印刷页 p.14–20） |
| 轮次 | r01、r02、r03，共 21 份记录 |
| 状态前 | 待用户按 R-17 裁定（not ok；ADR-0186） |
| 状态后 | 用户按 R-17 裁定批准为归一后工作底本（adjudicated working text） |

## 2 七项裁定（2026-12-30 高倍裁切，2027-01-02 随本裁定批准）

| # | 位置 | 裁定（印本） | 三轮原读 | 依据 |
| - | ---- | ------------ | -------- | ---- |
| R-1 | p.16 脚注³ 期刊名 | `Mitteil.` | r01 `Mittheil.`／r02 `Mitteil.`／r03 `Mittell.` | `crops/p16_fn3b.png` 800 dpi |
| R-2 | p.16 脚注³ 人名 | `Ilehn` | r01／r02 `Hehn`／r03 `Ilehn` | `crops/p16_hehn_final.png` 1000 dpi；推翻“按常识改 Hehn” |
| R-3 | p.18 脚注⁴ 页码 | `p. 296` | r01 `296`／r02 `206`／r03 `206` | `crops/p18_fn46b.png` 800 dpi |
| R-4 | p.18 脚注⁶ 标点 | `Ibid, p. 158.`（无句点） | r01／r02 无句点／r03 有句点 | 同上 |
| R-5 | p.20 脚注² 书名缩写 | `Assyr.-Babyl.` | r01／r03 `Assyr.-`／r02 `Assyri-` | `crops/p20_fn2b.png` 800 dpi；补核 `state/audit-2027-01-01-rulings/v12_p66_Assyr_seam2.png` 600 dpi |
| R-6 | p.19 咒文 | `kamkal` | 三轮均 `kamkal` | `crops/p19_kankal3.png` 1600 dpi；推翻 ADR-0169 旧裁 `kankal` |
| R-7 | p.15 正文 | `what is Semitic.`（无逗号） | r01／r02 `,Semitic`／r03 无逗号 | `crops/p15_semitic.png` 800 dpi；推翻旧裁 `,Semitic` |

* 依据裁片位于 `state/001-lane-V1.2/redo-2026-12-30/crops/`（本地保留，不入库）；§2 所引相对路径均相对该目录。

## 3 脚本清单外 4 处补改（2027-01-01 600 dpi 补核，方向均合印本）

| 文件 | 位置 | raw 原读 | 现行落盘 | 页图核验 |
| ---- | ---- | -------- | -------- | -------- |
| `r01_scan_0060.json` | footnotes `de l’Égypte, I (1900), 79-90` | `79-90` | `79-90.` | `v12_p60_fn_right.png`：句末有句点 |
| `r01_scan_0065.json` | quote `kankal herb` | `kankal` | `kamkal` | `p19_kankal3.png`：印本 `kamkal` |
| `r02_scan_0066.json` | footnotes `Beiträge zur Kenntnis der Assyri-` | `Assyri-` | `Assyr.-` | `v12_p66_Assyr_seam2.png`：缩写点＋连字符后换行 `Babyl.` |
| `r03_scan_0064.json` | footnotes `⁶Ibid., p. 158.` | `⁶Ibid.,` | `⁶Ibid,` | `p18_fn46b.png`：与 R-4 一致 |

## 4 差异与证据

* 逐行差异（158 行）：`specs/088-rounds-write-and-ledger-rustify/results/2027-01-01-v12-redo-raw-vs-final-diff.json`（结构／行数零变化：`structure_changed=false` 21/21；上标空格 146、裁定 7、裁定＋空格 1、清单外补改 4）。
* 哈希冻结（`raw/` 与现行 `rounds/` 42 件）：`specs/088-rounds-write-and-ledger-rustify/results/2027-01-01-v12-raw-and-rounds-sha256.json`。
* 未改盲读见证：`_sources/ocr/vol1_1929_dli/raw-redo-2026-12-30/`（21 件，与 `state/001-lane-V1.2/redo-2026-12-30/raw/` 及冻结清单哈希全等）。
* 原生比较：未改 `raw/` 运行 `thorndike rounds compare` 为 0/7 共识（7 页全 `needs_extra_round`）；现行 `rounds/` 为 7/7（归一后）。

## 5 条件与边界

1. 本批准仅及 scan 60–66 这 7 页的归一后工作读数；`rounds/` 21 份保持冻结，任何再读须经 `thorndike rounds write` 写入新 `round` 槽位，禁止回写。
2. 本批不得作为“R-17 独立盲读三轮天然共识”样本引用；该缺陷与统一盖写元数据一并留档于 ADR-0186／ADR-0188。
3. 本批页若进入 `baseline/transcription/` 台账与 E 组装配，仍须按 lane 正常验收另步执行；本裁定不替代。
4. 如日后对某读法有异议，以 `raw/`、本清单与 600–1600 dpi 页图复核为准，不改写已冻结轮次。
