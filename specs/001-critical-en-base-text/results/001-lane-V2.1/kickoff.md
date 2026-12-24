# 001 lane 开工卡 — V2.1（卷 II 主段）

| 字段 | 值 |
| ---- | ---- |
| lane | `V2.1` |
| 版本 | 卡 rev 0（2026-12-24；随 001 rev 9，依 `spec.md` §1.4、`plan.md` §9、ADR-0147 条 1／条 2／条 4、ADR-0150 条 1.5／条 4.6） |
| 日期 | 2026-12-24 |
| 状态 | **待开**（双前置门未过：本卷 K2 未执行、L1 试金石未过） |

## 1 承接卷与副本清单

* 承接：卷 II（*A History of Magic and Experimental Science, Volume II: During the First Thirteen Centuries of Our Era*，1923 Macmillan 初版初印；印刷页 `vi + 1036`）**前 7 本**＝底本 1＋对校 6。
* 排序口径：底本置首，其余按 `baseline/alt-sources.json` 登记序。`sha256` 取登记值前 12 位；`pdf_pages` 取 `baseline/sources.json` 的 `pdf_pages` 与 `alt-sources.json` 的 `pages`，未改算。
* 文本层列取 K1 探测（`results/001-k1/2026-12-23-textlayer-probe.md` §3，与 `alt-sources.json` 登记 0 翻转）。

| 序 | `copy_id` | role | sha256（前 12） | pdf_pages | 文本层 |
| -: | ---- | ---- | ---- | ----: | ---- |
| 1 | `vol2_1923_dli` | base | `558c7dea499f` | 1054 | **no**（`libtiff/tiff2pdf`；`strip=no-op`，按 ADR-0150 条 3.2／3.6 用原件渲染） |
| 2 | `vol2_1923_bedrosian` | alt | `e550ddbc875a` | 1044 | yes（Google Books；卷 II `cross_witness` 主本） |
| 3 | `vol2_1923_bwb-c0abp563` | alt | `1d32fb7082f4` | 1052 | yes（IA PDF） |
| 4 | `vol2_1923_bwb-s0bfn076` | alt | `757e71fa009e` | 1052 | yes（IA PDF） |
| 5 | `vol2_1923_bwb-y0eby618` | alt | `af146ae97322` | 1054 | yes（IA PDF） |
| 6 | `vol2_1923_ia-historyofmagicex0002unse` | alt | `8b007d16fdb8` | 1056 | yes（IA PDF） |
| 7 | `vol2_1923_northeastern` | alt | `6da42e8482b6` | 1054 | yes（IA PDF；现代重印，2023 版权页列 Columbia UP 重印） |
| 合计 | 7 本 | base 1／alt 6 | — | **7,366** | 有字 6／无字 1 |

* 本 lane 不含卷 II 的另一半：`vol2_1923_princeton`、`vol2_1923_umich-39015019175507`、`vol2_1923_zl-41d3531f`、`vol2_1923_zl-8630a075`、`vol2_1923_zl-c28b08ae`、`vol2_1923_zl-f79b2d45`、`vol2_1929_arlima`（7 本）由 `V2.2` 承接；**1929 订正二印（默认正确文本来源，D-16）在 V2.2**，其 B 段未移交前本 lane 不得开 C／D。
* 底本 1923 初印另件：`vol2_1923_dli` 页码偏移恒定（扫描页 20＝印刷页 8、1048＝印刷页 1036），登记见 `baseline/sources.json` 卷 II `verification.notes`。

## 2 页读量与占比

| 项 | 值 |
| ---- | ---- |
| 卷级页读 | 卷 II 14,752 页图 ×3＝**44,256**（占 150,756 的 29.4%，八卷最重） |
| 本 lane 页读（§1.4 口径） | **22,128**（14.7%） |
| 本 lane 实算 | 7,366 页 ×3＝22,098（14.65%）；与均分口径差 30 页读，因 7 本页数不全等 |
| 副段 `V2.2` 实算 | 7,386 页 ×3＝22,158（14.70%）；两段合计 44,256 ✅ |

* 分母口径：B 组最小工作量 150,756 页读＝页当量 50,252×3（`plan.md` §9 第 2 条）；卷 IV 对开按印页当量折算，与卷 II 无关。

## 3 双前置门（两门全绿方得开工；缺一即不得渲染、不得标 `ok`）

### 3.1 门 A：本卷 K2 全绿（ADR-0150；ADR-0147 条 4.1）

