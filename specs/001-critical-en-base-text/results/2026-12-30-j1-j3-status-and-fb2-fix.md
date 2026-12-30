# J1–J3 改判：完成 → 部分完成（`fb2 render --check` 红门实证）

日期：2026-12-30 | 用户裁定：Q4 选项 A（2026-12-30 “全部批准，今天全修”）

## 改判理由（HEAD 上复现）

`thorndike --json fb2 render --check` 在 HEAD 返回 `ok:false`、`E_FB2_DRIFT`，唯一不一致件：

```
ru/Volume_I_The_First_Thirteen_Centuries_of_Our_Era/Book_I_The_Roman_Empire/02_Plinys_Natural_History/00_Foreword.md
```

**根因**：`fb2.rs` 的 `BookSpec::foreword_path()` 把前言落进**章子目录**（`…/02_Plinys_Natural_History/`），而 `ru/` 里的真实文件在**编目录**（`Book_I_The_Roman_Empire/00_Foreword.md`）。ADR-0168 执行补遗曾把该错路径文件判为“孤儿重复文件”并 `git rm`，但**未修生成器**，故生成器此后一直指向不存在的路径；当时只跑了 `check all`（不含 `fb2`），所以 CI 全绿掩盖了这道红门。

`baseline/ru-paragraphs.jsonl` 另有 4 行 `file` 指向该错路径（断链）：`ru-b1-c00-p0001`–`p0004`。

## 修复（本日完成）

1. `foreword_path()` 改为落**编目录**：取首个带子目录的章，其 `dir` 去掉末段即为编目录。
2. 补 3 项单测：`foreword_goes_to_book_dir_not_chapter_subdir`（回归事故）、`foreword_goes_to_single_level_dir`、`foreword_falls_back_to_volume_root`。
3. 重渲 `ru/` 与 `baseline/ru-paragraphs.jsonl`：4 行断链修正为真实路径，`paragraphs=1372` 不变。
4. `fb2` 检查并入 `check all`／`check repo`（`CheckWhat::Fb2`），CI 的 `check repo` 因此覆盖该门；登记缺失时（`--registry` 未显式给出）跳过而非报错，保证无俄译夹具与裁剪环境仍可跑。

## 验证

| 项 | 命令 | 结果 |
| --- | --- | --- |
| 单测 | `cargo test --locked -p thorndike-core fb2::` | 12 passed |
| 复绿 | `thorndike --json fb2 render --check` | `ok:true`、`matches:true` |
| 门禁覆盖 | `thorndike --json check repo` | `data.fb2.matches = true`，`ok:true` |
| 阴性对照 | 注入一行断链后再跑 `check fb2` | `ok:false`、`E_FB2_DRIFT`（能拦） |
| 还原 | 恢复原文件后 | `ok:true` |

## 状态口径

J1–J3 由“完成”改判“**部分完成**”：

* 已完成的部分：契约、工具、两编 26 文件 1,372 段落、1:1 守恒、`fb2 render` 与 `--check` 可用、门禁已入 `check repo`。
* 未完成的部分：**HEAD 上一个提交周期的 `ru/` 与 `ru-paragraphs.jsonl` 是错的**（断链 4 行），且该红门不在任何 CI 作业里。按 `spec.md` §0.1“完成＝验收全部通过且证据可复核”，红门未清即不能记“完成”。
* 复绿后按 Q4 选项 A 的回填条件：本次已修复并验证复绿，故 **J1–J3 可在下一次提交后回填“完成”**（提交前仍记“部分完成”，以免把未提交状态当已验收）。

## 边界

未改 `en/`／`zh/`；`ru/` 内容未变（仅台账 4 行路径修正）；`_sources/` 未入库。
