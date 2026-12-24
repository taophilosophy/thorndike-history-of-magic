# 001 lane 开工卡 — V7（卷 VII）

| 字段 | 值 |
| ---- | ---- |
| lane | `V7` |
| 版本 | 卡 rev 0（2026-12-24；随 001 rev 9，依 `spec.md` §1.4、`plan.md` §9、ADR-0147 条 1／条 4.1、ADR-0150 条 4.6–4.7） |
| 日期 | 2026-12-24 |
| 状态 | **待开**（双前置门未过；且本卷 K2 词级门槛**未标定**，门 A 目前不可判绿） |

## 1 承接卷与副本清单

* 承接：卷 VII（*A History of Magic and Experimental Science, Volume VII: The Seventeenth Century*，1958 Columbia University Press 初版初印；印刷页 `x + 695`）**全卷 7 本**＝底本 1＋对校 6。
* 排序口径：底本置首，其余按 `baseline/alt-sources.json` 登记序。`sha256` 取登记值前 12 位；`pdf_pages` 取登记值。

| 序 | `copy_id` | role | sha256（前 12） | pdf_pages | 文本层 |
| -: | ---- | ---- | ---- | ----: | ---- |
| 1 | `vol7_1958_osu` | base | `5c7066f24dfd` | 720 | yes（PDFKit；页覆盖 87.2%，缺字 92 页；索引区隔页缺字） |
| 2 | `vol7_1958_ignca38124` | alt | `94b7a4f60020` | 714 | **no**（Acrobat 9 ImgConv；原 2026-12-16 底本，725px 低清） |
| 3 | `vol7_1958_zl-31471eed` | alt | `31471eed39ac` | 720 | yes（LuraDocument 2.68；抽样 88%；索引核对建议本） |
| 4 | `vol7_1958_zl-4839cbdb` | alt | `4839cbdb859f` | 720 | yes（IA PDF；印次待核，非初印） |
| 5 | `vol7_1958_zl-59e7c4ca` | alt | `59e7c4ca4386` | 720 | yes（IA PDF；现代重印） |
| 6 | `vol7_1958_zl-74cf406c` | alt | `74cf406c9d36` | 720 | yes（IA PDF；现代重印） |
| 7 | `vol7_1958_zl-b6d05d67` | alt | `b6d05d67e3db` | 720 | yes（IA PDF；印次待核，非初印） |
| 合计 | 7 本 | base 1／alt 6 | — | **5,034** | 有字 6／无字 1 |

* 本卷无副责 lane；7 本全在本 lane，卷级 C／D／E 汇合点唯一。
* 底本 `vol7_1958_osu` 有文本层但覆盖率 87.2%；K1 另示 `page_label_start=16` 仅 2/8 页一致，经 alts 双重旁证后才采用，置信度低于其余四本（`results/001-k1/2026-12-23-textlayer-probe.md` §2 第 4 条）——页标签换算须以实测复核，不得直接照抄。

## 2 页读量与占比

| 项 | 值 |
| ---- | ---- |
| 卷级页读 | 5,034 页图 ×3＝**15,102**（占 150,756 的 10.0%） |
| 本 lane 页读 | **15,102**（10.0%；单卷整包，实算与 §1.4 一致） |

## 3 双前置门（两门全绿方得开工）

### 3.1 门 A：本卷 K2 全绿（ADR-0150；ADR-0147 条 4.1）

| 判据 | 口径 | 本卷现状 |
| ---- | ---- | ---- |
| ① 页数守恒 | textfree 副本 `pdf_pages`＝原件；`vol7_1958_ignca38124` 无文本层 → `strip=no-op`（条 3.6） | 未测 |
| ② 页图同哈希 | 抽 ≥20 页＋全部异常页与原件一致；否则禁用回退原件 | 未测 |
| ③ 词级 token 覆盖 | 卷级中位 ≥ 附表门槛 | **未标定**：ADR-0150 条 4.6 附表 III／IV／V／VII／VIII 行为“待 A 轨实测后补”；条 4.7 明定未标定卷**不得判全绿** |
| ④ 无文本层残留 | `witness check <registry> --textfree _sources/critical/textfree` 不报 `E_WIT_RESIDUAL_TEXT` | 命令已实现（K1 验收 2026-12-23）；本卷未跑 |

* **关键阻塞**：③ 无门槛值即无判据，本卷 lane 事实上无法放行；须先由主会话完成 A 轨全量实测、把卷 VII 门槛补入附表并记复核日期（条 4.7），方有放行可能。B 轨已示本卷文本层可用（底本 87.2%），标定风险主要在索引区隔页缺字。

### 3.2 门 B：L1 内容形态（D-19）

| 判据 | 现状 |
| ---- | ---- |
| 契约／Schema／`content check` | 已落（`contracts/content-forms.md`＋三份 Schema；CLI 已实现） |
| ≥4 页试金石 | 写卡时（02:44）无此目录；02:57 后落 `specs/001-critical-en-base-text/results/l1-trial/`（仅 README＋合成夹具＋工具日志，真实页试金石未交），L1 仍标“待执行” → **未过** |

