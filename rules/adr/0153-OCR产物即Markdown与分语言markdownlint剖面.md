# 0153. OCR 产物即 Markdown 与分语言 markdownlint 剖面

状态：已批（2026-12-25） | 日期：2026-12-25 | 用户裁定：2026-12-25 “全部批准并追溯既往”

## 背景

2026-12-25 用户裁定：OCR 时必须将结果转为 Markdown（依据语言建立不同 markdownlint 规则与应用范围），无论 `en`（无论是否终稿，内容和结构都要正确）、`ru` 还是未来的 `zh`。现行规则存在三处不适配：

1. **ADR-0143（D-14）**：每页 OCR 轮次按 TEI P5＋ALTO 4.4＋JSONL 存储，Markdown 只在 `en/` 装配阶段出现；中间轮次与未终稿文本没有强制 Markdown 产物。
2. **ADR-0121**：`markdownlint` 中英共用单一 `.markdownlint-cli2.jsonc`，`en/` 在默认 globs 之外，只以 `--no-globs` 只读复核；没有分语言（en／ru／zh）规则剖面和草稿区 lint 约定。
3. **ADR-0146**：`ru/` 由 `thorndike fb2 render` 生成，未纳入分语言 lint 硬门；未来 `zh/` 也只有中文三工具，无独立范围声明。

## 决策

### 1 双轨：Markdown 正文正本＋TEI/JSONL 证据层

* `en/`、`ru/`、`zh/` 的 **Markdown 为正文正本与交付物**。
* TEI P5、ALTO 4.4、`rounds` JSONL、`baseline/transcription/*.jsonl`、`baseline/ru-paragraphs.jsonl` 等继续作为审计、对拍与溯源证据层，不废止。
* 两层由确定性转换器对应，保留页锚／段落 id／字符数与哈希；禁止人工双写漂移。转换守恒作为验收条件。

### 2 OCR 必转 Markdown（含未终稿）

* 每一轮 OCR、每一个转写批次、每一次译文转换，都必须生成对应语言的 Markdown；不得只交 JSONL／TEI／FB2 文本。
* 草稿与终稿都必须过对应语言 markdownlint 剖面；**是否终稿不作为结构门的豁免条件**。
* 未终稿 Markdown 先落独立草稿区 `baseline/transcription/<vol>/md-draft/<lang>/`（镜像卷／章路径），通过内容验收后才提升到 `en/`、`ru/`、`zh/`；草稿不进入 GitBook 发布面。
* 内容正确性不由 lint 替代：继续由 001 的逐页结构分析、≥3 轮独立直读、`rounds compare`、`content check`、页锚与逐段对拍保证；lint 只保证 Markdown 结构与语法层正确。

### 3 分语言 markdownlint 剖面（继承 ADR-0121 共同核心）

* `.markdownlint/base.markdownlint.jsonc` 为共同核心（2026-12-06 的 ADR-0121 规则面：官方规则除已裁定关闭项外一律从严，`MD060` 采用 `compact`＋`aligned_delimiter`；`MD013`／`MD024`／`MD026`／`MD033`／`MD036`／`MD043`／`MD044`／`MD045`／`MD053`／`MD059` 关闭）。
* 三种语言剖面使用 markdownlint-cli2 原生目录级配置 `en/.markdownlint-cli2.jsonc`、`ru/.markdownlint-cli2.jsonc`、`zh/.markdownlint-cli2.jsonc`，各自 `config.extends` 共享核心；只允许显式差异；新增语言只新增一份目录级剖面，不得改共享核心。
* 应用范围与差异：

| 语言 | 范围 | 剖面 | 说明与附加工具 |
| --- | --- | --- | --- |
| `en` | `en/**/*.md`；`baseline/transcription/**/md-draft/en/**/*.md` | `en/.markdownlint-cli2.jsonc`（`extends` 共享核心） | 不套中文 `md-padding`／`autocorrect`；原文引号、斜体、拼写不因 lint 被改写；禁止 `--fix` |
| `ru` | `ru/**/*.md`；`baseline/transcription/**/md-draft/ru/**/*.md` | `ru/.markdownlint-cli2.jsonc`（`extends` 共享核心） | 不套中文工具；按西里尔字符显示宽度处理 `MD060`；保留俄文原排印；禁止 `--fix` |
| `zh` | `zh/**/*.md`；`baseline/transcription/**/md-draft/zh/**/*.md` | `zh/.markdownlint-cli2.jsonc`（`extends` 共享核心） | 沿用 `markdownlint` → `md-padding` → `autocorrect` 顺序；CJK 宽度按 2 计；修复只走生成器或人工审 diff |

