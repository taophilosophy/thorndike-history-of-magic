# 版权与许可

> 本文件是**权利状态评估与归属说明**，不施加发布限制。对外发布的范围、节奏与形态由项目所有者决定（2026-12-30 指示：仅评估存档）。逐卷明细、评估方法与备选方案存档于 [`specs/083-full-audit-and-remediation/results/2026-12-30/legal-assessment.md`](specs/083-full-audit-and-remediation/results/2026-12-30/legal-assessment.md)。

## 1 作者与保护期（按法域）

林恩·桑代克（Lynn Thorndike，1882-07-24 — 1965-12-28）。

| 法域 | 规则 | 状态 |
| --- | --- | --- |
| 中华人民共和国 | 作者终生加死亡后 50 年 | 各卷自 2016-01-01 起进入公有领域 |
| 美国（GitHub 托管地） | 1923–1977 年出版作品 95 年保护期（17 U.S.C. §302／§304） | 卷 I–II（1923）已公有领域（2019-01-01）；卷 III–IV（1934）约 2030-01-01；卷 V–VI（1941）约 2037-01-01；卷 VII–VIII（1958）约 2054-01-01 |
| 欧盟 | 作者终生加 70 年 | 2036-01-01 |

* 美国栏采用“视同已续展”的保守口径（离线环境未取得续展记录，理由见存档评估 §2）。
* 以上是**状态评估**，不是使用许可，也不构成对项目的限制。

## 2 许可分层（谁受哪份许可）

| 对象 | 许可／权利状态 |
| --- | --- |
| 代码与工具：`thorndike-core/`、`sep-core/`（本书副本）、`tools/data/`、CI 脚本 | BSD-2-Clause（`LICENSE`） |
| 项目自有文本：`zh/` 译文、`rules/`、`specs/`、`baseline/` 清单与记录 | BSD-2-Clause（另有声明者除外） |
| 原著文本：`en/` 逐页转写 | 复原文本，随原著在各法域状态而定；本项目不对原著主张新版权 |
| SEP-CN 复用件：`rules/` 继承部分、`specs` 复刻、TBX 快照、`sep-core/` | BSD-2-Clause（上游，见 `NOTICE` §5） |
| 俄语出版译本 `ru/` | **无许可**；著作权归译者与出版者（见 §3） |
| 扫描底本与派生图像 | 数字化方条款；文件不入库（见 §4） |

`LICENSE` 只覆盖代码与项目自有文本；外部复用者不得据此推定原著文本或 `ru/` 亦可按 BSD-2-Clause 使用。

## 3 俄语出版译本 `ru/`

* 来源：Елена Ламанова 译，Клуб Касталия（Москва），2018；书目与哈希见 `baseline/ru-sources.json`。
* 权利：著作权归译者与出版者所有；本仓未取得许可，也不对其授予再许可。
* 用途（所有者说明）：仅供翻译阶段的内部校对对照；`ru/SUMMARY.md` 为独立目录，`.gitbook.yaml` 只指向 `zh/SUMMARY.md`，站点构建不引用 `ru/`——即不随站点发布。
* 本仓为公开仓库，`ru/` 正文在技术上可被获取；此点作为事实记录。任何对外使用应自行评估权利状态；权利人异议按 §5 处理。

## 4 扫描图像与数字化方条款

（HathiTrust Access & Use Policy，2026-12-03 快照，`https://www.hathitrust.org/access_use`；ADR-0155）本项目多数扫描件经 Google Books／Internet Archive 等渠道获得，页图系 Google, Inc. 数字化制作，以每页水印标识。该政策载明 Google 请求这些**图像与 OCR 不再托管、不再分发、不作商业用途**，仅供教育、学术与非商业用途；同时明文说明 **“There are no restrictions on use of text transcribed from the images, or paraphrased or translated using the images.”** 据此：

1. 去水印清洗与零载体渲染正本（`_sources/clean/`，58 本）为本地转写渲染源，不入库、不外发、不作商业用途；
2. 图像文件本身不随仓库分发；文本转写与译文不受该政策的图像条款约束；
3. `en/assets/` 图版如取自 Google 数字化图像，另按其条款处置并登记来源；权利人异议时撤图留图注（`withheld`）；
4. 数字化方与来源链记入 `baseline/sources.json`、`baseline/alt-sources.json`，引注采用 “courtesy of HathiTrust” 形式。

## 5 异议与下架

发现归属遗漏、许可错误或权利人异议，请通过仓库 issue 或 GitHub 私密安全公告（`Security` → `Report a vulnerability`）联系。处理顺序：核实权利 → 与权利人协商 → 按协商结果处置（撤文／撤图留注／必要时评估提交历史清理）→ 在本文件与 `NOTICE` 记录结果。

## 6 变更记录

* **2026-12-30（10:54）**：按所有者指示删除此前写入的 A／B／C 发布边界与“不得分发”类限制；法律分析改为**评估存档**（`specs/083-.../legal-assessment.md`），本文件只保留状态与归属说明。
* 2026-12-30（10:0x）：首次按法域（中／美／欧）分层改写，补逐卷美国状态表。
* 2026-12-22：`ru/` 收录裁定（D-17／ADR-0146）。
* 2026-12-03：HathiTrust 使用边界（ADR-0155）。