| 判据 | 口径 | 本卷现状 |
| ---- | ---- | ---- |
| ① 页数守恒 | textfree 副本 `pdf_pages`＝原件；`strip=no-op` 副本不适用（条 3.6） | 未测（K2 未执行） |
| ② 页图同哈希 | 每副本抽 ≥20 页＋全部异常页，原件与 textfree 渲染 SHA-256 一致；不一致即禁用并回退原件 | 未测 |
| ③ 词级 token 覆盖 | 卷级值＝页级 token 覆盖率中位数，须 ≥ 附表门槛；`B→A` 词级覆盖率按条 4.4 L5 口径 | 门槛**已标定：卷 II 0.95**（标定本 `vol2_1923_bedrosian` 中位 0.9899，≥0.95 页 99.14%）；实测未跑 |
| ④ 无文本层残留 | `thorndike witness check <registry> --textfree _sources/critical/textfree` 不报 `E_WIT_RESIDUAL_TEXT` | 命令已实现并通过 K1 验收（2026-12-23），未对本卷跑 |

* 本卷见证来源：底本无文本层 → `cross_witness` 对校**多本交叉**（≥2 本、producer 族不同；主本建议 `vol2_1923_bedrosian`〈Google Books〉，校本由 K2 按覆盖率与 producer 族择定），registry 记 `cross_witness`（条 1.5／2.5）。
* 放行凭据由**主会话**在 K2 全绿后交付（`results/001-k2/` 逐副本报告＋registry `calibrated`）；跨卷替跑不算。

### 3.2 门 B：L1 内容形态（D-19；`spec.md` §2.3 第 8–14 条、`content-forms.md` §1–9）

| 判据 | 现状 |
| ---- | ---- |
| 契约与 Schema | `contracts/content-forms.md`、`content.schema.json`、`characters.schema.json`、`assets-manifest.schema.json` 已落；`thorndike content check` 已实现 |
| ≥4 页试金石（T1／T3 表、图版／折页、公式／化学式、符号密集页；每页 ≥3 轮；不存在类别记 `not_applicable`） | 写卡时（02:44）无此目录；02:57 后落 `specs/001-critical-en-base-text/results/l1-trial/`（仅 `README.md`＋合成夹具 `fixture-root/`＋`2026-12-24-l1-tooling.txt`，真实页试金石与 ≥3 轮未交），L1 仍标“待执行” → **未过** |

**结论**：门 A 未测、门 B 未过 → 本 lane **不得开工**；本卡本身不构成放行凭据。

## 4 写域

| 路径 | 权限 | 说明 |
| ---- | ---- | ---- |
| `_sources/critical/ocr/<copy_id>/`（本 lane 7 个副本） | 写 | `spec.md` §1.4 简写 `_sources/critical/<copy_id>/`；实际布局按 ADR-0147 条 2.3 取 `ocr/<copy_id>/` |
| `_sources/critical/textfree/**` | 只读 | 唯一渲染源（ADR-0150 条 3.1）；只写者为主会话（K2） |
| `baseline/witnesses/textlayer/**` | **禁读禁写** | B 组硬隔离（ADR-0150 条 5.1）；C／D 阶段转为只读 `pages.jsonl` |
| `baseline/transcription/vol2/` | 写 | 卷级台账唯一写者＝本 lane；目前目录不存在，开工时新建 |
| `baseline/witnesses/vol2/` | 写 | `variants.tei.xml`／`variants.jsonl`／`summary.md`（C／D） |
| `baseline/witnesses/textlayer-diff/vol2.jsonl` | 写 | 仅 C／D（ADR-0150 条 5.2） |
| `baseline/errata/shards/errata-vol02.jsonl` | 写 | 本卷分片，号段 `E-2001` 起（ADR-0148 条 2.2）；目录尚未建立 |
| `results/001-lane-V2.1/` | 写 | 本 lane 报告、批次日志、门禁输出 |
| `en/`、`thorndike-core/`、`Cargo.lock` | **禁写** | `en/` 由主会话 E 装配；工具缺陷只上报 |
| `baseline/errata/errata.jsonl`、`errata.md` | **禁写** | merge 产物（ADR-0148 条 3.1） |
| `baseline/sources.json`、`baseline/alt-sources.json`、`specs/README.md`、001 四件套 | **禁写** | 主会话单点；冻结窗口（ADR-0147 条 5.2） |
| `rules/`、`zh/`、`sep-core/`、`C:\Users\ykla\Documents\SEP-CN` | **禁写** | 全窗口冻结／无人写 |

## 5 汇合点与角色

