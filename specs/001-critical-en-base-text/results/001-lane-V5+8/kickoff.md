# 001 lane 开工卡 — V5+8（卷 V → 卷 VIII）

| 字段 | 值 |
| ---- | ---- |
| lane | `V5+8` |
| 版本 | 卡 rev 0（2026-12-24；随 001 rev 9，依 `spec.md` §1.4（并路规则）、`plan.md` §9 第 1／7 条、ADR-0147 条 1.4／条 4.1、ADR-0150 条 4.6–4.7） |
| 日期 | 2026-12-24 |
| 状态 | **待开**（双前置门未过；且卷 V、卷 VIII 的 K2 词级门槛均**未标定**，门 A 不可判绿） |

## 1 承接卷与副本清单

* 承接：卷 V（1941 Columbia UP 初版初印；印刷页 `xxii + 695`）→ 卷 VIII（1958 Columbia UP 初版初印；印刷页 `viii + 808`），**卷内按序、卷间不混写**。
* 排序口径：各卷底本置首，对校按 `baseline/alt-sources.json` 登记序。`sha256` 取登记值前 12 位。

### 1.1 卷 V（5 本＝底本 1＋对校 4）

| 序 | `copy_id` | role | sha256（前 12） | pdf_pages | 文本层 |
| -: | ---- | ---- | ---- | ----: | ---- |
| 1 | `vol5_1941_osu` | base | `50a35426fe03` | 728 | yes（PDFKit；页覆盖 88.3%，缺字 85 页） |
| 2 | `vol5_1941_ignca38122` | alt | `d87001e7b0fa` | 726 | **no**（Acrobat 9 ImgConv；Second printing，455px 低清） |
| 3 | `vol5_1941_zl-0e7c0126` | alt | `0e7c0126095d` | 728 | yes（IA PDF；现代重印） |
| 4 | `vol5_1941_zl-2fe8da3e` | alt | `2fe8da3eb6ea` | 730 | yes（IA PDF；1941 初版初印） |
| 5 | `vol5_1959_dli` | alt | `f3f3e52dda51` | 726 | **no**（`libtiff/tiff2pdf`；1959 第三印） |
| 合计 | 5 本 | base 1／alt 4 | — | **3,638** | 有字 3／无字 2 |

### 1.2 卷 VIII（5 本＝底本 1＋对校 4）

| 序 | `copy_id` | role | sha256（前 12） | pdf_pages | 文本层 |
| -: | ---- | ---- | ---- | ----: | ---- |
| 1 | `vol8_1958_osu` | base | `dede59fa2af0` | 824 | yes（PDFKit；页覆盖 73.8%，缺字 216 页；索引区隔页缺字最多） |
| 2 | `vol8_1958_ignca38125` | alt | `df45c9dc6fe1` | 822 | **no**（Acrobat 9 ImgConv；原 2026-12-16 底本，485px 低清） |
| 3 | `vol8_1958_zl-50e12d2c` | alt | `50e12d2cbb31` | 824 | yes（IA PDF；印次待核，非初印） |
| 4 | `vol8_1958_zl-611995c7` | alt | `611995c76a4b` | 824 | yes（LuraDocument 2.68；1958 初印） |
| 5 | `vol8_1958_zl-b3ff962c` | alt | `b3ff962cf6ce` | 824 | yes（IA PDF；现代重印） |
| 合计 | 5 本 | base 1／alt 4 | — | **4,118** | 有字 4／无字 1 |

* 本 lane 无副责 lane；两卷各 5 本全在本 lane，两卷各一汇合点。

## 2 页读量与占比

| 项 | 值 |
| ---- | ---- |
| 卷 V 页读 | 3,638 页图 ×3＝**10,914**（7.2%） |
| 卷 VIII 页读 | 4,118 页图 ×3＝**12,354**（8.2%） |
| 本 lane 合计 | **23,268**（15.4%；八路第二长段） |
| 校验 | 10,914＋12,354＝23,268 ✅；两卷实算与 §1.4 完全一致（无拆分，无名义差额） |

