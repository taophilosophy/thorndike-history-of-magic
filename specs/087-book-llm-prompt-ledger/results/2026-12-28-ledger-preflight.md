# 2026-12-28 只读账本预演（`sep ledger init --en`）

* 对象：`en/Volume_I_The_First_Thirteen_Centuries_of_Our_Era/01_Introduction.md`（不写 `zh/`，临时目录 `C:/Users/ykla/.cache/llm-tr-research/thorndike-ledger-preflight/`）。
* 命令：`sep ledger init 01_Introduction --en en/Volume_I_The_First_Thirteen_Centuries_of_Our_Era/01_Introduction.md --root <临时目录>`，退出码 0。
* 结果：账本 `tasks/0/01_Introduction.ledger.jsonl`，58 段（body 17、heading 4、note 36、quote 1）；首段 `source_en.path` 正确指向书籍版 `en/Volume_I_.../01_Introduction.md`，`sha256` 与源行一致。
* 发现两项待改进（不阻塞规范就位）：① 账本路径按首字符 `tasks/0/<slug>.ledger.jsonl`，与本书任务路径 `tasks/vol01/<章>.json` 不同，需在正式启用时统一；② `<!-- p.N -->` 页锚为正文行内标记，当前 `init` 只把整行页界标记识别为 `page-marker` 段，行内 `[^pgN]` 的逐锚守恒需在 ST1／ST2 提示词与 `compose` 展开规则中落实并另写单测。
* 结论：书籍版 `--en` 路径适配可用；中译暂停期不启用硬门，试金石待中译恢复后另批。
