# 0191. `check md-draft` 投影一致性门禁并入 `repo`／`all`

状态：accepted | 日期：2027-01-02 | 用户授权：2027-01-02“批准所有建议”（落实 ADR-0189 留待的“接入 `check all`／CI”项） | 关系：承接 ADR-0189（`rounds markdown`）；新增判据 `check md-draft`；并入 `check repo`／`check all`

## 背景

ADR-0189 落地 `thorndike rounds markdown` 并生成 V1.1／V1.2 共 54 份草稿，但当时明确留有“`--check` 尚未接入 `check all`／CI”的缺口：一旦草稿被手改、或渲染器演进后未重生成，仓库没有聚合门禁能发现。`md-draft` 属 ADR-0153 的必产物，应与 `summary-build`／`fb2` 同级受门禁保护。

现存环境事实：`_sources/ocr/` 除两套正式轮次（`vol1_1923_umich` 33 份、`vol1_1929_dli` 21 份）外，另有试验副本 `vol1_1929_zl-a67d0506`（仅 r01／r02 两轮、无 md-draft），不能因它阻断整仓门禁；CI 干净克隆无 `_sources/`，门禁须在缺源时显式跳过而不是报缺件。

## 决策

1. **新增 `thorndike check md-draft`**（`rounds::check_md_draft`，纯只读、禁 `unsafe`）：
   * 扫描 `_sources/ocr/*/rounds/`；copy→卷号由既有 58 本登记（`lane_guard::registered_copies`）推导。
   * **严格核对范围**：仅对已建 `baseline/transcription/vol<N>/md-draft/en/_rounds/<copy>/` 的副本，逐份轮次记录要求对应 `<copy>/r<RR>/<scan:%04d>.md` 存在且与投影**逐字节一致**（不写盘）。
   * 违例码：**`E_MD_DRAFT_MISSING`**（缺草稿）、**`E_MD_DRAFT_DRIFT`**（内容不一致）、`E_MD_DRAFT_FIELD`（记录缺 `round`／`scan_page`）。
   * 跳过不阻断：有轮次但无投影目录 → `W_MD_DRAFT_ABSENT`；副本不在登记 → `W_MD_DRAFT_UNREGISTERED`；`_sources/ocr` 无轮次目录（干净克隆／CI）→ `W_MD_DRAFT_NO_SOURCES`（0 文件通过）。
2. **批次标签回填规则**：记录自带非空 `batch` 时以记录为准；无 `batch` 时（现行 V1.2 批）从既有草稿 HTML 注释的 `batch` 段回填后再投影比对，避免“记录无 batch⇒草稿无 batch”的误判。
3. **并入聚合门禁**：`check repo` 由 11 项增至 **12 项**、`check all` 由 12 项增至 **13 项**（在 `transcription` 之后加入 `md-draft`）；CI 经 `check repo` 覆盖。
4. **边界**：不检测“多余草稿”（无对应记录的 md 文件）；不做自动重生成（只报错，修复走 `rounds markdown` 人工执行）；不读 `_sources/` 以外任何源。

## 可判性四件套（`rules/08` §14）

| 件 | 内容 |
| -- | ---- |
| 机检谓词 | ① 真实仓库 `thorndike --json check md-draft` exit 0，`copies_checked == 2`、`records == 54`、`matched == 54`、`missing == 0`、`drift == 0`，警告仅 `vol1_1929_zl-a67d0506` 的 `W_MD_DRAFT_ABSENT`；② 篡改任一草稿后同命令 exit 1 且 errors 含 `E_MD_DRAFT_DRIFT`；删除任一草稿后含 `E_MD_DRAFT_MISSING`（单测固定）；③ 无 `_sources/ocr` 的临时根 exit 0 且含 `W_MD_DRAFT_NO_SOURCES`（单测固定）；④ `check repo`／`check all` exit 0。 |
| 预期命中数 | 严格核对 2 副本／54 记录，匹配 54；跳过 1 试验副本（警告 1）；负测 2 类（missing／drift）各 1 次必红。 |
| 幂等证明 | 纯只读（不写任何文件）；重复运行 data 与哈希不变；`rounds markdown` 重生成后仍逐字节一致（既有 `--check` 33＋21 已证）。 |
| 一行回退 | `git revert <提交>` 撤 `check md-draft` 分支与聚合列表项；`check repo`／`all` 恢复 11／12 项，草稿与轮次数据不受影响。 |

## 后果

* **正面**：md-draft 漂移与缺失进入聚合硬门；ADR-0189 的“未接门禁”缺口关闭；试验副本与干净克隆有显式跳过路径，不产生假红。
* **代价**：`check repo`／`check all` 项数分别 +1；草稿修复须手动跑 `rounds markdown`；多余草稿仍不受检（另日可加孤儿检测）。
* **验证**：`rounds` 单测 31 → **33**（新增 `check_md_draft_requires_matching_projection_and_reports_drift`、`check_md_draft_without_sources_passes_with_warning`）；真实仓库数据如上表；`fmt`／`clippy -D warnings -D unsafe_code`／`cargo test`／`check all` 全绿。
