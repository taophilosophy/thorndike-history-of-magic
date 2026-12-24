# 001 lane 开工卡 — V6（卷 VI）

| 字段 | 值 |
| ---- | ---- |
| lane | `V6` |
| 版本 | 卡 rev 0（2026-12-24；随 001 rev 9，依 `spec.md` §1.4、`plan.md` §9、ADR-0147 条 1／条 4、ADR-0150 条 1.5／条 4.6） |
| 日期 | 2026-12-24 |
| 状态 | **待开**（双前置门未过：本卷 K2 未执行、L1 试金石未过） |

## 1 承接卷与副本清单

* 承接：卷 VI（*A History of Magic and Experimental Science, Volume VI: The Sixteenth Century*，1941 Columbia University Press 初版初印；印刷页 `xviii + 766`）**全卷 7 本**＝底本 1＋对校 6。
* 排序口径：底本置首，其余按 `baseline/alt-sources.json` 登记序。`sha256` 取登记值前 12 位；`pdf_pages` 取登记值。

| 序 | `copy_id` | role | sha256（前 12） | pdf_pages | 文本层 |
| -: | ---- | ---- | ---- | ----: | ---- |
| 1 | `vol6_arlima` | base | `eee87ee90fb0` | 796 | **no**（`macOS Quartz`；600 dpi 纯图像，`strip=no-op`，按 ADR-0150 条 3.2／3.6 用原件渲染） |
| 2 | `vol6_1941_ignca38123` | alt | `d700145a3d7b` | 788 | **no**（Acrobat 9 ImgConv；非初印） |
| 3 | `vol6_1941_osu-32435027039791` | alt | `961a14ed4d00` | 796 | yes（PDFKit；页覆盖 72.5%，缺字 219 页；可作交叉校本） |
| 4 | `vol6_1941_zl-3b0ba1ff` | alt | `3b0ba1fff5ed` | 798 | yes（IA PDF；抽样 92%；**卷 VI 见证主本**，门槛 0.99） |
| 5 | `vol6_1941_zl-effb2b4e` | alt | `effb2b4e7fc6` | 792 | yes（IA PDF；现代重印） |
| 6 | `vol6_1941_zl-f53c1ccb` | alt | `f53c1ccb3c83` | 790 | yes（IA PDF；现代重印 2021 派生） |
| 7 | `vol6_1941_zl-fda0694d` | alt | `fda0694da2e3` | 794 | yes（IA PDF；1966 第四印） |
| 合计 | 7 本 | base 1／alt 6 | — | **5,554** | 有字 5／无字 2 |

* 本卷无副责 lane；7 本全在本 lane，卷级 C／D／E 汇合点唯一。
* 底本无文本层、`vol6_1941_ignca38123` 亦无：两者不产见证本，卷 VI 见证取对校**多本交叉**（`cross_witness` 主本建议 `vol6_1941_zl-3b0ba1ff`〈IA〉，校本取 `vol6_1941_osu-32435027039791`〈PDFKit〉——producer 族不同、页覆盖 72.5% ≥0.70 下限；最终择定由 K2 记 registry）。

## 2 页读量与占比

| 项 | 值 |
| ---- | ---- |
| 卷级页读 | 5,554 页图 ×3＝**16,662**（占 150,756 的 11.1%） |
| 本 lane 页读 | **16,662**（11.1%；单卷整包，实算与 §1.4 一致） |
| 副本均值 | 7 本页数 788–798，页读 2,364–2,394，均衡 |

## 3 双前置门（两门全绿方得开工）

### 3.1 门 A：本卷 K2 全绿（ADR-0150；ADR-0147 条 4.1）

| 判据 | 口径 | 本卷现状 |
| ---- | ---- | ---- |
| ① 页数守恒 | textfree 副本 `pdf_pages`＝原件；两本 `strip=no-op` 不适用（条 3.6） | 未测 |
| ② 页图同哈希 | 抽 ≥20 页＋全部异常页与原件一致；否则禁用回退原件 | 未测 |
| ③ 词级 token 覆盖 | 卷级中位 ≥ **卷 VI 门槛 0.99**（标定本 `vol6_1941_zl-3b0ba1ff`：中位 1.0000，≥0.99 页 97.24%） | 门槛已标定；实测未跑（裕度仅 0.0100，见下） |
| ④ 无文本层残留 | `witness check <registry> --textfree _sources/critical/textfree` 不报 `E_WIT_RESIDUAL_TEXT` | 命令已实现（K1 验收 2026-12-23）；本卷未跑 |

* **裕度风险**：VI 门槛 0.99 与标定中位 1.0000 之差为 0.0100；ADR-0150 影响面已记“代理值波动约 0.01 即可能翻红”，A 轨实测须优先复核本卷（与卷 I 对校同列）。
* 判据只要求主见证本达标；其余 4 本有字对校逐本记录覆盖率，不作放行判据。

### 3.2 门 B：L1 内容形态（D-19）

