# 001 PDF 候选检索清单（2026-12-18）

* 性质：只读联网检索结果；按用户 2026-12-18 裁定“先出候选清单再批准”，**未下载、未借阅、未登记、未改动**任何 PDF 或 `baseline/` 文件。
* 检索范围：Internet Archive（`advancedsearch` 题名检索，2026-12-18 返回 38 条相关记录，逐条取 `metadata` 核对页数／ppi／借阅限制）、既有 `_sources/acquisition-2026-12-16/` 报告、HathiTrust 目录记录、Biodiversity Heritage Library、Google Books。
* 现行基数：`specs/001-critical-en-base-text/results/copy-registry.json` 登记的 43 本（8 底本＋35 对校本）；本清单只列**不在现行 43 本中的额外候选**或**同源高清升级候选**。A4 登记不重做、不覆盖。
* 口径说明：`imagecount` 为 IA 图像页数；`ppi` 为 IA 元数据著录值，非逐页实测；`公开` 表示存在公开 PDF 文件，`受限` 表示 `printdisabled/inlibrary` 借阅限制。IA 即 Internet Archive（互联网档案馆），条目链接为 `https://archive.org/details/<identifier>`；HathiTrust 链接见 §3。

## 1 可直接获取的额外候选（公开 PDF）

| 卷 | IA identifier | 年份 | 图像页数 | ppi | 与现行 43 本关系 | 建议 |
| -- | ------------- | ---- | -------: | --: | ---------------- | ---- |
| I | `bwb_C0-ABP-560` | 1923 | 890 | 360 | 未登记；题名无卷号，据 890 图页暂归卷 I | 初版初印候选，优先核版权页 |
| I | `bwb_S0-AUL-284_1` | 1923 | 890 | 360 | 未登记 | 初版初印候选 |
| I | `historyofmagicex0001lynn` | 1923 | 888 | 360 | 未登记 | 初版初印候选 |
| I | `historyofmagicex0001lynn_j4x1` | 1923 | 890 | 360 | 未登记 | 初版初印候选 |
| I | `historyofmagicex0000thor_f2h5` | 1923 | 890 | 360 | 未登记；多伦多大学藏本 | 初版初印候选 |
| I | `in.ernet.dli.2015.279370` | 1923 | 未著录 | 600（元数据） | 未登记；DLI | 初版初印候选，须下载后核页数 |
| I | `in.ernet.dli.2015.42956` | 1923 | 未著录 | 600（元数据） | 未登记；DLI | 初版初印候选，须下载后核页数 |
| II | `bwb_C0-ABP-563_2` | 1923 | 1054 | 360 | 未登记 | 初版初印候选 |
| II | `bwb_S0-AUL-281_2` | 1923 | 1058 | 360 | 未登记 | 初版初印候选 |
| II | `bwb_S0-BFN-076` | 1923 | 1054 | 360 | 未登记 | 初版初印候选 |
| II | `bwb_Y0-EBY-618_2` | 1923 | 1056 | 360 | 未登记 | 初版初印候选 |
| II | `historyofmagicex0000thor_j5j1` | 1923 | 1056 | 360 | 未登记；多伦多大学藏本 | 初版初印候选 |
| II | `historyofmagicex0002unse` | 1923 | 1058 | 300 | 未登记 | 初版初印候选 |
| II | `in.ernet.dli.2015.201717` | 1923 | 未著录 | 600（元数据） | 未登记；DLI | 初版初印候选，须下载后核页数 |
| II | `in.ernet.dli.2015.42958` | 1923 | 未著录 | 600（元数据） | 未登记；DLI | 初版初印候选，须下载后核页数 |

## 2 受限借阅候选（360 ppi 高清升级或补充见证）

以下条目为 `internetarchivebooks/printdisabled/inlibrary` 借阅本，不能以直链下载；须用户登录 IA 账号借阅或另行取得授权图像。标注“升级”者，现行 43 本已有同源低分辨率／派生本；标注“新印次”者，可补版本见证。

