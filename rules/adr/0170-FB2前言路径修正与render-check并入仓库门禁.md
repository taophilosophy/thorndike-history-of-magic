# 0170. FB2 前言路径修正与 `fb2 render --check` 并入仓库门禁

状态：accepted | 日期：2026-12-30 | 用户裁定：Q4-A（2026-12-30 “全部批准，今天全修”）| 关系：修订 ADR-0167／ADR-0168 的门禁集合；取代 ADR-0168 执行补遗中“误删即收口”的处置

## 背景

`thorndike fb2 render --check` 在 HEAD 上为红：唯一不一致件是

```
ru/Volume_I_The_First_Thirteen_Centuries_of_Our_Era/Book_I_The_Roman_Empire/02_Plinys_Natural_History/00_Foreword.md
```

根因二重：

1. `fb2.rs` 的 `BookSpec::foreword_path()` 把前言落进**章子目录**（`…/02_Plinys_Natural_History/`），而 `ru/` 里的真实文件在**编目录**（`Book_I_The_Roman_Empire/00_Foreword.md`）。前言属编，不属任何章。
2. ADR-0168 执行补遗（提交 `139ace4`）把该错路径文件判为“孤儿重复文件”并 `git rm`，**未修生成器**、未更新 `ru-paragraphs.jsonl`（4 行断链），当时只跑 `check all`——而 `check all` 的九项里**没有** `fb2`。于是 CI 全绿掩盖了一道红门达 6 天。

## 决策

1. **修正 `foreword_path()`**：取首个带子目录的章，其 `dir` 去掉末段即为编目录，前言落该编目录。补三项单测（含该事故的回归用例）。
2. **重渲 `ru/` 与 `baseline/ru-paragraphs.jsonl`**，修正 4 行断链。
3. **`fb2` 并入 `check all` 与 `check repo`**（新增 `CheckWhat::Fb2`，调用 `fb2 render --check`）。CI 的 `check repo` 因此覆盖该门。登记缺失时（`--registry` 未显式给出）**跳过**而非报错，保证无俄译夹具与裁剪环境仍可跑。
4. **J1–J3 改判“部分完成”**：红门未清即不能记“完成”（`spec.md` §0.1）。修复并验证复绿后，可在下一次提交时回填“完成”。

## 后果

* 优点：红门不再被 CI 掩盖；前言路径语义与 GitBook 目录结构一致（编目录持有前言）。
* 代价：`check repo` 多一项，慢约 0.1 s（26 文件）。可忽略。
* 回退：`git revert` 本次落地提交；`CheckWhat::Fb2` 移除后 `check all` 回到九项，但红门将重新隐没——不建议。

## 验证证据

| 项 | 命令 | 结果 |
| --- | --- | --- |
| 单测 | `cargo test --locked -p thorndike-core fb2::` | 12 passed（含 3 项新测） |
| 复绿 | `thorndike --json fb2 render --check` | `ok:true`、`matches:true`、`paragraphs:1372` |
| 门禁覆盖 | `thorndike --json check repo` | `data.fb2.matches=true`、`ok:true` |
| 阴性对照 | 注入一行断链后 `check fb2` | `ok:false`、`E_FB2_DRIFT`（能拦） |

报告：`specs/001-critical-en-base-text/results/2026-12-30-j1-j3-status-and-fb2-fix.md`。