| 判据 | 现状 |
| ---- | ---- |
| 契约／Schema／`content check` | 已落（`contracts/content-forms.md`＋三份 Schema；CLI 已实现） |
| ≥4 页试金石 | 写卡时（02:44）无此目录；02:57 后落 `specs/001-critical-en-base-text/results/l1-trial/`（仅 README＋合成夹具＋工具日志，真实页试金石未交），L1 仍标“待执行” → **未过** |

**结论**：门 A 未测、门 B 未过 → 不得开工；本卡不构成放行凭据。

## 4 写域

| 路径 | 权限 | 说明 |
| ---- | ---- | ---- |
| `_sources/critical/ocr/<copy_id>/`（本 lane 7 个副本） | 写 | ADR-0147 条 2.3 实路径；`vol6_arlima` 与 `vol6_1941_ignca38123` 的 `strip=no-op` 不影响其转写目录 |
| `_sources/critical/textfree/**` | 只读 | 唯一渲染源（ADR-0150 条 3.1） |
| `baseline/witnesses/textlayer/**` | **禁读禁写** | B 组硬隔离（条 5.1） |
| `baseline/transcription/vol6/` | 写（**追加，不覆盖**） | 现 `pages.jsonl`／`layout.jsonl` 各 12 行（H2 2026-12-22 由 `_sources/critical/ocr/vol6_arlima/` 迁入）；旧 12 页为单轮旧流程，**不追认 rev 5 合规** |
| `baseline/witnesses/vol6/` | 写 | `variants.tei.xml`／`variants.jsonl`／`summary.md`（C／D） |
| `baseline/witnesses/textlayer-diff/vol6.jsonl` | 写 | 仅 C／D |
| `baseline/errata/shards/errata-vol06.jsonl` | 写 | 号段 `E-6001` 起（ADR-0148 条 2.2）；目录未建 |
| `results/001-lane-V6/` | 写 | 报告、批次日志、门禁输出 |
| `en/`、`thorndike-core/`、`errata.jsonl`、`errata.md`、两份登记、001 四件套 | **禁写** | 主会话单点；`en/Volume_VI.../00_Front_Matter.md` 的 `scan.1–6`／`p.i–vi` 页锚由主会话维持 |
| `rules/`、`zh/`、`sep-core/` | **禁写** | 冻结／无人写 |

* **旧 12 页（扫描页 1–12）重做**：按 2026-12-23 裁定（提案 §0 第 2 项、§7 第 2 条）排入本 lane，须补版式结构分析＋≥3 轮＋ALTO＋内容形态登记；产物**追加**入 `baseline/transcription/vol6/`，不改写 H2 迁移报告，不把旧单轮文本追认为合规。

## 5 汇合点与角色

* **角色：主责**（`spec.md` §1.4；ADR-0147 条 1.3）。卷 VI 的 C／D／E 汇合点唯一落在本 lane，无副责移交。
* **开 C 条件**：本卷 7 本 B 段全齐（无副段，故即本 lane 自证齐备）。
* **E 装配**：由主会话按卷流水装配 `en/`（ADR-0147 条 1.5）。
* **并发约束**：卷 VI 的 C／D 同一时刻只有一个写者；提交按卷域分批、只一个会话跑 `git add／commit`。

## 6 验收命令

| 判据 | 命令 | 现状 |
| ---- | ---- | ---- |
| 页覆盖 100% | `cargo run --locked --release -- check transcription` | 命令可用（须含 H2 既有 12 行的口径说明） |
| 每页 ≥3 轮且共识 | `cargo run --locked --release -- rounds check <本卷 rounds 目录>` | 命令可用 |
| 差异登记 | `cargo run --locked --release -- errata check --file baseline/errata/shards/errata-vol06.jsonl` | `--shards`／`render --merge` **未实现**（ADR-0148 条 4.1–4.2）；过渡期按 `--file` |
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

1. 作废本 lane 批次：删本卷 7 副本 `_sources/critical/ocr/<copy_id>/` 与 `results/001-lane-V6/` 临时物；`baseline/transcription/vol6/` 只撤本 lane 追加行，H2 既有 12 行不得删改。
2. 序列（`baseline/witnesses/vol6/`）与分片（`errata-vol06.jsonl`）按 `plan.md` §3 阶段 3／4 回退；已入 `en/` 的该页按记录回退重装配，不抹除历史。
3. 整体并行编排撤回：本卡随 `plan.md` §9 与八张 lane 卡撤销，卷 VI 回落单会话串行（卷 VI 原为阶段 2 首选卷，顺序不受影响）。

## 9 声明与上报

* **未读见证本声明**：本 lane B 段不读、不写 `baseline/witnesses/textlayer/**`；C／D 阶段仅只读 `pages.jsonl`（ADR-0150 条 5.1／5.2）。
* 待上报：① 卷 VI 门槛裕度仅 0.0100，A 轨实测须优先复核；② L1 试金石未跑；③ `errata check --shards`／分片目录未就位；④ 底本 `vol6_arlima` 无文本层且为 macOS Quartz 重包，若 K2 判定 `strip=no-op` 须在 registry 与批次日志双记。
