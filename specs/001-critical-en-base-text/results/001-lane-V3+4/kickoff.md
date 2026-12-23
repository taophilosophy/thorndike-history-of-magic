# 001 lane 开工卡 — V3+4（卷 III → 卷 IV）

| 字段 | 值 |
| ---- | ---- |
| lane | `V3+4` |
| 版本 | 卡 rev 0（2026-12-24；随 001 rev 9，依 `spec.md` §1.4（并路规则、页当量）、`plan.md` §9 第 1／7 条、ADR-0147 条 1.4／条 4.1、ADR-0150 条 4.6–4.7） |
| 日期 | 2026-12-24 |
| 状态 | **待开**（双前置门未过；且卷 III、卷 IV 的 K2 词级门槛均**未标定**，门 A 不可判绿） |

## 1 承接卷与副本清单

* 承接：卷 III（1934 Columbia UP 初版初印；印刷页 `xxvi + 827`）→ 卷 IV（1934 Columbia UP 初版初印，对开扫描；印刷页 `xviii + 767`），**卷内按序、卷间不混写**。
* 排序口径：各卷底本置首，对校按 `baseline/alt-sources.json` 登记序。`sha256` 取登记值前 12 位。

### 1.1 卷 III（5 本＝底本 1＋对校 4）

| 序 | `copy_id` | role | sha256（前 12） | pdf_pages | 文本层 |
| -: | ---- | ---- | ---- | ----: | ---- |
| 1 | `vol3_1934_osu` | base | `372b54951014` | 870 | yes（PDFKit；页覆盖 80.2%，缺字 172 页；索引区隔页缺字） |
| 2 | `vol3_1934_zl-28b2561b` | alt | `28b2561b3987` | 864 | yes（IA PDF；现代重印） |
| 3 | `vol3_1934_zl-5c157f2b` | alt | `5c157f2bc6b0` | 864 | yes（IA PDF；1966 第四印） |
| 4 | `vol3_1934_zl-804aec2b` | alt | `804aec2b079f` | 870 | yes（LuraDocument 2.68；1934 初印，索引核对建议本） |
| 5 | `vol3_1960_ignca38120` | alt | `4c14ff7eed92` | 860 | **no**（Acrobat 9 ImgConv；1960 第三印） |
| 合计 | 5 本 | base 1／alt 4 | — | **4,328** | 有字 4／无字 1 |

### 1.2 卷 IV（5 本＝底本 1＋对校 4；底本为对开）

| 序 | `copy_id` | role | sha256（前 12） | pdf_pages | 页当量 | 文本层 |
| -: | ---- | ---- | ---- | ----: | ----: | ---- |
| 1 | `vol4_1934_spread` | base | `3bcf4631bd6d` | 393（**对开，2 印页/页**） | 786 | yes（ABBYY FR 8.0；391/393 页有字，99.5%；文字按整页混排，须按左右半栏切分） |
| 2 | `vol4_1934_ignca38121` | alt | `38d07e195990` | 794 | 794 | **no**（Acrobat 9 ImgConv；印次待核，非初印） |
| 3 | `vol4_1934_zl-64265af4` | alt | `64265af46211` | 796 | 796 | yes（IA PDF；现代重印） |
| 4 | `vol4_1934_zl-6770f786` | alt | `6770f786eea8` | 796 | 796 | yes（IA PDF；1966 第四印） |
| 5 | `vol4_1960_dli` | alt | `566e6c6d5dcb` | 794 | 794 | **no**（`libtiff/tiff2pdf`；1960 第三印，2026-12-22 由底本降为对校） |
| 合计 | 5 本 | base 1／alt 4 | — | 3,573 | **3,966** | 有字 3／无字 2 |

* 卷 IV 页锚与换算：对开序 s（1 起）左半＝`2s−18`、右半＝`2s−17`（`baseline/sources.json` 卷 IV `printed_page_formula`）；首叶（系列半书名页正面）未拍摄，记 `missing`，不得以邻页冒补。
* 本 lane 无副责 lane；两卷各 5 本全在本 lane，两卷各一汇合点。

## 2 页读量与占比

| 项 | 值 |
| ---- | ---- |
| 卷 III 页读 | 4,328 页图 ×3＝**12,984**（8.6%） |
| 卷 IV 页读 | 3,966 页当量 ×3＝**11,898**（7.9%；按 786 印页当量折算，非按 393 PDF 页） |
| 本 lane 合计 | **24,882**（16.5%；八路最长段，B 段加速上限 6.1×） |
| 校验 | 12,984＋11,898＝24,882 ✅；两卷实算与 §1.4 完全一致（无拆分，无名义差额） |

* 逐本页读（卷 III）：870×3＝2,610；864×3＝2,592；864×3＝2,592；870×3＝2,610；860×3＝2,580。
* 逐本页读（卷 IV）：786×3＝2,358；794×3＝2,382；796×3＝2,388；796×3＝2,388；794×3＝2,382。

## 3 双前置门（两卷**各自独立**放行；前卷绿不等于后卷绿）

### 3.1 门 A：本卷 K2 全绿（ADR-0150；ADR-0147 条 4.1）

