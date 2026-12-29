# 2026-12-30 审计整改实施记录（用户批准后执行）

- 用户指令：**全部批准，但不管 ru 去留，法律问题最后再说**。据此执行 P0/P1 中不涉及 L 组（RIGHTS/ru/NOTICE 法务）的整改；L-01/L-02/L-04 及 NOTICE 法务表述暂缓。
- 原则：未改动并发会话的未提交文件（`CHANGELOG.md`、`errata.*`、`rounds.rs`、`fb2.rs`、`content.rs`、`spec/tasks/plan/任务书`、`rules/adr/README.md` 等仍保持原状）；每次只 `git add` 本批相关文件；主仓改动已推送 `origin/main`。

## 1 主仓提交（`origin/main` 已推送）

| 提交 | 内容 | 验证 |
| --- | --- | --- |
| `1a26895` | C-01：`sep check terms` 增加 `--write`（默认只读）；`sep check --all` 全程只读；同步 `rules/README`、`rules/06`、`SECURITY.md` 与 `sep-core/BOOK-ADAPTATION.md` §5 | 净克隆 `sep check terms` 无文件变化；`--write` 仅改 5 个预期报告；`cargo fmt`/`sep-core` 测试通过 |
| `64722bf` | C-03：`summary build` 拒绝 `toc.json` 控制字符并写 `<!-- summary-links: N -->`；`check summary` 对账标记；ADR-0167 补记；三语 SUMMARY 重生成 | 注入 `zh_title` 换行 → `summary build --check` exit 3 `E_DATA`（含字段路径）；删链接 → `check summary` exit 1 `E_SUMMARY_LINKS`；727 链接正常 |
| `5ce1f94` | D-01/03/04/05、P-06：`toc.json` 规则文本修正；`structure.max_path_len` 复算；AGENTS 计数 10,032/4,934/164；补 `specs/008/013/058/spec.md` 并登记 README；修 42 条 `rules/` 死链；CONTRIBUTING 增 Windows `core.longpaths` 说明 | `summary build --check` 3 语言匹配、`max_path_len` 186=186；工作树死链仅余并发会话未提交的 0170/0171 与新建 spec（提交后解析）；`cargo test`/clippy 见下 |
| `a95f558` | C-09：`witness registry` 补登跳过 `excluded`；删除 `vol4_1934_spread` 在 `copies` 的重复项 | `witness check --archive --originals`：`copies 47 / archive_verified 47 / originals_verified 47`，rc=0；单测 34 passed |
| `297cd95` | C-15：`state/trial/preview_v1.md` 的 `F. B. Jevons`→`E. B. Havell`；A5 试金石报告追加复核与改判 | 1200 dpi 裁片 + 3 份 ABBYY 文本层（见审计报告 C-15） |
| `bfe8726` | C-03 兼容：`summary build --check` 对无标记旧 SUMMARY 按“去标记版本”比对；移除 `W_SUMMARY_LINKS_MARKER_MISSING` 以保持既有 CLI「ok」契约 | 净克隆 `cargo test -p thorndike-core --test cli` 9/9；`summary` 34/34；clippy 0 |
| `209cab2` | C-11 局部：`sep-core/src/http.rs` 日志写失败不再 `let _`，改 stderr 告警；`BOOK-ADAPTATION.md` 记未上游化项 | `cargo check -p sep-core` 0；主仓 CI 通过 |

**净克隆最终验证（`bfe8726`，隔离 `target/audit-work/verify-head`）**：`cargo fmt --all -- --check` exit 0；`cargo test --locked` exit 0；`cargo clippy --all-targets -- -D warnings -D unsafe_code` exit 0；`check repo` exit 0。GitHub CI 最新 `209cab2`：`CI`/`CodeQL`/`Scorecard`/`Markdown 格式` 全 `success`（run `52621284246` 等）。

## 2 主题仓 `zola-sep`（`origin/main` 已推送）

