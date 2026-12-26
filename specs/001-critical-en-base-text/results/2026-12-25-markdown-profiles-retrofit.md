# 2026-12-25 分语言 Markdown 剖面与存量回溯报告（ADR-0153）

* 依据：ADR-0153（用户 2026-12-25 批准并追溯既往）。
* 落地：
  * `.markdownlint/base.markdownlint.jsonc`：共享核心（ADR-0121 规则面）。
  * `en/.markdownlint-cli2.jsonc`、`ru/.markdownlint-cli2.jsonc`、`zh/.markdownlint-cli2.jsonc`：目录级剖面，均 `config.extends` 共享核心；范围分别为 `en/**`、`ru/**`、`zh/**`，生成汇总／术语表按各自 `ignores` 豁免。
  * CI：`ci.yml`（quality）与 `format.yml`（lint-full）新增 `ru`、`zh` 只读硬门；`en` 既有硬门保持。

## 命令与结果

在仓库根执行（只读，不使用 `--fix`）：

| 语言 | 命令 | 范围 | 结果 |
| --- | --- | --- | --- |
| `en` | `bun run $HOME/.bun/install/global/node_modules/markdownlint-cli2/markdownlint-cli2-bin.mjs --config .markdownlint-cli2.jsonc --no-globs "en/**/*.md"` | 9 文件 | **0 issues** |
| `ru` | 同上 `--no-globs "ru/**/*.md"` | 28 文件 | **0 issues** |
| `zh` | 同上 `--no-globs "zh/**/*.md"` | 9 文件 | **0 issues** |

目录内剖面复测（各 `cd <lang>` 后 `--config .markdownlint-cli2.jsonc`）：

| 语言 | 范围 | 结果 |
| --- | --- | ---: |
| `en` | 9 文件 | **0 issues** |
| `ru` | 27 文件（`SUMMARY.md` 按忽略） | **0 issues** |
| `zh` | 9 文件（`SUMMARY.md`、术语表、人名表按忽略） | **0 issues** |

* 存量 `en/`、`ru/`、`zh/` 全部通过对应剖面，无待修格式债；“追溯既往”已完成。
* `ru/` 的根命令 28 文件与目录命令 27 文件之差来自 `ru/SUMMARY.md` 在目录级 `ignores` 中豁免（生成目录，按既有口径）。

## 门禁与后续

* 新语言（未来 `zh` 正文等）新增 `<lang>/.markdownlint-cli2.jsonc`，`extends` 共享核心；禁止在共享核心为语言关规则。
* OCR 草稿 Markdown（`baseline/transcription/<vol>/md-draft/<lang>/`）按 ADR-0153 同口径过对应语言剖面；未过不得标 `ok` 或提升到 `en/`／`ru/`／`zh/`。
* 本报告只做结构 lint 基线，不改变文字内容；内容正确性仍由 001 的逐页结构分析、多轮直读与对拍机制保证。