* 逐本页读（卷 V）：728×3＝2,184；726×3＝2,178；728×3＝2,184；730×3＝2,190；726×3＝2,178。
* 逐本页读（卷 VIII）：824×3＝2,472；822×3＝2,466；824×3＝2,472；824×3＝2,472；824×3＝2,472。

## 3 双前置门（两卷**各自独立**放行；前卷绿不等于后卷绿）

### 3.1 门 A：本卷 K2 全绿（ADR-0150；ADR-0147 条 4.1）

| 判据 | 口径 | 卷 V 现状 | 卷 VIII 现状 |
| ---- | ---- | ---- | ---- |
| ① 页数守恒 | textfree 副本 `pdf_pages`＝原件；`strip=no-op` 不适用（条 3.6） | 未测 | 未测 |
| ② 页图同哈希 | 抽 ≥20 页＋全部异常页与原件一致；否则禁用回退 | 未测 | 未测 |
| ③ 词级 token 覆盖 | 卷级中位 ≥ 附表门槛 | **未标定**（附表 III／IV／V／VII／VIII 均“待 A 轨实测后补”） | **未标定**（同） |
| ④ 无文本层残留 | `witness check <registry> --textfree _sources/critical/textfree` 不报 `E_WIT_RESIDUAL_TEXT` | 未跑 | 未跑 |

* **关键阻塞**：两卷 ③ 均无门槛值；ADR-0150 条 4.7 明定未标定卷“不得判全绿”，故本 lane 两卷现均不可放行，须先由主会话完成 A 轨全量实测并补附表。
* 卷 VIII 底本页覆盖 73.8%（八卷最低），缺字集中在 86–105、202–217、301–318、693–711 等段；门槛标定须以逐页中位为准，不得用 pooled 覆盖率掩盖短页漏字（条 4.5）。

### 3.2 门 B：L1 内容形态（D-19）

| 判据 | 现状（两卷同） |
| ---- | ---- |
| 契约／Schema／`content check` | 已落（`contracts/content-forms.md`＋三份 Schema；CLI 已实现） |
| ≥4 页试金石 | 写卡时（02:44）无此目录；02:57 后落 `specs/001-critical-en-base-text/results/l1-trial/`（仅 README＋合成夹具＋工具日志，真实页试金石未交），L1 仍标“待执行” → **未过** |

**结论**：门 A ③ 无门槛（两卷）、门 B 未过 → 不得开工；本卡不构成放行凭据。

## 4 写域

| 路径 | 权限 | 说明 |
| ---- | ---- | ---- |
| `_sources/critical/ocr/<copy_id>/`（**当前卷** 5 个副本） | 写 | 一次只在一卷写域内活动（ADR-0147 条 1.4） |
| `_sources/critical/textfree/**` | 只读 | 唯一渲染源（ADR-0150 条 3.1） |
| `baseline/witnesses/textlayer/**` | **禁读禁写** | B 组硬隔离（条 5.1） |
| `baseline/transcription/vol5/`、`vol8/` | 写（**仅当前卷**） | 卷级台账唯一写者；两目录均不存在，开工时按卷新建 |
| `baseline/witnesses/vol5/`、`vol8/` | 写（**仅当前卷**） | `variants.tei.xml`／`variants.jsonl`／`summary.md` |
| `baseline/witnesses/textlayer-diff/vol5.jsonl`、`vol8.jsonl` | 写（**仅当前卷**） | C／D |
| `baseline/errata/shards/errata-vol05.jsonl`、`errata-vol08.jsonl` | 写（**仅当前卷**） | 号段 `E-5001`／`E-8001` 起（ADR-0148 条 2.2）；目录未建 |
| `results/001-lane-V5+8/` | 写 | 报告、批次日志、两卷各一份闭合记录 |
| `en/`、`thorndike-core/`、`errata.jsonl`、`errata.md`、两份登记、001 四件套 | **禁写** | 主会话单点 |
| `rules/`、`zh/`、`sep-core/` | **禁写** | 冻结／无人写 |

* **卷间不混写**：同一提交内不得同时出现卷 V 与卷 VIII 的写域路径（ADR-0147 条 6.7）；前卷 E 装配完成、卷域移交主会话后，方开下一卷 C（条 1.4）。

## 5 汇合点与角色

