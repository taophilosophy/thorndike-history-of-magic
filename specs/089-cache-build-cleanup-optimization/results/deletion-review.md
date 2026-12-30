# 本地清理逐项复核清单（2026-12-31）

> 严格排除 `_sources/`（18 GiB，只读底本与派生归档）、`state/` 30 天内文件、全部受跟踪文件。均属 `.gitignore` 忽略的本地运行态或编译产物。

## A. target/ 编译产物与审计临时目录（可重建）

| 路径                               | 文件数    | 体积          | 处置                 |
| -------------------------------- | ------: | -----------: | ------------------ |
| target/.rustc_info.json          | 1      | 0.0 MiB     | 可重建                |
| target/.rustdoc_fingerprint.json | 1      | 0.0 MiB     | 可重建                |
| target/CACHEDIR.TAG              | 1      | 0.0 MiB     | 可重建                |
| target/audit-2026-12-31          | 5      | 0.2 MiB     | 可重建                |
| target/audit-report              | 91     | 13.7 MiB    | 可重建                |
| target/audit-work                | 34656  | 19144.5 MiB | 可重建                |
| target/check-repo.json           | 1      | 0.0 MiB     | 可重建                |
| target/ci-pass-job.log           | 1      | 10.8 MiB    | 可重建                |
| target/debug                     | 23980  | 20767.1 MiB | 可重建                |
| target/disputed-full-clean.tsv   | 1      | 0.4 MiB     | 可重建                |
| target/disputed-full.tsv         | 1      | 0.4 MiB     | 可重建                |
| target/disputed-joined.tsv       | 1      | 0.0 MiB     | 可重建                |
| target/disputed-ledger.jsonl     | 1      | 0.1 MiB     | 可重建                |
| target/disputed.jsonl            | 1      | 0.0 MiB     | 可重建                |
| target/disputed.tsv              | 1      | 0.0 MiB     | 可重建                |
| target/doc                       | 652    | 18.1 MiB    | 可重建                |
| target/gen-disputed-ledger.sh    | 1      | 0.0 MiB     | 可重建                |
| target/gnullvm-trial             | 2472   | 2223.4 MiB  | 可重建                |
| target/gnullvm-trial-build.log   | 1      | 1.0 MiB     | 可重建                |
| target/gnullvm-trial-test.log    | 1      | 0.0 MiB     | 可重建                |
| target/k3-witness-check.json     | 1      | 0.0 MiB     | 可重建                |
| target/lintprobe                 | 2      | 0.0 MiB     | 可重建                |
| target/llvm-cov                  | 5      | 6.1 MiB     | 可重建                |
| target/llvm-cov-run.log          | 1      | 0.0 MiB     | 可重建                |
| target/llvm-cov-target           | 6397   | 5491.5 MiB  | 可重建                |
| target/nontext-explicit.tsv      | 1      | 0.0 MiB     | 可重建                |
| target/release                   | 6282   | 1557.7 MiB  | 保留（含两二进制）          |
| target/tmp                       | 0      | 0.0 MiB     | 可重建                |

## B. script/ 超过 7 天保留期（逐文件）

| 路径                     | 文件数    | 体积     | 年龄    |
| ---------------------- | ------: | ------: | -----: |
| script/contact.py      | 1      | 1145 B | 14 天  |
| script/front_one.sh    | 1      | 303 B  | 10 天  |
| script/hashpages.py    | 1      | 502 B  | 10 天  |
| script/render_pages.py | 1      | 891 B  | 14 天  |
| script/scan_1219.py    | 1      | 2145 B | 10 天  |
| script/sheet.py        | 1      | 2219 B | 10 天  |
| script/thumbs_1219.py  | 1      | 2288 B | 10 天  |

## C. state/ 与 specs/ 未跟踪垃圾（strict 检查命中，逐项）

| 路径                                                                         | 类型   | 文件数    | 体积       |
| -------------------------------------------------------------------------- | ---- | ------: | --------: |
| specs/001-critical-en-base-text/results/001-k2/logs/extract_v1.log         | file | 1      | 391 B    |
| specs/001-critical-en-base-text/results/001-k2/logs/extract_v2.log         | file | 1      | 617 B    |
| specs/001-critical-en-base-text/results/001-k2/logs/extract_v6.log         | file | 1      | 295 B    |
| specs/001-critical-en-base-text/results/001-k2/logs/probe_A.log            | file | 1      | 605 B    |
| specs/001-critical-en-base-text/results/001-k2/logs/probe_B.log            | file | 1      | 666 B    |
| specs/001-critical-en-base-text/results/001-k2/logs/strip_A.log            | file | 1      | 684 B    |
| specs/001-critical-en-base-text/results/001-k2/logs/strip_B.log            | file | 1      | 568 B    |
| specs/001-critical-en-base-text/results/001-k3-vol4fix/scripts/**pycache** | dir  | 1      | 14014 B  |
| state/001-lane-V1.1/**pycache**                                            | dir  | 1      | 2604 B   |
| state/001-lane-V1.2/**pycache**                                            | dir  | 2      | 23094 B  |
| state/build-c0.log                                                         | file | 1      | 173 B    |
| state/build-release-2026-12-20.log                                         | file | 1      | 272 B    |
| state/cargo-test-2026-12-20.log                                            | file | 1      | 5537 B   |
| state/cargo-test-2026-12-20b.log                                           | file | 1      | 104048 B |
| state/cargo-test-2026-12-20c.log                                           | file | 1      | 85939 B  |
| state/cargo-test-2026-12-20d.log                                           | file | 1      | 95944 B  |
| state/cargo-test-2026-12-20e.log                                           | file | 1      | 96483 B  |
| state/clippy-2026-12-20.log                                                | file | 1      | 2206 B   |
| state/clippy-c0.log                                                        | file | 1      | 182 B    |
| state/deny-c0.log                                                          | file | 1      | 48 B     |
| state/deny-check.log                                                       | file | 1      | 48 B     |
| state/doc-2026-12-20.log                                                   | file | 1      | 609 B    |
| state/doc-c0.log                                                           | file | 1      | 510 B    |
| state/download_candidates_2026-12-18.log                                   | file | 1      | 7569 B   |
| state/fmt-c0.log                                                           | file | 1      | 0 B      |
| state/fmt-check.log                                                        | file | 1      | 0 B      |
| state/fmt-check2.log                                                       | file | 1      | 0 B      |
| state/l1-ink.log                                                           | file | 1      | 361 B    |
| state/render-hash-audit.log                                                | file | 1      | 2674 B   |
| state/t2.log                                                               | file | 1      | 22731 B  |
| state/t3.log                                                               | file | 1      | 23771 B  |
| state/test-c0.log                                                          | file | 1      | 97440 B  |
| state/test-final-2026-12-20.log                                            | file | 1      | 96582 B  |
| state/thorndike-test.log                                                   | file | 1      | 23661 B  |
| state/toc-alt/crosscheck.log                                               | file | 1      | 5947 B   |
| state/toc-alt/locate.log                                                   | file | 1      | 2347 B   |
| state/toc-alt/render-all.log                                               | file | 1      | 1111 B   |
| state/toc-alt/render.log                                                   | file | 1      | 381 B    |

## D. state/ 超过 30 天文件

0 个（4.1 GiB 全部在 30 天保留期内，一律不动）。