* 目录级剖面自带 `globs`／`ignores`，应用范围为语言目录；调用方式：`cd <lang> && markdownlint-cli2 --config .markdownlint-cli2.jsonc` 或根目录 `--config .markdownlint-cli2.jsonc --no-globs "<lang>/**/*.md"`（由 markdownlint-cli2 按目录选最近配置）。

* 生成物 `en/SUMMARY.md`、`en/SUMMARY-en.md`、`ru/SUMMARY.md`、`zh/SUMMARY.md`、`zh/shu-yu-biao.md`、`zh/ren-ming-biao.md` 按既有口径豁免或由生成器校验。
* `rules/`、`specs/`、根文档等仍走根 `.markdownlint-cli2.jsonc` 默认规则面（告警级），不纳入语言正文剖面。

### 4 追溯既往与 CI 门禁

* 立即对现有 `en/**/*.md`、`ru/**/*.md`、`zh/**/*.md`（及已存在的 md-draft）运行对应剖面；存量修到 **0 issue**；之后 CI 设为硬门。
* CI 分语言作业：`lint-en`、`lint-ru`、`lint-zh` 分别以各自剖面只读运行，0 issue 才放行；`en`／`ru` 禁止 `--fix`；`zh` 的 `--fix` 结果只出 PR 人工核 diff。
* 剖面一致性机检：共享核心键必须在三份剖面相同，差异只允许白名单项；漂移即门禁失败。

### 5 对既有 ADR／001 的修订

* **修订 ADR-0121**：由“唯一 `.markdownlint-cli2.jsonc`”改为“共享核心＋分语言剖面”；共同规则面本身不变；`en/` 仍不得靠关闭规则过关。
* **修订 ADR-0143**：OCR／转写每一轮除 TEI／ALTO／JSONL 外必须产出 Markdown；Markdown 为正文正本，TEI 等为证据层；草稿区与终稿均过 lint。
* **修订 ADR-0146**：`ru/` 纳入 `ru` 剖面与硬门；`ru-paragraphs.jsonl` 与 Markdown 守恒继续沿用。
* **001 任务书**：`spec.md`、`plan.md`、`ren-wu-shu-001.md`、`tasks.md` 增 Markdown 必产步骤与门禁；`spec.md` §0.2 登记为 D-21（2026-12-25）。

### 6 验收判据

* `en/**/*.md`、`ru/**/*.md`、`zh/**/*.md` 对各自剖面 0 issue；草稿区同口径。
* `en/` 只读复核命令使用 en 剖面且 0 issue；`ru/`、`zh/` 同样。
* 转换器守恒：Markdown 段落／脚注／边注／表格单元与 TEI／JSONL 证据段落数相等，抽样往返一致；不得以 lint 通过代替内容正确。
* 未过结构门的 OCR 产物不得标 `ok`、不得进入语言目录、不得提升为终稿。

## 后果

* `en/`、`ru/`、`zh/` 从此按语言分剖面受控；草稿也有 Markdown 形态并可审计。
* 代价是每个 OCR 轮次都要多一次确定性 Markdown 转换与 lint；旧的单一根配置退为仓库文档默认面，语言目录使用分剖面。
* 不改变文字基准、异文裁定、零信任与 TEI／JSONL 证据要求；不据此改写原文内容。

## 回退

* `git revert` 本 ADR 产生的配置、CI 与文档变更即可退回 ADR-0121 单配置模式；TEI/JSONL 证据与 `en/`、`ru/` 文本不受影响。

## 落点

* `.markdownlint/base.markdownlint.jsonc`、`en/.markdownlint-cli2.jsonc`、`ru/.markdownlint-cli2.jsonc`、`zh/.markdownlint-cli2.jsonc`
* `.github/workflows/ci.yml`、`.github/workflows/format.yml`
* `rules/02-style.md`、`rules/01-repository-structure.md`、`rules/05/ci-workflows.md`、`rules/05/tools.md`
* `specs/001-critical-en-base-text/spec.md`、`plan.md`、`ren-wu-shu-001.md`、`tasks.md`
* `rules/adr/0121-*`、`rules/adr/0143-*`、`rules/adr/0146-*`（引用本 ADR 的修订说明）

## 修订注（2026-12-29）

* 用户 2026-12-29 批准轮次草稿分层：终稿按 `baseline/toc.json` 的 310 个结构文件／语言拆分（ADR-0160）；章级草稿落 `baseline/transcription/<vol>/md-draft/<lang>/<卷内章路径>`（镜像卷内相对路径）；**轮次 Markdown** 落 `baseline/transcription/<vol>/md-draft/<lang>/_rounds/<copy_id>/rNN/<scan_page>.md`；每轮仍须过对应语言 markdownlint 剖面；≥3 轮共识后由确定性工具装配为章级草稿，通过内容验收后才提升到 `en/`／`zh/`。
