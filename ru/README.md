# `ru/` 俄语出版译本对照目录（001-J 组）

本目录是桑代克《魔法与实验科学史》俄语出版译本的 GitBook 结构参考文本，供中文翻译阶段交叉对照使用，**不是文字基准，也不是异文裁定依据**（D-17；ADR-0146）。

## 来源与权利

* 俄译本：Елена Ламанова 译，Клуб Касталия（Москва）2018 年出版；`1.fb2`《История магии и экспериментальной науки. Римская империя》（Книга I，第 1–12 章，无 ISBN 登记值）；`2.fb2`《История магии и экспериментальной науки. Ранняя христианская мысль》（Книга II，第 13–23 章，ISBN 978-5-519-60640-0）。
* 源文件置于本地 `_sources/`（不入版控），哈希与元数据登记于 `baseline/ru-sources.json`。
* 权利说明见 `RIGHTS.md` §5 与 `NOTICE` §4：著作权归译者与出版者，**本仓未取得许可**，也不对其授予再许可。
* **项目所有者 2026-12-30 指示**：本目录仅用于翻译阶段的**内部校对对照**，**不进入任何站点发布产物**（`.gitbook.yaml` 只指向 `zh/SUMMARY.md`；站点构建不引用 `ru/`）；不得随镜像、打包或站点对外分发。
* 残余风险（如实记录）：本仓是公开仓库，`ru/` 正文在技术上仍可被公开获取；如权利人提出异议，按 `RIGHTS.md` §7 下架该目录（必要时评估历史清理）。
* 覆盖缺口：俄译本只覆盖原书卷 I 的 Book I（第 1–12 章）与 Book II（第 13–23 章）；卷 I 第 24–34 章与本项目卷 II–VIII 无俄译文本。

## 生成与结构

* 全部 Markdown 由 `thorndike fb2 render` 从 `_sources/{1,2}.fb2` 与 `baseline/ru-sources.json` 确定性生成，**禁手改**；`thorndike fb2 render --check` 比对漂移。
* 卷文件夹与 `en/`／`zh/` 镜像：`Volume_I_The_First_Thirteen_Centuries_of_Our_Era/`；章文件 `NN_English_Title.md`（01–23），前置页 `00_Front_Matter.md`，两篇书前 ПРЕДИСЛОВИЕ 独立为 `Book_I_Foreword.md`、`Book_II_Foreword.md`；`ru/SUMMARY.md` 为独立目录。
* 块级约定：章节标题 → `#`／`##`；FB2 `<subtitle>`（边注）并入紧邻正文段首，作 `**边注** 正文`；`<epigraph>`、`<poem>` → 引用块；`<a type="note">` → Markdown 脚注引用 `[^n_…]`，本文件末附脚注定义；`<emphasis>` → `*…*`；`<a>` 外链 → `[文](url)`；`myheader`／`myfooter` 非原文内容不入正文。

## 段落 1:1 守恒与对齐账

* `baseline/ru-paragraphs.jsonl` 为段落清单（生成物）：每个正文 `<p>`（含题词、诗歌与脚注段）对应一条记录，字段含 `para_id`（`ru-b<book>-c<章>-p<序>`）、`kind`、`margin_note`、`note_id`、`text_sha256`、`chars`、`file_sha256`。转换器对每章校验源 `<p>` 数与渲染段数相等，不守恒即失败。
* 当前实测（2026-12-22）：25 个正文文件＋前置页＋SUMMARY；清单 1,372 条＝正文段 1,235（Книга I 786／Книга II 449）＋题词 8＋诗歌 2＋脚注段 127（72／55）；边注并入正文段 695 条（431／264）；FB2 `myheader`／`myfooter` 内 14 个非原文 `<p>` 不计。
* 英俄对齐账（`baseline/ru-en-alignment.jsonl`，Schema `baseline/ru-en-alignment.schema.json`）随 `en/` 转写推进补全：当前 `en/` 仅卷 I 印刷页 1–11，对齐账为空；登记时以 `para_id` 关联 `en/` 段落或位置，标注 `one_to_one`／`split`／`merged`／`ru_only`／`en_only`／`unresolved`。

## 命令

* 转换：`cargo run --locked --release -- fb2 render`（需要本地 `_sources/1.fb2`、`2.fb2`）。
* 防漂移：`cargo run --locked --release -- fb2 render --check`。
* 单文件校验：`cargo run --locked --release -- fb2 check _sources/1.fb2`。
* 只读 lint：`markdownlint-cli2 --config .markdownlint-cli2.jsonc --no-globs "ru/**/*.md"`。

## 关联

* 任务定义：`specs/001-critical-en-base-text/ren-wu-shu-001.md` 001-J1–J4；契约：`specs/001-critical-en-base-text/contracts/ru-fb2.md`。
* 标准参照（不宣称合规）：ISO/IEC 21778:2017（JSONL 清单）、ISO 8601-1:2019／GB/T 7408-2005（日期）、FB2 2.0（FictionBook XML 来源格式）、GB/T 1.1-2020（文档体例）。
