# 2026-12-29 目录术语提取与中文目录翻译（001 目录任务·第四阶段）

* **状态**：`zh/SUMMARY.md` 已重写为**纯中文目录**（无英文标签）；术语／人名候选已提取归档，待术语员登记 TBX。
* **基准**：`baseline/toc.json`（sha256 `ba3124a52486beeaad1d82e931b99ed97f2a3c33ef2d70d1e845b2f7d8d2df9f`，242,227 B）。
* **证据目录**：`specs/001-critical-en-base-text/results/2026-12-29-toc-translation/`。

## 1 中文目录（`zh/SUMMARY.md`）

* 364 行；sha256 `0fc0fde78e0292d2da3fbf69ffcfdb911c84ec3b38ea9fb71ee8c4061b96f49d`，45,954 B（2026-12-29 占星义“合相”定稿后重生成）。
* 311 条链接（含首页 1 条），链接文字**零拉丁字母**（机检 `[A-Za-z]` 计 0）；相对路径与 `toc.json` 逐条一致（310 条结构链接全覆盖，`translation.tsv` 逐条列出 en→zh）。
* 体例：首行 `# Table of contents`；卷为 `## 第N卷`（八卷），卷下无链接分组行 `* \*第N卷　卷名`；编 `* \*第一编　罗马帝国` 等；章 `* [第N章 中文题](…)`；前言 `[前言]`；附录组 `* \*附录`＋`[NN. 中文题]`；索引组 `* \*索引`＋`[总索引]／[书目索引]／[手稿索引]`；卷八两条索引置卷根 `[总索引]／[手稿索引]`。
* 卷名与中译：第一卷　公元最初十三个世纪（上）／（下）、第三卷　十四与十五世纪（上）／（下）、第五卷　十六世纪（上）／（下）、第七卷　十七世纪（上）／（下）；四前置条目译作“序言／缩略语／手稿标识／作者与出版日期或简称常引书目”。

## 2 术语与人名的提取（依 `rules/03-terminology.md`）

流程按规则“先登记后使用”执行，但**模型不自批、不直接改登记册**（TD-0094）。因此本轮作两件事：

1. **复用既有 TBX**：`zh/SUMMARY.md` 中已落地 51 条术语、49 条人名（逐条见 `terms-used.tsv`，含 key／target／依据）；其中人名如柏拉图、亚里士多德、盖伦、托勒密、塞涅卡、阿普列乌斯、奥古斯丁、奥利金、托马斯·阿奎那、罗吉尔·培根、列奥纳多·达·芬奇、帕拉塞尔苏斯、开普勒、伽利略、笛卡尔、牛顿、波义耳等均直接取 TBX 主形。
2. **新候选入册**：`new-terms-candidates.tsv` 184 条（person 约 130、work 45、term 15），全部标 `pending-tbx` 并注明“待术语员按 ADR-0012／0013 补登 TBX（模型不自批）”，**未写入** `terms.tbx`／`persons.tbx`（已实测 `sep termbase add` 可用，但按规则不得由模型自批，测试写入后已从备份回滚，TBX 仍 10,030／4,935 条）。

## 3 语境分流（D4）— 已按用户 2026-12-29 裁定登记

用户 2026-12-29 就四组译名逐项裁定，已按 `sep termbase` 写库并重渲染装配册：

| 术语／人名 | 裁定 | 落库结果 |
| ---------- | ---- | -------- |
| `conjunction（占星术）` | **新增分行 → 合相** | `sep termbase add --kind terms` 成功，id `t-677248e6ce2b52b5`；原 `conjunction`→合取（逻辑）保留不动；terms 10,030→10,031 |
| `calendar（历法改革）` | **新增分行 → 历法** | `sep termbase add --kind terms` 成功，id `t-ee11c586469a5392`；原 `calendar`→历书（近代 almanac）保留不动；terms 10,031→10,032 |
| `Boethius` | **改主形为「波爱修斯」** | ① `sep termbase set --kind persons --key "Boethius, Anicius" --field target --value 波爱修斯`（原「波爱修」→「波爱修斯」）；② 全名条 `Boethius, Anicius Manlius Severinus` 与本条同指，按 rules/03 同指异名 `merge` 并入 `Boethius, Anicius`（formerId `p-5f05dfb4595e2ef3`）；③ 新判读的短名 `Boethius` 亦并入（formerId `p-5ae1172a57b5deff`），alias 留 `Boethius…／波爱修`；persons 4,935→4,934（净减 1） |
| `natural history` | **统一「自然史」** | 无库改动（TBX 原即 `natural history → 自然史`），目录与正文一致 |

校验：`termbase check --kind terms|persons --idempotent` 均 True；`render` 已重写 `zh/shu-yu-biao.md`（10,032 条）、`zh/ren-ming-biao.md`（4,934 条），`render --check` 与 `check-md` 四项全绿；`termbase relations --all` 重名组 25 组中无波爱修斯项。写前备份在 `state/termbase-backup-2026-12-29/`（`terms-before-adjudication.tbx`、`persons-before-adjudication.tbx`）。

## 4 其他需要注意的译名

* **人名异体**：`Boethius` 已按 2026-12-29 裁定改主形为“波爱修斯”（TBX 短名条新建，alias 留“波爱修”；全名条 `Boethius, Anicius Manlius Severinus` 本就含“波爱修斯”）；第 27 章“波爱修斯、伊西多尔、贝德、格列高利”与之相符。
* **书名**：拉丁书名保留原文并中译括注（候选表 work 类 45 条，如《占星术之镜》《翡翠板》《万有可忆之源》），正文首现随 `rules/04` 括注原文。
* **章号**：中文目录用“第N章”汉字序数，与英文 `NN` 一一对应（卷一 1–34、卷二 35–72、卷三 1–37、卷四 38–67、卷五 1–30、卷六 31–48、卷七 1–23、卷八 24–40）。
* **其他**：`humanism` 取“人文主义”（与 TBX 主形及第 56 章一致）；`natural history` 统一“自然史”（与 TBX 一致）。

## 5 产物

| 文件 | 内容 |
| ---- | ---- |
| `zh/SUMMARY.md` | 纯中文目录（364 行；sha256 `0fc0fde7…f49d`） |
| `translation.tsv` | 310 条 en→zh 对照（volume／kind／num／en_heading／zh_label／path） |
| `terms-used.tsv` | 目录中已落地 TBX 术语 51 条＋人名 49 条（含依据列） |
| `new-terms-candidates.tsv` | 184 条待登记候选（person／work／term） |
| `script/make_zh_summary.py`、`script/toc_terms_candidates.py` | 生成脚本（本地草稿，不入库） |

## 6 未做与待批

* **未写 TBX 的候选**：184 条候选中除 §3 已裁定的 4 组外，其余仍 `pending-tbx`，待术语员依 ADR-0012 依据档位查证后 `sep termbase add`。
* **未改 `en/SUMMARY.md`、`ru/SUMMARY.md`**（保留英文／俄文目录）；未迁移 `en/`、`zh/`、`ru/` 文件；未改规则与工具。
* **已裁定（2026-12-29）**：§3 四组（`conjunction（占星术）`、`calendar（历法改革）`、`Boethius`、`natural history`）已落库／确认，不再待裁。
* **机检**：`thorndike check summary` 现仍会因目标 `.md` 未建而报缺链；目标页生成后转绿。
