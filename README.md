# 魔法与实验科学史（中译）

林恩·桑代克（Lynn Thorndike，1882—1965）《A History of Magic and Experimental Science》（1923—1958，八卷）简体中文翻译项目。

* 译本目录：[zh/SUMMARY.md](zh/SUMMARY.md)
* 英文底本：`en/` 为据扫描页逐页转写的忠实原文，保留原书页码锚点。
* 中文译本：`zh/` 与 `en/` 路径逐字镜像，原书页码以脚注承载。
* 工程治理：沿用 SEP-CN 项目的规则、任务状态机、术语与审校流程及 Rust 工具链；项目特定约定见 `rules/00-book-project.md`。
* 许可与版权：[RIGHTS.md](RIGHTS.md)、[NOTICE](NOTICE)、[LICENSE](LICENSE)。

## 当前阶段

翻译流程暂停，`zh/` 仅保留卷/章骨架与标题；全部精力投入 `en/` 原文逐页转写与原文治理：

* 逐页转写：卷一第 1 章已完成印刷页 1–11（第 8–11 页已补齐页级与版式台账）。
* 原文治理：`baseline/transcription/vol1/pages.jsonl`（页级台账）、`layout.jsonl`（页眉、边注折行与侧别、脚注分栏与跨页续接）、`baseline/errata/`、`baseline/witnesses/`。
* 台账格式、页面结构实测与校验命令见 [baseline/README.md](baseline/README.md)。

## 工程与验证

检查内核 `thorndike-core`（纯 Rust，无 Node.js / Python / Bun 运行时依赖）提供七项只读判据；开发、测试与门禁命令见 [thorndike-core/README.md](thorndike-core/README.md)。

```sh
cargo test --locked
cargo run --locked --release -- check repo   # CI 仓库门禁（不含底本 PDF 哈希；CI 另跑 termbase／lint）
cargo run --locked --release -- check all    # 本地全量（需 _sources/ 底本在位）
```

参与方式见 [CONTRIBUTING.md](CONTRIBUTING.md)，安全报告见 [SECURITY.md](SECURITY.md)，依赖清单见 [DEPENDENCIES.md](DEPENDENCIES.md)。

中文翻译暂停期间，尚未完成的条目仅保留标题骨架；原文转写与治理进度见上文。