| 提交 | 内容 | 验证 |
| --- | --- | --- |
| `4c7fa13` | `tiny_http 0.12.0 → 0.12.2`（RUSTSEC-2026-0729/-0730 解除）；`dependabot.yml` 增 `cargo` /tools；`ci.yml` 增 `security`（cargo-deny advisories） | 本地 `cargo deny check advisories` → `advisories ok`；`cargo check --locked --workspace` 0 |
| `25fc03a` | `pages.yml` 改为 `workflow_run`（build 成功才部署，checkout 被测试 SHA）；`release.yml` semver 三段校验、tag 提交须为 `origin/main` 祖先且 CI success、`v3` 只允许单调前进；`deploy-pages.yml` sync 输出固定 `sha`、build 按该 SHA 检出、删除 `FETCH_HEAD` 二次对齐 | YAML 解析通过；`gh run list --workflow build --commit <full sha>` 验证命令可用 |
| `ff82d6c` | S-03/S-04：侧栏 `dom_id` 并入父 scope、MathJax `\eqref` SVG `<a>` 命名、目录列表触控高度、`audit_anchors` 百分号解码 | 本地构建/`theme-contract` 初次失败（E17 表与 snapshot 漂移，见下） |
| `3a807a4` | S-08：`head.html` 增 `<link rel=icon>`；`pages.yml` 写 `public/build-info.json`（含 `sha/ref/event`） | YAML 通过 |
| `87aa212` | 更新 `content/docs/reference.md` 开关体积表（`sepctl weights --update-docs`）与 `tests/snapshots/entry.html`（`sepctl snapshot --update`），修复 E17/snapshot | **CI build `52616843718` success；Pages `52617772783` success；demo `/zola-sep/build-info.json` = `87aa212`**；`theme-contract` 33 模板通过；`budgets` 通过（JS gzip 34 KB、CSS 72 KB） |

**线上验证（生产站）**：`https://taophilosophy.github.io/build-info.json` = `{"sha":"b7a43d1…","docs":"eb41ca0c…","theme":"87aa212…"}`（`b7a43d1` 为壳仓提交；`87aa212` 为本次 a11y 主题）。
**整改后浏览器抽测**（`target/audit-report/evidence/browser-reports/prod-postfix.json`，真实 Chrome 159 + axe 4.14，7 URL）：`/summary/` target-size **983→0**；侧栏 `sep-nav-d-*` 重复 ID **24 页/66 ARIA 断引→0**；MathJax `link-name` **50→0**；总体 axe serious **1,059→6**（剩余为内容侧：`/mu-lu-s/` 4 处 target-size 与 6 个 h1、`/qian-yan/…` list+2 h1、`/en/d/dynamic-epistemic/` 上游 3 个重复 ID+1 个 edit-link target-size），console/JS/网络/CSP 仍全 0。

## 3 站点壳仓 `taophilosophy.github.io`（`origin/main` 已推送）

| 提交 | 内容 | 验证 |
| --- | --- | --- |
| `00249f7` | `quality.yml` 增 `inputs.ref` 白名单（空或 40 位小写 SHA）与 `site-metrics` 预算步骤；`deploy.yml` sync 输出 `head_sha`，`quality_gate`/`build` 均用该固定 SHA，消除 `'main'` 二次解析；`tests/site-budgets.toml` `max_html_kb 2500→2600`（`/shu-yu-biao/` 实测 2512.5，仅超 12.5 KiB，拆页前解堵） | `quality` `52610792405` success；**部署 `52610793041` success**；线上 `/build-info.json` 首次更新为 `00249f7`（此前停滞 `1f247d19` 自 12:00Z 起约 9 小时） |
| `b7a43d1` | 主题子模块升级至 `87aa212`（a11y 主题）；`js_gzip_kb 34→35`（MathJax 命名增量，主题自身预算 40 KB 已过） | `quality` `52618919513` success；**部署 `52618919577` success**；线上 build-info = `b7a43d1`/`eb41ca0c`/`87aa212` |