| 卷 | IA identifier | 年份／印次线索 | 图像页数 | ppi | 关系与建议 |
| -- | ------------- | -------------- | -------: | --: | ---------- |
| II | `historyofmagicex0002lynn` | 1943（第三印） | 1058 | 360 | 新印次见证；非初版初印 |
| III | `bwb_S0-AUL-285_3` | 1934 | 866 | 360 | 初版初印高清升级（现行卷 III 底本低清） |
| III | `historyofmagicex0003thor` | 1934 | 866 | 360 | 初版初印高清升级（现行 alt 同源派生本） |
| IV | `historyofmagicex0004lynn` | 1934 | 798 | 360 | 初版初印高清升级（现行 alt 同源派生本） |
| IV | `bwb_S0-AUL-282_3` | 1934 | 798 | 360 | 卷 III–IV 合卷借阅本；初版初印候选 |
| IV | `historyofmagicexiiiiunse` | 1934 | 798 | 360 | 卷 III–IV 合卷借阅本；初版初印候选 |
| V | `historyofmagicex0005lynn` | 1941 | 730 | 360 | 初版初印高清升级 |
| V | `bwb_S0-AUL-283_5` | 1941 | 730 | 360 | 卷 V–VI 合卷借阅本；初版初印候选 |
| V | `bwb_S0-BFN-077` | 1951 | 730 | 360 | 新印次见证；非初版初印 |
| VI | `bwb_S0-AUL-286_6` | 1941 | 794 | 360 | 初版初印；现行卷 VI 底本 600 dpi 已较优，低优先 |
| VI | `bwb_S0-BFN-087` | 1951 | 794 | 360 | 新印次见证；非初版初印 |
| VII | `bwb_S0-AUL-280_7` | 1958 | 722 | 360 | 初版初印高清升级（现行卷 VII 低清） |
| VII | `historyofmagicex0007lynn` | 1964（第二印） | 722 | 360 | 新印次见证；非初版初印 |
| VII | `historyofmagicex0000lynn` | 1958 | 722 | 360 | 初版初印高清升级（既有 2026-12-16 报告记录） |
| VIII | `bwb_S0-AUL-287_8` | 1958 | 826 | 360 | 初版初印高清升级（现行卷 VIII 低清） |
| VIII | `historyofmagicex0008lynn` | 1958 | 826 | 360 | 初版初印高清升级（既有 2026-12-16 报告记录） |

## 3 HathiTrust 与其它来源

| 来源 | 记录号／标识 | 链接 | 目录显示 | 可得性 | 备注 |
| ---- | ------------ | ---- | -------- | ------ | ---- |
| HathiTrust | `001984843` | <https://catalog.hathitrust.org/Record/001984843> | v.1（4 个馆藏）、v.2（3 个）、v.6 Full view；v.3–5 Limited | 仅美国 IP；Google 数字化件通常逐页 | 目录快照，须现场复核 |
| HathiTrust | `001984851` | <https://catalog.hathitrust.org/Record/001984851> | 快照显示 v.3、v.5、v.6、v.7、v.8 Full view | 同上 | 目录快照，须现场复核 |
| HathiTrust | `1984851` | <https://catalog.hathitrust.org/Record/1984851> | 快照显示 v.1、v.3、v.5、v.7、v.8 Full view | 同上 | 目录快照，须现场复核 |
| HathiTrust | `101735537` | <https://catalog.hathitrust.org/Record/101735537> | v.1、v.2 Full view（1941 年版记录） | 同上 | 与初版初印关系待核 |
| HathiTrust | `001984869` | <https://catalog.hathitrust.org/Record/001984869> | 全部 Limited（仅检索） | 不可全文 | 无新增全文价值 |
| BHL | item `80263`；DOI `10.5962/bhl.title.35115` | <https://www.biodiversitylibrary.org/item/80263> | v.1、v.2（Northeastern 藏本） | 可下载，但即现行 `historyofmagicex00thor`／`historyofmagicex02thor` 同源 | 不重复登记 |
| Google Books | 卷 I `sOmZlBOa91wC`；卷 VI `cjtFzQEACAAJ`；卷 VII `0NSR2lWupUAC`；卷 VIII `lFcLAQAAIAAJ` | <https://books.google.com/books?id=sOmZlBOa91wC> 等 | 无预览或仅片段 | 不能作为转写底本 | 仅书目参考 |

## 4 结论与 A7 待批事项

1. 现行 43 本中，卷 I–II 已有多份 1923 初版初印扫描；卷 III–VIII 的初版初印见证存在但部分分辨率低（尤其 III、VII、VIII）。
2. 按 ADR-0130，八卷文字基准统一为初版初印；最优先事项是取得卷 III、VII、VIII 的 360 ppi 初版初印高清图像（受限借阅或 HathiTrust Full view），以及从公开候选中选取卷 I–II 最清晰、完整、无缺页的初版初印本。
3. 不建议无差别登记同版同印次的全部重复扫描：按 R-06，凡登记副本即须全量转写与逐段比较，重复低质量扫描只会增加噪声；A7 应优先登记“新增印次／补缺页／显著更清晰／不同扫描源可互证”的副本。
4. 所有下载、借阅、登记与基准变更均须用户逐项批准后执行；本清单不构成下载授权。