**结论**：门 A ③ 无门槛、门 B 未过 → 不得开工；本卡不构成放行凭据。

## 4 写域

| 路径 | 权限 | 说明 |
| ---- | ---- | ---- |
| `_sources/critical/ocr/<copy_id>/`（本 lane 7 个副本） | 写 | ADR-0147 条 2.3 实路径 |
| `_sources/critical/textfree/**` | 只读 | 唯一渲染源（ADR-0150 条 3.1） |
| `baseline/witnesses/textlayer/**` | **禁读禁写** | B 组硬隔离（条 5.1） |
| `baseline/transcription/vol7/` | 写 | 卷级台账唯一写者；目录不存在，开工时新建 |
| `baseline/witnesses/vol7/` | 写 | `variants.tei.xml`／`variants.jsonl`／`summary.md`（C／D） |
| `baseline/witnesses/textlayer-diff/vol7.jsonl` | 写 | 仅 C／D |
| `baseline/errata/shards/errata-vol07.jsonl` | 写 | 号段 `E-7001` 起（ADR-0148 条 2.2）；目录未建 |
| `results/001-lane-V7/` | 写 | 报告、批次日志、门禁输出 |
| `en/`、`thorndike-core/`、`errata.jsonl`、`errata.md`、两份登记、001 四件套 | **禁写** | 主会话单点 |
| `rules/`、`zh/`、`sep-core/` | **禁写** | 冻结／无人写 |

## 5 汇合点与角色

* **角色：主责**（`spec.md` §1.4；ADR-0147 条 1.3）。卷 VII 的 C／D／E 汇合点唯一落在本 lane，无副责移交。
* **开 C 条件**：本卷 7 本 B 段全齐；且门 A ③ 已标定、门 B 已过。
* **E 装配**：由主会话按卷流水装配 `en/`（ADR-0147 条 1.5）。
* **并发约束**：卷 VII 的 C／D 同一时刻只有一个写者；提交按卷域分批。

## 6 验收命令

| 判据 | 命令 | 现状 |
| ---- | ---- | ---- |
| 页覆盖 100% | `cargo run --locked --release -- check transcription` | 命令可用 |
| 每页 ≥3 轮且共识 | `cargo run --locked --release -- rounds check <本卷 rounds 目录>` | 命令可用 |
| 差异登记 | `cargo run --locked --release -- errata check --file baseline/errata/shards/errata-vol07.jsonl` | `--shards`／`render --merge` **未实现**（ADR-0148 条 4.1–4.2）；过渡期按 `--file` |
| 页级台账 | `cargo run --locked --release -- check pages` | 命令可用 |
| 越界检查 | `git status --porcelain` | 须只现本卷域；`en/`、`thorndike-core/`、登记面零改动 |
| （门 A 凭据） | `cargo run --locked --release -- witness check <registry> --textfree _sources/critical/textfree` | 主会话跑并交付，不属本 lane 自验 |

## 7 基准钉

| 项 | 值（写卡时实测，2026-12-24；只读命令 `git rev-parse`） |
| ---- | ---- |
| `HEAD` | `65e5fa4`（`65e5fa4d7760ceae268592769479616d962c245f`，2026-12-24 01:41:36 +0800） |
| `rules/00-book-project.md` SHA-256 | `ba5b168df33967fab84b2ccba89037423261472fbaec8cace85e0058272cb923` |
| `rules/layout.json` SHA-256 | `b39ab0cc3f55815e8e6294d66b48773bbfaba2008b0d5c81b99aa9f395bef6f3` |
| 附钉（只读参考）`baseline/sources.json` | `8572f24bab33343dcf8e2a6ecacd13ee634a1732891d228df60834c60c57c043` |
| 附钉（只读参考）`baseline/alt-sources.json` | `b0223203df4c2dd20878bcbb8b554dbc60e49bd1f29fc55a8992d68524b47ad1` |

* 冻结窗口内规则面与登记面只读（ADR-0147 条 5.2）；开批前按 `rules/00-book-project.md` §9.4 重钉。

## 8 回退

1. 作废本 lane 批次：删本卷 7 副本 `_sources/critical/ocr/<copy_id>/` 与 `results/001-lane-V7/` 临时物；`baseline/transcription/vol7/` 只撤本 lane 追加行。
2. 序列与分片按 `plan.md` §3 阶段 3／4 回退。
3. 整体并行编排撤回：本卡随 `plan.md` §9 与八张 lane 卡撤销，卷 VII 回落单会话串行（原顺序 VI→I→II→IV→V→III→VII→VIII）。

## 9 声明与上报

* **未读见证本声明**：本 lane B 段不读、不写 `baseline/witnesses/textlayer/**`（ADR-0150 条 5.1）。
* 待上报：① **卷 VII 词级门槛未标定**，门 A 不可判绿，须先补 A 轨实测并补附表；② L1 试金石未跑；③ `errata check --shards`／分片目录未就位；④ 底本页标签起点置信度偏低，须实测复核后再用于页码换算。