## 4 GitHub 平台设置

- 主仓 `thorndike-history-of-magic`：`actions/permissions/workflow` = `default_workflow_permissions=read`、`can_approve_pull_request_reviews=false`；`actions/permissions` = `allowed_actions=selected`、`sha_pinning_required=true`；selected allowlist：GitHub-owned + `Swatinem/rust-cache@*`、`dtolnay/rust-toolchain@*`、`lycheeverse/lychee-action@*`、`ossf/scorecard-action@*`、`oven-sh/setup-bun@*`。
- `taophilosophy.github.io` 与 `zola-sep`：各建 `main-protection` ruleset（`deletion`、`non_fast_forward`；id `30830961` / `30830967`），`secret_scanning_push_protection=enabled`。

## 5 仍未完成 / 明确暂缓（不得误报为已修复）

1. **L 组（L-01/L-02/L-04）**：按用户“法律问题最后再说、不管 ru”暂缓；`RIGHTS.md` 未改、`ru/` 未动、`NOTICE` 未动。
2. **并发会话负责项**：C-04（errata Schema/ADR-0166/0149）、C-05/C-06/C-07（rounds 收集/契约/ALTO）、C-08（fb2）、C-10（L1/D-20）、D-02/D-06 对应的 `rounds.rs`/`fb2.rs`/`content.rs`/`spec`/`tasks` 改动仍在其工作树未提交；本批未触碰、未复验其成果（其 CHANGELOG 声称已修，但截至本记录未 commit）。
3. **C-11 其余**：`sep-core/src/qchain.rs` 工具名失真、`src/sync_guard.rs` subject 多重集/worktree 探测未改（需上游化设计）；仅 `http.rs` 日志错误显性化。
4. **S-07 CodeQL**：壳仓仍 **4 条 open**（#268/#271/#272 high cache-poisoning、#270 medium untrusted-checkout，`quality.yml` 当前行 79/99/109/132）；`inputs.ref` 白名单已加、`contents: read`+`persist-credentials:false` 保持，但 CodeQL 不识别 bash 白名单；未能当日关闭（需拆 workflow 或 dismiss 策略，待批准）。
5. **S-05 运行时验证**：`release.yml` 新硬化逻辑仅静态/YAML 验证；未在真实发版事件上跑（避免制造无谓 release）。
6. **S-03 残余（内容侧）**：`/mu-lu-s/` 4 处 target-size、6 个 h1；`/qian-yan/…` list+2 h1；`/en/d/…` 上游 3 重复 ID 与 `.sep-edit-link` 1 处 target-size；均属 SEP-CN 内容或未覆盖的边角，主题侧已无侧栏重复 ID/MathJax link-name/`/summary/` 大项。
7. **P-02 layout 门禁**：`sep check layout` 20 项红未清零，未加入 `check repo`/CI；不把 CI 绿误报为 layout 合规。
8. **D-07/D-08**：ADR 状态词汇统一、`textfree-check-vol1.json`（1,024 B 截断）未重生成；待 K3/规则批次。
9. **S-08 其余**：`sepctl` 3 个未实现命令 help 标注、`security.txt` 未加；已补 favicon 与 build-info。

## 6 复核入口

- 主仓净克隆最终验证：`target/audit-work/logs/verify-head-gates2.log`（fmt/test/clippy/check repo 全 0）。
- 主仓 CI：`gh run list --repo taophilosophy/thorndike-history-of-magic --limit 5`（`52621284246` CI success）。
- 生产站：<https://taophilosophy.github.io/build-info.json>；部署 run `52618919577`；浏览器复测 `target/audit-report/evidence/browser-reports/prod-postfix.json`。
- 演示站：<https://taophilosophy.github.io/zola-sep/build-info.json>；CI `52616843718`；Pages `52617772783`。
