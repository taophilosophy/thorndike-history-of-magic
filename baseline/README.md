# baseline 目录

* `sources.json`：八卷底本登记（卷次、版次、PDF 路径、SHA-256、页数、来源 URL、获取日期、核验状态）。
* `witnesses/`：第二见证本（Project Gutenberg 等）与扫描底本的逐页差异记录；仅作辅助，不作底稿。
* `transcription/<volume>/pages.jsonl`：逐页转写台账（扫描页序、印刷页码、状态、备注、源哈希）。
* `errata/`：原书文字与排印疑点登记。

## 校验

```sh
thorndike check sources
```

核对 `_sources/` 中 PDF 的 SHA-256 与 PDF 页数是否与 `sources.json` 一致。底本 PDF 不纳入 Git。