* **角色：主责**（`spec.md` §1.4；ADR-0147 条 1.3）。卷 II 的 C／D／E 汇合点**唯一**落在本 lane。
* **前置移交**：`V2.2` 完成其 7 本 B 段后移交；本 lane 须待**卷 II 全 14 本 B 段齐**方可开 C（不得以本段 7 本先开）。
* **E 装配**：不在本 lane；由主会话按卷流水装配 `en/`（ADR-0147 条 1.5）。
* **并发约束**：同一时刻卷 II 的 C／D 只有一个写者（本 lane）；提交按卷域分批、同一时刻只一个会话跑 `git add／commit`（条 3.1）。

## 6 验收命令

| 判据 | 命令 | 现状 |
| ---- | ---- | ---- |
| 页覆盖 100% | `cargo run --locked --release -- check transcription` | 命令可用 |
| 每页 ≥3 轮且共识 | `cargo run --locked --release -- rounds check <本卷 rounds 目录>` | 命令可用（K1 前 B0 已交付） |
| 差异登记 | `cargo run --locked --release -- errata check --file baseline/errata/shards/errata-vol02.jsonl` | `--shards`／`render --merge` **未实现**（ADR-0148 条 4.1–4.2）；分片目录未建；过渡期按 `--file` 单分片校验 |
| 页级台账 | `cargo run --locked --release -- check pages` | 命令可用 |
| 越界检查 | `git status --porcelain` | 须只现本卷域；`en/`、`thorndike-core/`、登记面、`rules/` 零改动 |
| （门 A 凭据） | `cargo run --locked --release -- witness check <registry> --textfree _sources/critical/textfree` | 由主会话跑并交付，不属本 lane 自验 |

## 7 基准钉

| 项 | 值（写卡时实测，2026-12-24；只读命令 `git rev-parse`） |
| ---- | ---- |
| `HEAD` | `65e5fa4`（`65e5fa4d7760ceae268592769479616d962c245f`，2026-12-24 01:41:36 +0800） |
| `rules/00-book-project.md` SHA-256 | `ba5b168df33967fab84b2ccba89037423261472fbaec8cace85e0058272cb923` |
| `rules/layout.json` SHA-256 | `b39ab0cc3f55815e8e6294d66b48773bbfaba2008b0d5c81b99aa9f395bef6f3` |
| 附钉（只读参考）`baseline/sources.json` | `8572f24bab33343dcf8e2a6ecacd13ee634a1732891d228df60834c60c57c043` |
| 附钉（只读参考）`baseline/alt-sources.json` | `b0223203df4c2dd20878bcbb8b554dbc60e49bd1f29fc55a8992d68524b47ad1` |

* 冻结窗口内 `rules/`、两份登记与 lint 配置只读；变更须 ADR 并广播全部 lane（ADR-0147 条 5.2）。正式开批前须按 `rules/00-book-project.md` §9.4 重钉。

## 8 回退

1. **本 lane 批次作废**：撤本批未合并产物，删本 lane 名下 7 个副本的 `_sources/critical/ocr/<copy_id>/` 与 `results/001-lane-V2.1/` 临时物；本卷分片只回退本 lane 追加的行（不得重写他人行，ADR-0148 条 1.4）。
2. 卷级台账（`baseline/transcription/vol2/`、`baseline/witnesses/vol2/`）由主责 lane 持有：若作废涉已入台账部分，按 `plan.md` §3 阶段 2／3 回退规则整卷重做并记归因（`rules/08-intent-first.md` §12）。
3. 回退不得动 `en/` 既成文件、A4 登记与既有勘误历史；已闭合卷不回炉（ADR-0147 回退条 1）。
4. 若并行编排整体撤回，本卡随 `plan.md` §9 与八张 lane 卡一并撤销，回落 rev 7 串行顺序。

## 9 声明与上报

* **未读见证本声明**（ADR-0150 条 5.1／ADR-0147 条 6.3）：本 lane B 段不读、不写 `baseline/witnesses/textlayer/**`；C／D 阶段仅只读 `pages.jsonl`。
* 待上报（不阻塞本卡成立，阻塞开工）：
  1. 卷 II 门槛已标定但 A 轨实测未跑，③ 项目前无法判绿；
  2. L1 试金石未跑（真实页试金石未交；`specs/001-critical-en-base-text/results/l1-trial/` 现仅 `README.md`＋合成夹具 `fixture-root/`＋工具日志）；
  3. `errata check --shards`、`errata render --merge` 与 `baseline/errata/shards/` 均未就位（ADR-0148 条 4.1–4.2、条 5.1）。