* **角色：主责**（`spec.md` §1.4；ADR-0147 条 1.3）。本 lane 有**两个卷级汇合点**：卷 V 汇合点、卷 VIII 汇合点，各自独立跑 B／C／D，不合并裁定。
* **顺序**：卷 V 全 5 本 B 段齐 → 卷 V C／D → 主会话装配卷 V `en/` 并接收卷域 → 卷 VIII B／C／D → 装配。卷 V 未闭合前不得开卷 VIII 的 C／D。
* **E 装配**：由主会话按卷流水装配 `en/`（ADR-0147 条 1.5）。
* **并发约束**：同一时刻只一个卷的 C／D 写者；提交按卷域分批、只一个会话跑 `git add／commit`。

## 6 验收命令

| 判据 | 命令 | 现状 |
| ---- | ---- | ---- |
| 页覆盖 100% | `cargo run --locked --release -- check transcription`（分卷跑，不混卷） | 命令可用 |
| 每页 ≥3 轮且共识 | `cargo run --locked --release -- rounds check <当前卷 rounds 目录>` | 命令可用 |
| 差异登记 | `cargo run --locked --release -- errata check --file baseline/errata/shards/errata-vol0{5,8}.jsonl` | `--shards`／`render --merge` **未实现**（ADR-0148 条 4.1–4.2）；过渡期按 `--file` 逐卷校验 |
| 页级台账 | `cargo run --locked --release -- check pages` | 命令可用 |
| 越界检查 | `git status --porcelain` | 须只现**当前卷**域；跨卷同时出现即判红 |
| （门 A 凭据） | `cargo run --locked --release -- witness check <registry> --textfree _sources/critical/textfree` | 主会话跑并交付，分卷判据 |

## 7 基准钉

| 项 | 值（写卡时实测，2026-12-24；只读命令 `git rev-parse`） |
| ---- | ---- |
| `HEAD` | `65e5fa4`（`65e5fa4d7760ceae268592769479616d962c245f`，2026-12-24 01:41:36 +0800） |
| `rules/00-book-project.md` SHA-256 | `ba5b168df33967fab84b2ccba89037423261472fbaec8cace85e0058272cb923` |
| `rules/layout.json` SHA-256 | `b39ab0cc3f55815e8e6294d66b48773bbfaba2008b0d5c81b99aa9f395bef6f3` |
| 附钉（只读参考）`baseline/sources.json` | `8572f24bab33343dcf8e2a6ecacd13ee634a1732891d228df60834c60c57c043` |
| 附钉（只读参考）`baseline/alt-sources.json` | `b0223203df4c2dd20878bcbb8b554dbc60e49bd1f29fc55a8992d68524b47ad1` |

* 冻结窗口内规则面与登记面只读（ADR-0147 条 5.2）；**换卷前重钉一次**（两卷各需自己的开工钉），开批前按 `rules/00-book-project.md` §9.4 执行。

## 8 回退

1. 单卷作废：删**当前卷** 5 副本 `_sources/critical/ocr/<copy_id>/` 与该卷台账追加行、该卷分片追加行；另一卷产物不动（ADR-0147 回退条 2）。
2. 并路拆分（不改其他 lane）：拆回单卷串行——先闭合卷 V 再开卷 VIII，已闭合卷不回炉（ADR-0147 回退条 3）。
3. 整体并行编排撤回：本卡随 `plan.md` §9 与八张 lane 卡撤销，回落 rev 7 串行卷序。
4. 回退不得动 `en/` 既成文件、A4 登记与既有勘误历史。

## 9 声明与上报

* **未读见证本声明**：本 lane B 段不读、不写 `baseline/witnesses/textlayer/**`；C／D 阶段仅只读 `pages.jsonl`（ADR-0150 条 5.1／5.2）。
* 待上报：① 卷 V／VIII 词级门槛均未标定（A 轨未产出），门 A 不可判绿——**A 轨落地是本 lane 的关键前置**；② L1 试金石未跑；③ `errata check --shards`／分片目录未就位；④ 卷 VIII 底本页覆盖 73.8% 为八卷最低，标定时须防 pooled 口径掩盖缺字段。