| 判据 | 口径 | 卷 III 现状 | 卷 IV 现状 |
| ---- | ---- | ---- | ---- |
| ① 页数守恒 | textfree 副本 `pdf_pages`＝原件；`strip=no-op` 不适用（条 3.6） | 未测 | 未测（对开件须核 393 页不变） |
| ② 页图同哈希 | 抽 ≥20 页＋全部异常页与原件一致；否则禁用回退 | 未测 | 未测 |
| ③ 词级 token 覆盖 | 卷级中位 ≥ 附表门槛 | **未标定**（附表 III／IV／V／VII／VIII 均“待 A 轨实测后补”） | **未标定**（同） |
| ④ 无文本层残留 | `witness check <registry> --textfree _sources/critical/textfree` 不报 `E_WIT_RESIDUAL_TEXT` | 未跑 | 未跑 |

* **关键阻塞**：两卷 ③ 均无门槛值；ADR-0150 条 4.7 明定未标定卷“不得判全绿”，故本 lane 两卷现均不可放行，须先由主会话完成 A 轨全量实测并补附表。
* 卷 IV 特殊：底本文字层按整页混排、页标签不可推定（K1 §2 表），A 轨抽取须按左右半栏切分后再对拍，否则覆盖率不可信。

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
| `baseline/transcription/vol3/`、`vol4/` | 写（**仅当前卷**） | 卷级台账唯一写者；两目录均不存在，开工时按卷新建 |
| `baseline/witnesses/vol3/`、`vol4/` | 写（**仅当前卷**） | `variants.tei.xml`／`variants.jsonl`／`summary.md` |
| `baseline/witnesses/textlayer-diff/vol3.jsonl`、`vol4.jsonl` | 写（**仅当前卷**） | C／D |
| `baseline/errata/shards/errata-vol03.jsonl`、`errata-vol04.jsonl` | 写（**仅当前卷**） | 号段 `E-3001`／`E-4001` 起（ADR-0148 条 2.2）；目录未建 |
| `results/001-lane-V3+4/` | 写 | 报告、批次日志、两卷各一份闭合记录 |
| `en/`、`thorndike-core/`、`errata.jsonl`、`errata.md`、两份登记、001 四件套 | **禁写** | 主会话单点 |
| `rules/`、`zh/`、`sep-core/` | **禁写** | 冻结／无人写 |

* **卷间不混写**：同一提交内不得同时出现卷 III 与卷 IV 的写域路径（ADR-0147 条 6.7）；前卷 E 装配完成、卷域移交主会话后，方开下一卷 C（条 1.4）。

## 5 汇合点与角色

* **角色：主责**（`spec.md` §1.4；ADR-0147 条 1.3）。本 lane 有**两个卷级汇合点**：卷 III 汇合点、卷 IV 汇合点，各自独立跑 B／C／D，不合并裁定。
* **顺序**：卷 III 全 5 本 B 段齐 → 卷 III C／D → 主会话装配卷 III `en/` 并接收卷域 → 卷 IV B／C／D → 装配。卷 III 未闭合前不得开卷 IV 的 C／D（B 段可按卷放行先后滚动，但同一时刻只在一卷写域内）。
* **E 装配**：由主会话按卷流水装配 `en/`（ADR-0147 条 1.5）。
* **并发约束**：同一时刻只一个卷的 C／D 写者；提交按卷域分批、只一个会话跑 `git add／commit`。

## 6 验收命令

| 判据 | 命令 | 现状 |
| ---- | ---- | ---- |
| 页覆盖 100% | `cargo run --locked --release -- check transcription`（分卷跑，不混卷） | 命令可用 |
| 每页 ≥3 轮且共识 | `cargo run --locked --release -- rounds check <当前卷 rounds 目录>` | 命令可用 |
| 差异登记 | `cargo run --locked --release -- errata check --file baseline/errata/shards/errata-vol0{3,4}.jsonl` | `--shards`／`render --merge` **未实现**（ADR-0148 条 4.1–4.2）；过渡期按 `--file` 逐卷校验 |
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
2. 并路拆分（不改其他 lane）：拆回单卷串行——同一 lane 内先闭合卷 III 再开卷 IV，已闭合卷不回炉（ADR-0147 回退条 3）。
3. 整体并行编排撤回：本卡随 `plan.md` §9 与八张 lane 卡撤销，回落 rev 7 串行卷序。
4. 回退不得动 `en/` 既成文件、A4 登记与既有勘误历史。

## 9 声明与上报

* **未读见证本声明**：本 lane B 段不读、不写 `baseline/witnesses/textlayer/**`；C／D 阶段仅只读 `pages.jsonl`（ADR-0150 条 5.1／5.2）。
* 待上报：① 卷 III／IV 词级门槛均未标定（A 轨未产出），门 A 不可判绿——**A 轨落地是本 lane 的关键前置**；② L1 试金石未跑；③ `errata check --shards`／分片目录未就位；④ 卷 IV 对开件页锚须用 `2s−18／2s−17` 公式且首叶 `missing`，A 轨抽取须按左右半栏切分后再对拍。
