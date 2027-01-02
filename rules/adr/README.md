# 架构决策记录（ADR）

本目录记录影响面超出单词条的结构性决策。规则见 `rules/06-governance.md` 变更管理一节。

## 编号约定

* 文件名 `NNNN-标题.md`，NNNN 四位递增，标题用中文短句。
* 状态：proposed（提议）→ accepted（已采纳）→ superseded（被 NNNN 取代）。
  * **机读规范**（2026-12-30 全仓审计 D-07）：文件头部 `状态：` 与索引“状态”列须可归一到三个标准词 `proposed`／`accepted`／`superseded`。历史写法按如下映射等价：`已采纳`＝`已批（…）`＝`accepted`；`superseded（…）`＝`superseded`；`proposed（…）`＝`proposed`。部分取代仍记 `accepted`，在括号内注明“某某部分由 NNNN 取代”（见 ADR-0095／0093）。
  * 一致性由 `thorndike-core/tests/adr_index.rs` 机检（随 `cargo test` 在 CI 实拦）：头部状态 ↔ 索引状态、索引行 ↔ 文件一一对应、编号唯一。
* 只追加、不删除；被取代的记录保留原文并标注取代者。

## 记录格式

```text
# NNNN. 标题

状态 | 日期

## 背景

（为什么需要做这个决策）

## 决策

（决定了什么）

## 后果

（正面与负面影响、需要跟进的事项）
```

## 索引

| ADR | 标题 | 状态 |
| --- | ---- | ---- |
| [0001](0001-建立全局治理目录.md) | 建立全局治理目录（rules / tasks / tools） | accepted |
| [0002](0002-项目管理加固.md) | 项目管理加固（CI 门禁、进度汇总、tag 护栏、文档刷新） | accepted |
| [0003](0003-垃圾清理机制.md) | 垃圾清理机制（原始物不入库、门禁与清理器） | accepted |
| [0004](0004-单体文件治理.md) | 单体文件治理（叙事类文档超 1000 行/100KB 按文件夹拆分，check_doc_size 门禁） | accepted |
| [0005](0005-目录重建.md) | 目录重建 | accepted |
| [0006](0006-学术规范流程.md) | 学术规范流程 | accepted |
| [0007](0007-上游同构重建.md) | 上游同构重建 | accepted |
| [0008](0008-词条文件化.md) | 词条文件化（单文件、点号补充材料、assets 图片） | accepted |
| [0009](0009-AZ字母目录.md) | A–Z 字母目录 + SEP slug 单文件 | accepted |
| [0010](0010-yuanwen图片相对引用.md) | yuanwen 图片相对引用采用 ../assets/（修订 0009 第 4 条） | accepted |
| [0011](0011-引文原文语言与中文文献翻译.md) | 引文原文语言还原与中文文献条目翻译 | accepted |
| [0012](0012-译名依据源与人名表拆分.md) | 译名依据源裁定（弃维基百科、优先知网）与人名表拆分 | accepted |
| [0013](0013-阿拉伯伊斯兰人名与术语体例.md) | 伊斯兰阿拉伯人名与术语的识别、区分与翻译体例 | accepted |
| [0014](0014-包管理统一bun弃用npm.md) | 包管理统一 bun，弃用 npm | accepted |
| [0015](0015-仓库Wiki折叠退役.md) | 仓库 Wiki 折叠退役与派生文档边界 | accepted |
| [0016](0016-规则体系一致性收口.md) | 规则体系一致性收口（宪法 v1.1.0） | accepted |
| [0017](0017-参考文献双形态澄清.md) | 参考文献双形态澄清（底稿引用注释 vs 译文照录） | accepted（2026-11-13 收口） |
| [0018](0018-知难行易全局规则.md) | 知难行易全局规则（宪法 v1.2.0、rules/08、理论底稿 00b） | accepted |
| [0019](0019-渲染产物级门禁与生成器源修复.md) | 渲染产物级门禁与生成器源修复（星内空格双盲、镜像星流错位） | accepted |
| [0020](0020-译文语言质量门禁.md) | 译文语言质量门禁（反欧化条款、六道 MQM 映射与复核独立性） | accepted |
| [0021](0021-LLM辅助初译协议.md) | LLM 辅助初译协议（段落账本、反思式两步强制与守恒校验） | accepted |
| [0022](0022-现代学者人名体例澄清.md) | 现代学者人名体例澄清（有通行汉名者汉名＋首现括注；原编 0021，2026-11-06 让号为先立的 LLM 协议） | accepted |
| [0023](0023-根目录白名单与散件归置.md) | 根目录白名单与散件归置（check_junk 双向核对，散件归 script/state/specs bin） | accepted |
| [0024](0024-标题同步改本地门禁与CI只读校验.md) | 标题同步改本地门禁与 CI 只读校验（sync-headers 不再写回 main、H1↔SUMMARY 硬门禁、11 条标题收口） | accepted |
| [0025](0025-disability译名按域分用.md) | disability 译名按域分用（概念/标题用“残疾”，卫生经济语境用“失能”） | accepted |
| [0026](0026-双机双克隆工作区.md) | 双机双克隆工作区（本机迁入 C 盘、M2 保留 D:、origin 唯一同步面） | accepted |
| [0027](0027-原始物入库.md) | 原始物入库（取消 en/、yuanwen/ 的本地独占，宪法 II v1.3.0） | accepted |
| [0028](0028-双机定岗分工与同步积压线.md) | 双机定岗分工与同步积压线（M1 只做词条翻译、M2 管其余；收工清零；sync_guard 判弃自检；修订 0026；**定岗分工与积压线已分别被 [0066](0066-规则体系一致性收口与定岗取消收编.md)、[0059](0059-提交即推自动推送.md) 取代，存续面＝判弃自检与孤儿件处置**） | accepted |
| [0029](0029-文本卫生入闸与登记册防回归.md) | 文本卫生入闸与登记册防回归（直角引号＋冲突标记总检入闸，七项门禁；译法列混入 slug 判硬错误；生成物 LF） | accepted |
| [0030](0030-原文列取证来源扩展与人名表豁免.md) | 原文列取证来源扩展与人名表豁免（来源页→工具书两级取证；人名表原文留“—”不计告警；修订 rules/03） | accepted |
| [0031](0031-人名表籍属生卒取证来源扩展.md) | 人名表籍属／生卒取证来源扩展（与 ADR-0030 对齐的两级来源；禁推算；无代码改动） | accepted |
| [0032](0032-工具链基线更新与图片引用入闸.md) | 工具链基线更新（Python 3.15 / Node 26 / bun 1.4）与图片引用入闸（check_images `--gate` 进 check_all 与 CI） | accepted |
| [0033](0033-译文语体门禁.md) | 译文语体门禁（禁文言与仿古、破折号节制；语义判定＋s2/r1 留痕，禁关键词机检；存量词条 specs/015 全局复核） | accepted |
| [0034](0034-主代理单干禁调子代理.md) | 主代理单干（禁止调用子代理与 workflow 扇出，未经用户提示词显式批准不得派发；写入路径唯一，核对链闭合） | accepted |
| [0035](0035-工作区态目录豁免.md) | 工作区态目录豁免（`.workbuddy-ai` 登记入根目录白名单；只豁免规则二，不放宽跟踪清单；同类目录逐项走 ADR） | accepted |
| [0036](0036-词汇表并网与登记册改名.md) | 词汇表并网（废除发布视图、双表终局结构；术语登记册改名 `shu-yu-biao.md`；冲突以术语在线为准；修订 ADR-0001/0012、宪法 v1.3.1） | accepted |
| [0037](0037-表格与图片体例.md) | 表格与图片体例（表内文献骨架照录＋书名括注汉译；alt 与图注译中文；原编 0036，让号于《词汇表并网》） | accepted |
| [0038](0038-en源头勘误与全量重转.md) | en 源头勘误与全量重转（**决策 1“就地改正”已被 [0062](0062-en原始物文字冻结与全局勘误表.md) 取代**；转换器修正各条与全量重转继续有效） | accepted |
| [0039](0039-知难行易充分落实与返工防线.md) | 知难行易充分落实与返工防线（五机制：作废条件前置、基准钉、手段试金石、自报独立复算、返工归因登记） | accepted |
| [0040](0040-审计已译环节与题注编号.md) | 审计已译环节（二校后独立环节、已完成条目回炉）与题注编号（表 N 必配、公式编号对应、欧化与 AI 腔标准增补） | accepted |
| [0041](0041-标准对齐基线与偏离登记.md) | 标准对齐基线与偏离登记（ISO/IEEE/GB 清单版本钉、连接号一字线裁定、三项有意偏离、GB/T 1.1 助动词分级、29148 需求自检） | accepted |
| [0042](0042-标准文献启发式研读入开工门禁.md) | 标准文献启发式研读入开工门禁（知难行易的重要体现：00b 开工五问之标准基线问与 §6 筛查→吃透→落地、01 G0/G1 门禁钩子、rules/08 §13、方向声明增适用规范基线行） | accepted |
| [0043](0043-s2.5-checked前置阶段合并与全量回退.md) | s2.5_checked 前置阶段合并与全量回退（审计环节更名、术语校独立 s2.4、done 回退、r 链全重走） | accepted |
| [0044](0044-流程过程标准化.md) | 流程过程标准化（rules/09：12207 过程架构＋15289 信息项＋1028 评审体系＋1044/15939 异常与度量） | accepted |
| [0045](0045-原始物双账语义与分歧账.md) | 原始物双账语义与分歧账（files[].sha256 冻结为原始网页钉、en 就地勘误登记 baseline/divergences.json、verify 门禁入 check_all、compare 漂移判定与 fetch_entry 行为改口径、逆向补丁搬运流程） | accepted |
| [0046](0046-流程增补格式配对与一致性检查.md) | 流程增补：格式配对与一致性检查（check_pairs 七则告警级：括号配对方向、引用一致、数量对照、悬空） | accepted |
| [0047](0047-独立形态审校流程.md) | 独立形态审校流程（横向缺陷类收编：W7/W8/O1/O2 并入 s3 前置独立步骤，indep_review 六类扫描，不改状态机与 CI 硬门） | accepted |
| [0048](0048-术语落地差异处置标准.md) | 术语落地与差异处置标准（概念为一致性单位、条目主题优先、D1–D5 分类与三出口、禁机械替换、差异联网查证五要素、不改门禁口径） | accepted |
| [0049](0049-孤立希腊字母文字化体例.md) | 孤立希腊字母文字化体例（A 斜体／C 正体／B 保持三分、452 处铺开＋\unicode 族未知字符回退、rules/02 增补） | accepted |
| [0050](0050-上游更新引发的置空返工.md) | 上游更新引发的置空返工（reopen 前置 clear 仅留 H1、按新源全量重译不以旧译为底稿、变更文件降级审读辅助、s2.5 与 H1 边界） | accepted |
| [0051](0051-reopen分类与在途上游同步绕过.md) | reopen 分类学（R1 质量/R2 上游 done/R3 上游在途/R4 不打回）与在途上游同步绕过（--upstream-sync 四闸：显式声明+凭证+blocked 拒+状态限定；修订 ADR-0050 边界一） | accepted |
| [0052](0052-源审计前置与HTML本体核查.md) | 源审计前置（s0_source_checked 前置状态、HTML 本体核查先行、镜像轴自 s2.5 前移、en_integrity＋en_source_audit 机检挂钩、specs/036 存量补课） | accepted |
| [0053](0053-全量done回炉重走前置环节.md) | 全量 done 回炉重走前置环节（取消"非 A1 done 台账补课"豁免线：存量 done 一律 revert-state 重走 s0/s2.4/s2.5＋r 链，specs/028 面扩至 413、specs/036 done 台账线作废） | accepted |
| [0054](0054-终审须用户显式指定会话.md) | 终审须用户显式指定会话（R3 默认不进行：未指定时条目停 r2_reviewed、done 冻结；advance --step r3 必填 --mandate 用户指定记录；取代 ADR-0020 裁定②的 r3 默认自走面） | accepted |
| [0055](0055-构建壳与内容仓分权.md) | 构建壳与内容仓分权（依赖只装 taophilosophy.github.io 壳根；本仓删 package.json/bun.lock；主题层与配置层解耦；prepare 脚本与 cwd 解耦；仿 FreeBSD-Ask 结构） | accepted |
| [0056](0056-GitBook双语双空间变体.md) | GitBook 双语发布（双 space 变体＋Git Sync 目录映射；根与 `yuanwen/` 各一份 `.gitbook.yaml`；英文 TOC 由 `gen_en_summary.py` 生成 `yuanwen/SUMMARY-en.md`；不用 Agent 自动翻译；导入面以 SUMMARY 为白名单） | accepted |
| [0057](0057-SUMMARY占位母行去链接.md) | SUMMARY 集群占位母行改为无链接分组行（GitBook 一文件一页：182 行同指 README.md 触发导入报错；SUMMARY 两侧镜像同步改写；check_summary 认分组行＋空分组硬错误；站点侧栏渲染逐字节不变） | accepted |
| [0058](0058-语体留痕步级时点口径.md) | 语体留痕步级时点口径（task-style-attest 只查生效时点后的 s2/r1 步，生效前历史步不追溯；生效后缺留痕以“语体补记”补录；回炉 r1 留痕对齐 rules/02） | accepted |
| [0059](0059-提交即推自动推送.md) | 提交即推（解除“未经要求不 push”：每次 commit 成功后立即 push；推前 fetch／落后先 `sync_guard.py pull`，禁 force；积压线作废，收工核对 `git log origin/main..main` 为空；门禁红不阻断推送，可被用户临时叫停） | accepted |
| [0060](0060-别名行去链接.md) | 别名词条行去链接（ADR-0057 覆盖面扩展：557 个路径被 1198 行引用，641 行“——见”别名去链接、真实条目行独占入口；空分组门禁豁免别名行、片段残缺门禁改按 baseline 全集；侧栏别名链接消失属预期） | accepted |
| [0061](0061-CI同类合并为矩阵.md) | 同类 CI 合并为矩阵（checks 门禁矩阵以 `check_all --list-gates` 为唯一事实源、退役 sync-headers/file-name-check/check-images；format 三工具一条流＋禁改区；links 范围单点；render-audit 四片矩阵＋bun 运行时；create-pdf 钉 3.15 且首字母过滤按小节；壳仓 push/sync 部署二合一） | accepted |
| [0062](0062-en原始物文字冻结与全局勘误表.md) | en 原始物文字冻结与全局勘误表（ADR-0027 最初禁令恢复：`en/` 与原始钉逐字节一致，文字层与格式层一律不改；文字缺陷入全局勘误表＋中文译注，格式问题入 `baseline/en-patches/` 补丁池（一补丁一文件）由转换层应用、命中计数硬校验；`yuanwen/` 忠实于 HTML 文字；112 件历史改正全量回退、分歧账转 tombstone） | accepted |
| [0063](0063-中文体例归一入s2.4双轴与转换保真不变量.md) | 中文体例归一入 s2.4 双轴与转换保真不变量（s2.4 扩术语＋体例＋勘误三轴；尾序 canonical 且 `脚注` 末位、编号点号式与原文一致、H1 中英题＋作者括号；I2/I3 机检 `yuanwen` 文字≡`en`、格式补丁准入谓词与 C1–C4 四关；判定权只读与规则所有权矩阵；revert-state 目标扩 s2.4、回退面 416 含 done；规则可判性四件套与测量效度；LaTeX 第三轮否决存档） | accepted |
| [0064](0064-站点部署定时同步.md) | 站点部署定时同步（壳仓 `deploy.yml` 增 `schedule: 7,37` 每 30 分钟自动拉子模块并部署；定时档一律走同步路径，指针未变只跑 sync 作业不构建；此前从未定时——“自动拉取”旧名指自动拉子模块；cron 尽力而为、闲置 60 天自动停用；同日曾补 `on.push.paths:[docs]` 推送即部署＋`tools/deploy_bump.py` 顺手续期，**2026-11-17 用户裁定撤除，恢复 71e200e6 拉取制两入口：定时拉取＋手动拉取**） | accepted |
| [0065](0065-译者注释节与圈号锚点.md) | 译者注释节与圈号锚点（勘误承载改节级：`## 译者注释` 可选末节（脚注之后）、非强制、仅中文；正文句末圈号锚点连续编号 1..N、修订即重排；条目半自由句式与勘误表行对应；机检 `note-anchor` 入体例轴硬档＋`tail-order` 扩可选末节＋`count-vs-source` 豁免；取代 ADR-0062 决策 4 的句内括注形态，存量 396 处随回炉批迁移、过渡期两形态并存） | accepted |
| [0066](0066-规则体系一致性收口与定岗取消收编.md) | 规则体系一致性收口（specs/040 审计 F 组）：定岗取消收编（取代 0028 分工条款）、GPG 口径归一至 rules/05、force push 限定授权期、CNKI 优先级节冻结标注、已裁定面滞后文本对齐 | accepted |
| [0067](0067-目录布局单一源与容器规范.md) | 目录布局单一源与容器规范（`rules/layout.json` 七问字段唯一事实源＋`check_layout` L1–L4 门禁；specs 容器 schema 改必需＋黑名单＋命名；拼音命名域冻结、新增一律英文 slug；specs/001/005 根 JSON 登记例外；`specs/README.md` 索引生成器） | accepted |
| [0068](0068-日志为事实状态为视图.md) | 日志为事实、状态为视图（依据 zong-zhi-xing-shu：`rules/pipeline.json` 判据机读件 16 节点〔W2 转正〕、`rules/axioms.json` 公理登记 P1–P28〔W6 转正〕、`rules/journal-schema.json` 事件模型唯一源；journal 追加为事实、PROGRESS/tasks 为视图） | accepted |
| [0069](0069-废除礼貌抓取间隔规则.md) | 废除礼貌抓取间隔规则（删除 ≥5 秒最小间隔；退避重试与逐请求留痕不变；宪法 v1.4.0 联动修订） | accepted |
| [0070](0070-机检为筛人审为判.md) | 机检为筛、人审为判（全流程机检定位＝初筛、人审唯一裁判；B0/B1/I2/I3 盲区清单为审校必查；建议 1–5 落地：机检覆盖度如实标注、5% 抽样人审、B0 判据增强〔044〕、I3 白名单人审登记〔039〕、结构反向核验〔047〕） | accepted |
| [0071](0071-规范对齐全局落地与公理化.md) | 规范对齐全局落地与公理化（`rules/standards.json` 规范登记册单一事实源：S01–S08/S10 五类采纳〔ISO 5060 severity＋Critical 一票否决、CY/T 266 万分之一硬线、GB/T 7714-2025 要素、SBOM、OWASP LLM01〕；GB 45438-2025 记 not_adopted；许可链审计无缺口；specs/046 verify_standards 公理化） | accepted |
| [0072](0072-最佳建议立项与不进行全量翻译边界.md) | 最佳建议立项与不进行全量翻译边界（P0 B0 全库遍历 1,872 件只读审计、P1 结构反向核验立项、P2 独立模型族判官限测试词条、P3 增强项；否决多智能体重工作流与第三方 MT 初译；审计类可全量、LLM 类仅测试词条、全量翻译另批） | accepted |
| [0073](0073-判据与执行机制同视图原则.md) | 判据与执行机制同视图原则（doctrine 10 四律：同视图／交集／溯源／约束化；判官上线强制视图声明＋同源对照＋交集验证＋边界触发；即时修复＝B0 转换输入视图求值＋B1·I3 apply_patches=True＋扫描器四态对账勘误表/转换器账） | accepted |
| [0074](0074-术语在线解禁重抓.md) | 术语在线解禁重抓（仅解除术语在线新增查询、CNKI 维持不新增；`tl_jwt_crawl` JWT 直连＋断点续抓＋节流 8→30s；凭证只作证据、登记仍走人工 A/B/C；取代 rules/03 的 2026-11-14 两源限制中术语在线部分） | accepted |
| [0075](0075-存量回补与跨机收编账务.md) | 存量回补与跨机收编账务（specs/052：强制集 tighten 档重算记账〔pass 带 gate_version/witness、状态不迁移、fail 即停〕；账实不变量严格档入 check_all；判官崩溃不得读成被 judged 对象失败；18 件跨机收编 synthetic import＋回炉） | accepted |
| [0076](0076-英文侧审计产物三类目制.md) | 英文侧审计产物三类目制（baseline/ 受控库 T/P/E 三类目：`en-template/` 模板契约正典＋例外登记册、`en-patches/` 原位、`en-errata/` 收编勘误表与分歧账＋译注挂载台账；GB/T 26162/18894＋DA/T 22＋IEEE 828 组合推导并登记标准清单；取代 ADR-0062 决策 3 存放位置条款；specs/053 P0） | accepted |
| [0077](0077-页面级逆向装配与装配补集池.md) | 页面级逆向装配（B3.2）与装配补集池（`baseline/en-template/` 增 skeleton 冻结模板／page-layout 版式账／article-ledger 结构账／assembly-patches 补集池；分段模型 m/u/r 三类补丁＋P1 文字等值／P2 哈希命中／P3 全覆盖硬谓词；散文只来自 md、账内仅导航标签与字段；池体积为规则闭合率补数，证据语义与 B3.1/B2/I2 分层） | accepted |
| [0078](0078-目录条目标题体例判据.md) | 目录条目标题体例判据（三段式＋作者顿号〔CY/T 154〕、译注括注双轨、别名“——见”〔GB/T 22466-2023／ISO 999〕、分组行语序、间隔号 U+00B7、连接号归 rules/02；**标题连词“与／和”双轨不归一、不设机检**——用户 2026-11-25 裁定；en 侧禁规范化；specs/059 实施） | accepted |
| [0079](0079-六轴独立质量工序与状态机v3.md) | 六轴独立质量工序与状态机 v3（引文／逻辑／语法／语域／计量／标点各设独立工序与凭据，q1–q6 入状态机；判据所有权与执行责任分离；S6 对象域双登记防静默归并；specs/060） | accepted |
| [0080](0080-节点标识三层与状态名统一.md) | 节点标识三层与状态名统一（identifier／name／state 分离：`rules/naming.json` 单一事实源、22 号段含预留、pipeline id 换 identifier、历史 journal／steps 经 alias 不改写、tasks.state 按映射迁移＋重放分类不变校验、S7 命名词表谓词；复核计算否证“100% 重放”主张：803/1200，差异四类可归因） | accepted |
| [0081](0081-全库置空与进度纪元.md) | 全库置空与进度纪元（用户 2026-11-25 裁定：既有中文译文全部截为 H1、1,200 条任务游标归零；journal／steps 事实不删不改，`rules/epoch.json` 声明进度纪元，进度视图与账实不变量只统计纪元后的 pass；逐件留痕报告） | superseded（0082） |
| [0082](0082-置空翻译历史.md) | 置空翻译历史（用户追加授权：journal 1,199 文件 7,566 行截为 0、1,200 条任务 steps 6,536 条清空、state/axis 旧工单删除、撤除 epoch.json／epoch_lib 与三处纪元过滤；保留 state／version_pin／en／yuanwen／baseline／登记册；取代 ADR-0081 第 4 条） | accepted |
| [0083](0083-规范登记册分层与版本校正.md) | 规范登记册分层与版本校正（`rules/standards.json` v2：cited／adopted／deviations／not_adopted；README 标准表由 `tools/standards_table.py` 生成；`verify_standards` 增 V5 引用可解析；按 specs/061 校正 12207:2026、15489/17100 修订中、18587 DIS、5060 2024-02 等并补登 15 项） | accepted |
| [0084](0084-三审分离译后编辑定位与记录偏离.md) | 三审分离、译后编辑定位与记录偏离（D1=C 终审 actor 强制分离；D2=B LLM 辅助按译后编辑 ISO 18587／GB/T 40036，task 增 translation_mode／pe；D3=B 采 GB/T 19682 基本／特殊要求；D4=B 登记清史偏离并恢复未来留存；D5=B 术语概念层 baseline/term-concepts.md 先加定义与学科域） | accepted |
| [0085](0085-补丁三出口判据与出处二分类.md) | 补丁三出口判据与出处二分类（`origin: upstream-typo｜converter-gap` 必填；Q1 规则可表达／Q2 同形跨件／Q3 影响可枚举三问定出口；`check_en_patches` 公共性探针；存量 P-001～P-003 判为 upstream-typo 留池） | accepted |
| [0086](0086-标准条款锚点补遗与项目规格机检.md) | 标准条款锚点补遗与项目规格机检（新建 rules/10 承载 CY/T 123 锚点、CY/T 154 映射与机检子集、转写系统表 ISO 9／233／259／843／3602／7098／15919＋24229、ISO 5060 评分卡／抽样／评估者、TBX 字段；task `project_spec` 六项入 `tr-02` 机检；ISO 999／GB/T 22466 改列 not_adopted，F2575-25／J2450_201608 版本校正） | accepted |
| [0087](0087-非英语原文列查无留空为终态且输出降为提醒.md) | 非英语原文列查无留“—”为合规终态、检查器输出降为提醒（术语表“原文”列；人名表口径不变） | accepted |
| [0088](0088-术语在线审定引用须配对.md) | 术语在线审定引用须配对（模糊命中不构成凭证；配对判据入 check_terms） | accepted |
| [0089](0089-标准文件术语库引用同用配对判据.md) | 标准文件术语库（GB 标准）引用同用配对判据（ADR-0088 扩展） | accepted |
| [0090](0090-配对判据收紧与引证库名如实机检.md) | 配对判据收紧与引证库名如实机检（豁免词只认精确短语、待判文本只取依据列、多形译法拆形） | accepted |
| [0091](0091-人名表籍属生卒查无留空为终态.md) | 人名表籍属/生卒查无留空为终态（013 判定台账作豁免源；显式待办优先；终态另存索引） | accepted |
| [0092](0092-文档形态三分与规则作用域派生.md) | 文档形态三分与规则作用域派生（单页卡／标准三件／登记规则；作用域由 pipeline.json 派生，规则头禁写 applies_to；`check_doc_shape.py` 与 11 例正反例） | accepted |
| [0093](0093-项目规格扩展与四审分离.md) | 项目规格扩展与四审分离（`project_spec` 三类 16 字段、`tr-02` 全字段机检、RACI＋competence 记录、译者≠初审≠复审≠终审；撤销 V01 同人偏离） | accepted |
| [0094](0094-TBX概念库与机器生产治理.md) | TBX 概念库与机器生产治理（TBX-Core 增状态／日期／负责人／来源／语境／语法／交叉引用；迁移样本与校验；风险矩阵 A／B／C；模型／提示登记；出版件 full PE 硬门） | accepted |
| [0095](0095-ISO5060评分卡与学术编校清单.md) | ISO 5060 评分卡与学术编校清单（七类映射；机读评分卡与计分器；H2 分层抽样器；评估者登记与校准模板；出版 1/10000 与服务 1.5‰ 分写；八项编校清单） | accepted |
| [0096](0096-记录归档度量与AI治理.md) | 记录、归档、度量与 AI 治理（八类归档 manifest 与缺项硬红；留存／销毁／访问；八项指标基线 pending_pilot；AI 风险／影响／回归／供应商／事件；发布后五项） | accepted |
| [0097](0097-阶段轨与线级标记登记.md) | 阶段轨与线级标记登记（naming v2：stages 60／campaigns 6／marks 8／state_stage_map 19；阶段为派生视图、永不写入；ST1–ST9＋ST10–ST14；`stage_of.py` 唯一读取入口；specs/063 实施） | accepted |
| [0098](0098-Python项目根文件.md) | Python 项目根文件（允许 `pyproject.toml`／`uv.lock`；requires-python `>=3.15`、运行时零依赖、crawl／pdf／xml 可选组；`.venv` 本地态；layout v2 根白名单三条；uv 锁与 7 天冷却） | superseded（0126） |
| [0099](0099-Rust内核工程根目录.md) | Rust 内核工程根目录（`sep-core/`，二进制 `sep`；toolchain 1.100；`forbid(unsafe_code)`；clap／tokio／rayon／serde；退出码 0／1／2／3 与告警不入失败码；cargo-deny；layout v3；**工具链部分由 [0109](0109-工具链滚动stable.md) 取代**） | accepted |
| [0100](0100-本地运行态根目录登记.md) | 本地运行态根目录登记（仅保留 `.mimosa`；撤回 `.screenshots` 与 `CLAUDE-SECURITY-SMOKE`，后者与 ADR-0023／clean.py 冲突或无引用） | accepted |
| [0101](0101-R5抓取依赖与CDLA许可准入.md) | R5 抓取依赖与 CDLA 许可准入（`ureq` 阻塞＋tokio spawn_blocking；白名单逐跳；双账与 unchanged；CDLA 依赖准入与供应链审计） | accepted |
| [0102](0102-全量Python程序Rust化.md) | 全量 Python 程序 Rust 化（含 1.1／1.2／1.3 与转换器；取代 064 LPR-3 的禁迁与范围限制） | accepted |
| [0103](0103-全项目双审豁免.md) | 全项目双审豁免（取消 actor 分离与双评强制；保留机检、CI、用户 sg-03 与 Critical 一票否决） | accepted |
| [0104](0104-缓存与构建体积治理.md) | 缓存与构建体积治理（`sep clean --cache` 白名单与干跑；`panic="abort"`；CI 只缓存 registry 与必要 target 子目录；**预算与清理口径由 [0111](0111-缓存与产物治理.md) 扩展／取代**） | accepted |
| [0105](0105-源审计候选定性豁免清单与变更程序.md) | 源审计候选定性豁免清单与变更程序（`rules/11` §5.3 A–E 的规范地位、责任人与变更条件；G13 收口） | accepted |
| [0106](0106-登记表TBX唯一机器载体与Markdown装配化.md) | 登记表 TBX 唯一机器载体与 Markdown 装配化（terms／persons TBX；sha 前 16 位 id；profile／序列化固定；extract 一次性、render 唯一写者；回退与边界） | accepted |
| [0107](0107-CI全Rust与重复工作流废除.md) | CI 全 Rust 与重复工作流废除（目标态全线 `sep`；先补后删；删 `uv-shadow.yml`／`render-artifact-audit.yml`；门禁矩阵单一事实源；网络抓取为例外） | accepted |
| [0108](0108-workspace与lib-bin结构.md) | workspace 与 lib＋bin 结构（C1 根 workspace／C2 `lib.rs`＋`bin/sep.rs`＋`cli/*`；`main.rs` ≤300 行；212 测试＋黄金 31/31 硬门） | accepted |
| [0109](0109-工具链滚动stable.md) | 工具链滚动 stable 与可复现口径（Q5 C：不钉版、不承诺 MSRV；同一 `rustc` 内两次净构一致；漂移事件登记） | accepted |
| [0110](0110-依赖与供应链治理.md) | 依赖与供应链治理（Q6 B：SPDX 3.0.1＋GitHub attestation＋SHA-256；`DEPENDENCIES.md`；deny 收紧；不声称 ISO 编号） | accepted |
| [0111](0111-缓存与产物治理.md) | 缓存与产物治理（Q7 C 从宽档：target 4 GB／CI 5 GB／script 1 GB／state 1 GB；默认干跑；保护件与净构复验） | accepted |
| [0112](0112-supplement并入词条原子单位与阶段扩面.md) | supplement 并入词条原子单位与阶段扩面（545 件五类归属；shared 2 件归属包唯一建账；1.1 包内清单／1.2.3 保真扩面／1.3.1 建账分支／2.1–2.3 同批；既有 11 件重评；不新增阶段号） | accepted |
| [0113](0113-T037术语在线通道显式留项.md) | T037 术语在线通道显式留项（会话过期无法试金石；四件保留 Python，不新增 DPAPI／浏览器依赖；恢复会话后再复评） | accepted |
| [0114](0114-jian-yi-shu注销与建议书拆入规格凭证.md) | `zh/jian-yi-shu` 注销（10 件已实施建议书按承接规格拆入 042／043／056／059／064 results，英文主题-日期命名；冻结拼音域收窄；检查器、golden 与 parity 样本同步；历史引用不改） | accepted |
| [0115](0115-图片两套制.md) | 图片两套制（根 `assets/` 注销；`html` 原始钉＋`en/assets` 唯一派生库；zh 引用改 `../../en/assets/`；删 10 件消亡词条残件；镜像资产对账与中文基座入 `check_images`；builder 不改） | accepted |
| [0116](0116-P11别名行判据改判.md) | P11 别名行判据改判（新硬门 P11a 左段∈上游索引∪标题∈、P11b 左右皆无着落残段；3 条变体登记；旧谓词影子一周期；修正 norm／缺 li／内联标签三处解析缺陷） | accepted |
| [0117](0117-TBX切换公告与回退预案.md) | TBX 切换公告与回退预案（两 MD 停止手改、`sep termbase render` 唯一写者；漂移硬门；三类回退触发与动作、责任人；不设手改逃生口） | accepted |
| [0118](0118-QT准术语层TBX-profile-v2.md) | Q-T 准术语层（独立 `quotations.tbx`、`sep-cn/quotation`／profileVersion=2、上限 200、status=candidate、12 词阈值、不入首现括注与两 MD；既有 T 层命题式术语不迁移；入册 1 条＋留候 2 条） | accepted |
| [0119](0119-跨机并发写分支合并策略.md) | 跨机并发写＝分支合并（提交即推、推前 rebase、禁 force；不设跨机令牌；冲突人工合并，TBX 以 `check`／`check-md` 为判据；争议由所有者裁决） | accepted |
| [0120](0120-en-markdown千文件变动前置批准.md) | en markdown 千文件变动前置批准（一次操作／批次写入或重写 `en/**/*.md` ≥1000 件，或覆盖全部 `en/` 的重转，须先询用户并取得明确批准；不得拆批规避；批准不继承） | accepted |
| [0121](0121-Markdown-lint中英共用与转换链集成.md) | Markdown lint 中英共用规则面与 1.1／1.2／1.3 集成（`MD060` compact＋aligned_delimiter、CJK 记 2；中文加 md-padding＋autocorrect；en 不通过改转换器／补丁，禁关规则；补丁与转换规则分工；`lint-en` 只读 CI） | accepted |
| [0122](0122-en-Related-Entries本地交叉引用.md) | en Related Entries 本地交叉引用（相对／绝对／归档 SEP 条目链接统一为 `../<letter>/<slug>.md`；内层方括号转义；本地目标缺失只登记 `missing_entry_links`／TSV，不回退外链、不删链；纳入 1.1／1.2／1.3 验收） | accepted |
| [0123](0123-主题通用化与按卷TOC.md) | 主题通用化：核心＋预设＋按卷 TOC（放弃 GitBook 适配） | accepted |
| [0124](0124-数学渲染单文件MathJax-3.2.2.md) | 数学渲染改用单文件 MathJax 3.2.2（CSP 与零外联约束） | superseded（0125） |
| [0125](0125-恢复MathJax-4与自托管字形.md) | 恢复 MathJax 4.1.3 并自托管 newcm 字形（取代 0124） | accepted |
| [0126](0126-术语在线通道冻结退役与Python面清零.md) | 术语在线通道冻结退役与 Python 面清零（A3.4 补记：Python 项目根文件与 CI Python 面退役；新增 `python-zero` 门） | accepted |
| [0127](0127-规则再基线与本书适配.md) | 规则再基线与本书适配（首轮 HEAD `86517e6`；二次再基线见 [0128](0128-二次再基线与CI真实化.md)） | accepted |
| [0128](0128-二次再基线与CI真实化.md) | 二次再基线至 `a1c9a40ac`；CI YAML／coverage／termbase 真实化；构建支持 action 白名单与 markdownlint 债务基线 | accepted |
| [0129](0129-TBX-profile与空库纪律.md) | TBX profile 与空库纪律（本书 `tbx-profile.md`；命名空间感知解析；空库 `entries=0`；渲染原子写与确定性） | accepted |
| [0130](0130-文字基准统一为初版初印.md) | 八卷文字基准统一为初版初印（I–II 1923、III–IV 1934、V–VI 1941、VII–VIII 1958；1929 订正二印降为对校本；扫描底本与文字基准分离）；文字基准部分经 **[0145](0145-全局勘误表与默认正确文本原则修订.md)** 修订（重印／再版为默认正确文本） | accepted |
| [0131](0131-三次再基线与规则体系修订.md) | 三次再基线至 SEP-CN `46d855e93`；ADR 编号分界；宪法 v1.1.0；rules/README 与 00 §8–§9 补强；适配注；AGENTS／README 现状同步；CI 基线复测；001 文本同步（不执行） | accepted |
| [0132](0132-六轴工具复用与规格索引.md) | 六轴工具路线改为移植 SEP-CN Rust 实现；`specs/060` 同步上游 T1 修订；新增 `specs/README.md` 与规格编号规则；引入 `.specify` 中文模板 | accepted |
| [0133](0133-CI治理增强与标准联网复核.md) | 增补 CI 工作流（CodeQL／Scorecard／links／format）与治理文档（GOVERNANCE／CODE_OF_CONDUCT／CHANGELOG 等）；标准登记“待核”项联网复核 | accepted |
| [0134](0134-四次再基线与sep-core全量独立复用.md) | 四次再基线至 SEP-CN `9c61660f9`；`sep-core/` 161 文件全量独立副本（二 crate 工具链、`Cargo.toml`／`deny.toml`／layout／rules 映射）；001 跳过 | accepted |
| [0135](0135-术语人名库快照与termbase引擎复刻.md) | 术语／人名库整本快照（`sep-cn` 剖面保留；10,030／4,935 条）、termbase 引擎与流程复刻、指纹口径（承 SEP-CN ADR-0129）、两登记册引号豁免、I 组后续另计 | accepted |
| [0136](0136-流程规格复刻与技能迁移及CI门禁适配.md) | 7 份 SEP-CN 流程规格核心文本按原号复刻（适配注）；11 技能迁 `.specify/skills/`；CI termbase 六项与覆盖率分 crate 口径 | accepted |
| [0137](0137-001参照标准补登与标准表同步.md) | 补登 001 参照标准 C93–C100（待核项如实标注）；README 标准表以 `standards-table --write` 同步（98 条）；修 V5 残项（C54 增前身号） | accepted |
| [0138](0138-底本升级为初版初印高清扫描.md) | 1219 批次筛查后底本升级：卷 I/II/III/V/VII/VIII 换为初版初印高清扫描；原 6 底本降为对校；新增 11 对校本；有效扫描本由 43 扩增，经 ADR-0139／0140 复核最终 8＋49＝57（中间口径 60 仅见历史记录） | accepted |
| [0139](0139-历史对校本筛查与全量保留.md) | 历史对校本 41 本逐页图 OCR 核验并更正印次；仅删缺陷本 `vol1_1923_duxiu.pdf`，其余 40 本全量保留作比较；总数 8＋49＝57（经 ADR-0140 更正）；卷 IV 初印缺口 | accepted |
| [0140](0140-底本完整性复核与卷I-II底本更正.md) | 卷 I/II 原选 DLI 底本缺页；改以 UMich 28631（I）与 DLI 2015.201717（II）为底本；删除缺陷底本；总数 8＋49＝57 | accepted |
| [0141](0141-全仓安全审计整改与sep-core本地安全补丁.md) | 全仓安全审计整改（R1–R10）：文档/CI/依赖口径收口；thorndike-core 路径与原子写加固；sep-core 回移 SEP-CN `bff50fc1d` 并加本地安全补丁（http/https-only、fetch fail-closed、atomic_file、clean/journal/termbase 锁与写错误、假绿/panic 修复）；供应链残余风险与发布 SBOM 缺口登记 | accepted |
| [0142](0142-质量债专项Markdown与sep-core重复逻辑.md) | 质量债专项立项（R11）：Markdown 44,063/120 表格式债与 `sep-core` 重复逻辑/SEP-CN 路径假设迁 `specs/082` 独立治理；禁止机械改写 `en/`／`zh/` | accepted |
| [0143](0143-001多轮独立直读与多语种结构存储.md) | 001 rev 5（D-14）：每页结构分析先行（ALTO 4.4）、每页 ≥3 轮独立上下文直读＋自动加轮、BCP 47／ISO 15924 多语种标注、TEI P5＋ALTO 4.4＋JSONL 标准存储；新增 B0 工具链（`rounds check/compare/alto`）与试金石；标准 C101–C105 补登（承 001 rev 5 标准注） | accepted |
| [0144](0144-卷IV底本升级为1934初版初印对开扫描.md) | 卷 IV 底本升级为 1934 初版初印对开扫描 `_sources/vol4_1934_spread.pdf`（393 对开＝786 页图，缺首叶半书名页）；1960 第三印降为对校；有效扫描本 8＋50＝58；四条初印／三印差异入勘误表 E-0001–E-0004 | accepted |
| [0145](0145-全局勘误表与默认正确文本原则修订.md) | D-16：建立全局勘误表（`baseline/errata/errata.jsonl`＋JSON Schema＋生成 `errata.md`＋`thorndike errata`）；修订 ADR-0130 文字基准部分：以重印／再版为默认正确文本，手滑类直改不出注，仅实质性差异或残留错误出注；所有差异均登记；新增 001 I 组 | accepted |
| [0146](0146-俄语出版译本对照ru结构与段落清单.md) | D-17：俄语出版译本（Ламанова 译，Клуб Касталия 2018）转换为 `ru/` GitBook 结构（镜像卷 I 与章文件命名，独立 `ru/SUMMARY.md`）；`baseline/ru-sources.json` 登记源哈希；`thorndike fb2 check/render` 与 `baseline/ru-paragraphs.jsonl` 1:1 守恒；英俄对齐账 Schema；新增 001 J 组；`RIGHTS.md` 权利说明 | accepted |
| [0147](0147-八路并行执行与写域.md) | 八路并行执行与写域（平衡八路）：lane 划分与负载表、写域矩阵、单树并发三约束、逐 lane 验收；修订 001 四件套的执行覆盖层（`spec.md` §1.4、`plan.md` §9），不改任务节点定义；落实 ADR-0034 的并行编排例外（子代理期间性授权见 ADR-0149 条 9） | accepted（2026-12-24） |
| [0148](0148-errata按卷分片与号段.md) | errata 按卷分片与号段：登记面改为 `baseline/errata/shards/errata-vol01…08.jsonl`，历史号 `E-0001–E-0999` 保留、卷 N 新号自 `E-N001` 起，`errata.jsonl`／`errata.md` 降为 merge／render 装配产物；**修订 ADR-0145 决策 3 的“唯一机器事实源”落点**（决策 1／2／4 的 D-16 实质规则不变） | accepted（2026-12-24） |
| [0149](0149-D组AI终裁与三读.md) | D 组 AI 终裁与三读：一读／二读由不同子代理盲读、第三读由主代理 100% 复核，三读全一致才落判、任一不一致转 `unresolved`，用户只收每卷定量摘要与 `unresolved` 全清单；Schema 增 `adjudicator`／`second_read`／`escalation`；条 9 为子代理期间性常设授权（至八路并行结束或 2027-03-31）；**修订 ADR-0145 的裁定授权面**（D-16 实质规则不变） | accepted（2026-12-24） |
| [0150](0150-文本层见证与唯一渲染源.md) | 文本层见证与唯一渲染源：文本层退出渲染链路（剥离副本为唯一渲染源）、双轨对拍改词级 token 覆盖率＋按卷标定门槛、第二实现钉 Xpdf 4.06、B 组禁读与权限硬隔离、见证本体量 115–120 MiB；**修订 `rules/00-book-project.md` §2.2 的见证范围**（由“PG 等外部文本”扩至含底本自身 PDF 文本层与全部对校；§2.1“文本层不得作底稿”维持） | accepted（2026-12-24） |
| [0151](0151-ADR-0150实施状态更新（witness已交付与落盘句失效）.md) | ADR-0150 实施状态更新（只追加）：witness 四命令与契约 `contracts/textlayer-witness.md`（47 条）已于 2026-12-23 交付验收、A 轨已可用；0150 条 4.1／4.7 的“待新增”与 0147–0150 文首“草案阶段不落 `rules/adr/`、不改索引”句失效；**只追加修订实施状态**，0150 的决策、门槛（含条 4.6 附表初值）与判据不变；八卷全量 A 轨实测与附表补值仍待 K2 | accepted（2026-12-24） |
| [0152](0152-K2实测驱动的判据层与体积订正（新增L6归一层）.md) | K2 实测驱动的判据层与体积订正（新增 L6 归一层）：判据层由 L5 改 L6（引号旁空格／行末连字符／词界合并归一）、L5 降为观测；四行门槛 VI 0.990／I 对校 0.985／I 底本 0.985／II 0.985，第二波补 9 行数值门槛（III–VIII；IV 底本记 `deferred`，待 K3 修 `extract`）；`disputed` 触发线 `<0.95`→`<0.90`、0.90 至门槛记 minor；**修订 ADR-0150 条 4.5／4.6 判据层与附表、条 7.1 体积**（两波 49 本剥离副本实测 5.747 GiB，原“约 1.5 GB”偏低约 4 倍） | accepted（2026-12-24） |
| [0153](0153-OCR产物即Markdown与分语言markdownlint剖面.md) | OCR 产物即 Markdown 与分语言 markdownlint 剖面：Markdown 为 en／ru／zh 正文正本，TEI P5／ALTO 4.4／JSONL 保留为审计证据层；所有 OCR 轮次与未终稿产物均须确定性转 Markdown 并过对应语言剖面；草稿落 `baseline/transcription/<vol>/md-draft/<lang>/`；共享核心＋ en／ru／zh 三剖面（继承 ADR-0121）；存量全量 retro 到 0；修订 ADR-0121／0143／0146 与 001 四件套 | accepted（2026-12-25） |
| [0154](0154-全仓审计与规范化整改.md) | 全仓审计与规范化整改（源码、安全、仓库卫生与文档口径）：判据层加固（空扫假绿、路径穿越、OOM／panic、语义漏检）、Git 索引卫生谓词、`non_fast_forward` ruleset 与 secret scanning、宪法 v1.1.2 同步 ADR-0145 | accepted（2026-12-25） |
| [0155](0155-扫描件水印的文件层清洗.md) | 扫描件水印的文件层清洗（W 组与 `thorndike wm` 工具）：58 本登记扫描件四类载体分级处置（对象剥离／模板配准反解／MRC 全量补扫／零改动）、禁用裁剪与掩码遮盖（ISO 32000-1 §12.5.6.23）、`non_cleanable` 显式登记、清洗副本落 `_sources/critical/wmfree/` 不入库不外发、扩展 ADR-0150 渲染源允许集合（不放宽见证口径） | accepted（2026-12-26） |
| [0156](0156-工具链铁律LLVM原生与工具链依赖升级.md) | 工具链铁律（LLVM 原生、淘汰 MSVC 通道、禁 GNU）：gnullvm 宿主＋llvm-mingw 驱动（clang／lld／llvm-ar）＋Ninja；`.cargo/config.toml` 入库、`thorndike check toolchain` 程序门禁并入 `repo`／`all`；依赖升 fancy-regex 0.22、tokio 1.55；引入 `trim-paths = "object"`、`llvm-tools` 组件；CI 步骤脚本改 pwsh、Bun 1.5.0、markdownlint-cli2 0.25.0；宪法 v1.2.0 | accepted（2026-12-27） |
| [0157](0157-五次再基线与书籍版去欧化账本落地.md) | 五次再基线至 SEP-CN `8428aacd`（去欧化 D-1…D-16 核对单、JSONL 分治账本、参考方法论 v2.1.0）；书籍版 LLM 初译提示词与账本规范（`specs/087`）；`sep-core` 移植账本与门禁强校验（保留本书本地补丁）；试金石与六轴硬门待中译恢复另批 | accepted（2026-12-28） |
| [0158](0158-源文件单层化与正本归档.md) | 源文件单层化：58 本清洗／零载体渲染本进 `_sources/clean/` 为唯一活动渲染正本；58 本原始正本打包 `_sources/archive/originals.tar`（不压缩，删散落明文）；派生归档迁入 `_sources/archive/`；`check sources`／`witness check --originals` 支持归档校验；删 `_sources/toolchains`、`critical/`、084 过程与上游普查旧结构 | accepted（2026-12-28） |
| [0159](0159-OCR子代理口径与配额统一.md) | OCR 子代理口径与配额统一：OCR1–OCR10（默认各 2 并发共 20，可滚动），配额不设上限、按周记 `results/001-lane-<lane>/batch-log.md`；主会话通常不亲自 OCR、子代理只单轮独立直读不裁定不写库；**取代 D-14／ADR-0143 的 OCR1／OCR2 成对条款与 ADR-0147 条 5.3 引条**（原文字保留，加修订注） | accepted（2026-12-29） |
| [0160](0160-目录结构定稿与多卷归属.md) | 目录结构定稿与多卷归属：`baseline/toc.json` 为唯一目录结构事实源（310 结构 `.md`／语言＋11 目录、321 路径）；卷一 vii–viii 合刊目录不入卷一结构、另存卷一根 `Contents_Volume_II.md`；68 附录逐条独立、卷八索引置卷根、卷三／四／六未列索引另批、ch11 原印照录＋章号 11、arlima 简目叶与卷六后印索引记形态／候选；en／zh／ru 三语镜像与迁移 | accepted（2026-12-29） |
| [0161](0161-SUMMARY一比一复刻原书目录与行形态三分.md) | SUMMARY 1:1 复刻原书 CONTENTS：行形态三分（链接行／分组行／注记行）；节标题（17）与分析提要（114，`zh_synopsis`）为章下级注记行；页码尾缀（阿拉伯／罗马）与 `check summary` H1 比对放宽；`zh/` H1 去英文题（`toc.json` `zh_title` 为唯一中文题源）；卷首页入目录；`ru/` Book 子目录迁移与 `fb2` 章文件子目录支持、`fb2` 不再写 SUMMARY | accepted（2026-12-29） |
| [0162](0162-目录排印错误登记与未列索引后印索引.md) | 目录排印错误登记（`comparison_type=catalog_error`，首例 `E-1001` 卷 I 目录第 11 章 `II.`）、未列索引 `unlisted_indices`、卷六后印索引 `later_printing_indices`（候选）与提要走 rv 链审校 | accepted（2026-12-29） |
| [0163](0163-章下细粒度标题独立文件与章目录.md) | 章下细粒度标题独立文件与章目录：SUMMARY 章下有更细粒度标题（当前 4 章 17 节）时，该章改为章目录 `<NN_English_Title>/`＋章文 `00_<English_Title>.md`；最细粒度节标题各为独立 `.md`（文件名＝SUMMARY 标题去页码转 slug；H1＝该语 SUMMARY 节标题不带页码）；多级时以最细粒度为准并嵌套镜像；en／zh／ru 镜像（ru 2 章 8 节）；`toc.json` 与三语 SUMMARY 同步；结构 md 327、路径 342 | accepted（2026-12-29） |
| [0164](0164-卷末索引物理存在实测收口与后印索引机制解释.md) | 卷末索引物理存在实测收口与后印索引机制解释：卷三／四／六共 10 项（含卷四 ERRATA AND ADDENDA）逐页实测标题页与起止页，撤销卷三 BIBLIOGRAPHICAL 误列、更正卷四 724／卷六 755 为正文中页；卷五／卷七实测无卷末索引、卷八两本已列 CONTENTS；卷六后印 615／762／765 释为标题页计入页码后的编号（非后印新增），入结构仍待裁定 | accepted（2026-12-29） |
| [0165](0165-卷末未列索引与卷四勘误附页建文件并入目录.md) | 卷末未列索引与卷四勘误附页建文件并入目录：卷三／四／六九本索引建 `Indices/{General,Manuscripts,Incipits}.md`、卷四 `Errata_and_Addenda.md` 入 SUMMARY；`incipit` 中文定名“开篇辞”（大陆无审定词、简体论文有用例，待术语员登记）；页码尾缀取初印正文起页；路径 342→352；卷四 22 条勘误登记另批 | accepted（2026-12-29） |
| [0166](0166-出版方自印勘误页登记.md) | 出版方自印勘误页登记：新增 `comparison_type=printed_erratum` 与可选 `errata_page` 对象（witness／scan_page／text）；`reprint` 改条件必填、`default_source` 三值；`first_printing.text` 须记勘误前原印读法不得写占位；卷四 22 条入 errata-vol04（20 直改／2 出注／1 仅登记） | accepted（2026-12-29） |
| [0167](0167-SUMMARY生成器Rust化进工具链与三语H1门禁扩面.md) | SUMMARY 生成器 Rust 化进工具链与三语 H1 门禁扩面：新增 `thorndike summary build`（`--check` 只读比对、`--lang` 限单语），幂等原子写；en 题去原书编号前缀（对齐文件 H1）、ru 取文件 H1、zh 不变；`check summary` 由 zh 扩至三语（727 链接）；H1 比对忽略大小写；`summary-build` 并入 check all／repo；清偿 ADR-0165 第 8 条结构债 | accepted（2026-12-29） |
| [0168](0168-宪法单一事实源修订与toc计数复算门禁.md) | 宪法第 III 条单一事实源修订（v1.3.0）与 `toc.json` 结构计数复算门禁：目录结构唯一事实源由 `zh/SUMMARY.md` 改为 `baseline/toc.json`（三语 SUMMARY 为 `summary build` 装配产物、禁手改；`.gitbook.yaml` 仅展示入口）；新增 `check_structure_counts` 复算 `paths_count`／`section_files_count`（违规码 `E_TOC_STRUCTURE_MISSING`／`E_TOC_PATHS_COUNT`／`E_TOC_SECTION_FILES`，并入 `summary-build` 门禁）；`paths_count` 352 → 351（实测值）；删除 `ru` 孤儿 `02_Plinys_Natural_History/00_Foreword.md`（ADR-0163 复制残留）；`rules/00` §3.4／§3.7 同步；6 单测 | accepted（2026-12-29） |
| [0169](0169-rounds比较判据改造断词归并与词级差异分类.md) | `rounds compare` 判据改造：`normalize_compare` 增断词归并（连字符＋空白吃掉，不删字母）、`text_diff` 改词级 LCS 比对（原按行下标配对，行折位置不同即整体错位，实测 scan 64 真实差 2 处却报 `wording=48`）；差异段按字符性质三分类（纯空白／纯标点／其余）；判据语义不变（`wording`／`punctuation` 仍阻断共识，`whitespace` 不阻断）；无新依赖（手写 LCS，禁 `unsafe` 不变）；`rounds` 单测 11→14 | accepted（2026-12-29） |
| [0170](0170-FB2前言路径修正与render-check并入仓库门禁.md) | FB2 前言路径修正与 `fb2 render --check` 并入仓库门禁：`foreword_path()` 落**编目录**（原落章子目录，ADR-0168 执行补遗误删错路径文件却未修生成器）；重渲 `ru/` 与 `ru-paragraphs.jsonl`（4 行断链）；新增 `CheckWhat::Fb2` 并入 `check all`／`check repo`（CI 经 `check repo` 覆盖），登记缺失且未显式 `--registry` 时跳过；J1–J3 改判“部分完成”；3 单测＋阴性对照 | accepted（2026-12-30） |
| [0171](0171-勘误记录契约与工具同源.md) | 勘误记录契约与工具同源：`errata.schema.json` 为单一事实源，`errata.rs` 枚举／必需字段常量须与之一致（7 项同源核对，`E_ERRATA_SCHEMA_DRIFT`／`E_ERRATA_SCHEMA_MISSING`）；修 schema `record_only` 分支枚举（增 `slip_typo`，依契约 §2 第 23 行），E-1001 由不合规转合规（36/36）；ADR-0149 三字段 `adjudicator`／`second_read`／`escalation` 落地（schema 5 条条件分支、契约、spec §3.4、任务书、`errata.rs` 校验、人读表“裁定主体”列）；5 单测 | accepted（2026-12-30） |
| [0172](0172-2026-12-30全仓审计整改裁定与新增门禁.md) | 2026-12-30 全仓与三站点审计整改裁定：`sep check` 默认只读；ADR 状态机读规范＋`tests/adr_index.rs`；`tests/json_validity.rs`；CI `sep check layout`（layout 20 红清零）；SUMMARY 控制字符拒绝＋链接计数标记；`links.yml` PR 档；主题 `cache-enabled`／`fmt` 门／security.txt 双落盘；主仓 ruleset 不加 required checks；CodeQL 4 条书面 dismiss（留缓解事实与回归条件）；法律三项与 `cli.rs` 写域项后置 | accepted（2026-12-30） |
| [0173](0173-缓存构建与清理治理的本书适配.md) | 缓存、构建与清理治理的本书适配（089 审计整改）：fb2 缺源显式跳过＋告警修 CI 红灯；最小适配 `sep-core/src/checks/clean.rs`（去 `html`、补根 `target` 分级候选、实现 `--include-site`、超预算告警、`_sources` 跳过）；`sep clean --check --strict` 并入 CI 硬门；`[profile.dev]` 调试信息瘦身；模块化 release 预算（thorndike ≤10 MB／sep ≤16 MB）；CI 缓存键含 rustc 与周净构复验 | accepted（2026-12-31） |
| [0175](0175-第二轮深审与渲染选项及unwrap分区治理.md) | 第二轮逐模块深审、C-13 渲染选项与 C-14 unwrap 分区治理：`sep termbase render` 增 `--dry-run`／`--out`（互斥 `E_TB_ARGS`）；`thorndike-core` 非测试区 `deny(clippy::unwrap_used)` 且 10 处 unwrap 清零；`sep-core/tests/unwrap_ratchet.rs` 棘轮（unwrap ≤835／expect ≤50／panic 0）；`checks/{cite,grammar,en_source}.rs` 写盘静默吞错改显式传播／stderr 告警；090 台账入库 | accepted（2026-12-31） |
| [0176](0176-子代理授权总则与去上限化.md) | 子代理授权总则与去上限化：OCR 实例数／并发数／波次数不设上限（OCR1–OCR10 为角色标签、类型以宿主为准）；保留独立性下限（R-17 ≥3 轮、三读一读二读两个不同子代理、F1 ≥2）；`lane-phase.json` 为并行期唯一状态源；派发协议与 15 分钟停滞止损入规；`batch-log.jsonl` 为单一机器事实源、`batch-log.md` 由 `lane log render` 生成；新增 `check subagent-policy` 并入 repo／all；回填 V1.1／V1.2 台账；`standards.json` 登记 OWASP AISVS 偏离 V07 | accepted（2026-12-31） |
| [0177](0177-术语人名跨项目双向同步与sep-core整仓再基线.md) | 术语人名跨项目双向同步与 `sep-core` 整仓再基线：`sep-core` 再基线至 SEP-CN 当前 HEAD（本地未采纳补丁逐项回填）；首次按键三路合并后术语 11,339／人名 4,960 且与上游逐字节一致；新增 `thorndike termbase sync`（pull／push／status）与清单 `baseline/termbase/sync.json`；门禁 `check termbase-sync` 并入 repo／all；`push --apply` 为 SEP-CN 只读唯一例外 | accepted（2026-12-31） |
| [0174](0174-方法论v3对齐与工程治理修订.md) | 方法论 v3.0.0 对齐、翻译流程收口与工程治理修订：参考副本同源升级；`rules/04` 增开工询问／证据四件套／采纳裁剪登记与本书适配注；`rules/09` 增 P0–P10 映射；CI 周净构补 deny/doc/coverage、缓存键补 profile/target、install-action 钉版；清理策略单源 `clean-policy.json`＋`clean_policy.rs`；DEPENDENCIES 补 ALTO XSD | accepted（2026-12-31） |
| [0178](0178-方法论v3.1.0参考副本同步.md) | 方法论 v3.1.0 参考副本同步（承 SEP-CN ADR-0154；参考副本升至 v3.1.0；不含 scripts／tests，文档 Python 调用改为指向源仓） | accepted（2027-01-01） |
| [0179](0179-方法论v3.2.0规则登记册与密度阈值归一.md) | 方法论 v3.2.0 规则登记册与密度阈值归一（承 SEP-CN ADR-0155；破折号族归一；6/千字默认 info 级复核线；新增 M-42；宿主规则与门禁不改，Q6 待另批） | accepted（2027-01-01） |
| [0180](0180-方法论v3.2.1参考副本补遗同步.md) | 方法论 v3.2.1 参考副本补遗同步（承 SEP-CN ADR-0157；references／assets 与源仓逐字节一致；不含 scripts／tests，文档 Python 调用指向源仓） | accepted（2027-01-01） |
| [0181](0181-覆盖率门禁排除sep-core路径依赖并补测termbase-sync.md) | `thorndike-core` 覆盖率门禁排除 `sep-core` path 依赖（`--ignore-filename-regex 'sep-core'`，两处 CI 命令同步），补齐 `termbase_sync.rs` 单元测试；行覆盖 89.75% → 91.09%（`termbase_sync.rs` 96.16%），阈值不变 | accepted（2027-01-01） |
| [0182](0182-clean严格门禁不再要求_sources存在.md) | `sep clean --check --strict` 干净检出修复：`_sources` 属本地忽略目录，移出 `protected_paths`（保留 `protected_root_dirs`／`skip_dirs` 防删与跳过），消除 CI `E_CLEAN` 保护件缺失；补单测 | accepted（2027-01-01） |
| [0183](0183-rust-cache移除不受支持的restore-keys输入.md) | `ci.yml` 两处 `Swatinem/rust-cache` 移除不受支持的 `restore-keys` 输入（v2.9.3 文档与源码无此输入），消除运行告警；同 `rustc -V` 前缀恢复由 action 内建 `restoreKey` 自动提供，缓存键与 R5.2 语义不变 | accepted（2027-01-01） |
| [0184](0184-方法论v3.3.0参考副本同步.md) | 方法论 v3.3.0 参考副本同步（承 SEP-CN ADR-0159：`punct.dash.density`／`style.yige` 独立硬门 6.0/千 N 单位、`min_units=500`、`E_DASH_DENSITY`／`E_YIGE_DENSITY`；AI 味检测解耦；证据登记册 §8 记四份去 AI 味开源技能调研；references／assets 与源仓逐字节一致；本书规则门禁不改） | accepted（2027-01-01） |
| [0185](0185-方法论v3.4.0参考副本同步.md) | 方法论 v3.4.0 参考副本同步（承 SEP-CN ADR-0161：登记册补 `lang.plural-men`／`lang.existential-sentence`／`lang.successfully-adverb` 三条 warn 规则至 78 条；`AI-033`～`AI-038` 高基线连接词移出词表并转背景说明；新增独立 AI 味检测规格章；references／assets 与源仓逐字节一致；本书规则门禁不改） | accepted（2027-01-01） |
| [0186](0186-轮次写一次防覆盖与088T4隔离及重做批原始性核查.md) | 轮次写一次防覆盖、088 T-4 尾项可逆隔离与 V1.2 重做批原始性核查：`rounds write` 增写一次保护（同字节幂等、异字节 `E_ROUNDS_OVERWRITE`）；16 个 lane 尾项 Python 脚本可逆隔离出 lane 目录（SHA-256 不变、解除 `kamkal→kankal` 与 `fn7-2` 两颗地雷脚本）；查实 V1.2“7/7 共识”系改写 158 行并统一盖写 `session_id`／`created_at` 后所得（`raw/` 原生 0/7），按既有 R-17 将 7 页恢复“待用户裁定、不得标 `ok`”；`raw/` 复制保全至 `_sources/` 并冻结 42 件 SHA-256 | accepted（2027-01-01） |
| [0187](0187-L1内容形态门随lane首遇补做与R-26放行门口径统一.md) | L1 内容形态门随 lane 首遇补做与 R-26 放行门口径统一（D-25，用户 2027-01-02 批准建议 A）：卷级 lane 放行唯以 K2 全绿为门；L1 契约／Schema／工具为 lane 前置（已就位）；真实页试金石随 lane 首遇内容形态页补做，未补做前内容形态页 `content_status` 不得标 `ok`、不得入 E；同步修订任务书 R-26、§4 第 3 条、B 组依赖行、`tasks.md`、`plan.md`、`spec.md` 六处冲突表述 | accepted（2027-01-02） |
| [0188](0188-V1.2批A七页按R-17用户裁定批准.md) | V1.2 批 A 七页按 R-17 用户裁定批准（D-25 选项 A）：`vol1_1929_dli` scan 60–66 归一后工作读数经用户按 R-17 裁定批准为已裁定工作底本；建独立裁定清单（7 项裁定、4 处清单外补改、158 行差异、元数据缺陷与边界条件）；`rounds/` 与 `raw/` 冻结不改，明示非独立盲读天然一致、不得作原生共识样本 | accepted（2027-01-02） |
| [0189](0189-rounds-markdown逐轮导出与md-draft落地.md) | `rounds markdown` 逐轮 Markdown 导出与 V1.2 21 份草稿落地（D-25）：新增 `thorndike rounds markdown`（`--out`／`--batch`／`--check`，落点 `<out>/<copy>/r<RR>/<scan>.md`，幂等、漂移 `E_ROUNDS_MD_DRIFT`）；V1.1 既有 33 份逐字节一致（`--check` 33/33）、生成 V1.2 21 份入 `md-draft` 且 en 剖面 lint 54 文件 0 issue；关闭 088 T-4 `md_rounds.py` 职能缺口；T-4 保留期不豁免 | accepted（2027-01-02） |
| [0190](0190-执行日志按年无损分卷以守doc-size门禁.md) | 执行日志按年无损分卷以守 `doc-size` 门禁：`execution-log.md` 追加 D-25 条后 104,483 B 超 100 KB 上限；按首个 2027 节标题切分，2026 条目（前 90,012 B 去 1 字节分隔空行＝90,011 B）移入 `execution-log-2026.md`（SHA-256 在案），当前卷新头记前后哈希＋2027 余部 14,471 B；不放宽门禁豁免、不改历史条目；`check repo`／`check all` 复绿 | accepted（2027-01-02） |
| [0191](0191-check-md-draft投影一致性门禁并入repo-all.md) | `check md-draft` 投影一致性门禁并入 `repo`／`all`：新增只读检查，扫描 `_sources/ocr/*/rounds/`，仅对已建 `md-draft/en/_rounds/<copy>/` 的两副本（54 记录）逐份比对（缺失 `E_MD_DRAFT_MISSING`、漂移 `E_MD_DRAFT_DRIFT`）；无 `batch` 记录取草稿标签回填；试验副本／干净克隆显式警告跳过；`check repo` 11→12 项、`check all` 12→13 项；rounds 单测 31→33 | accepted（2027-01-02） |
| [0192](0192-历史批次验收记录与rounds-check显式放行.md) | 历史批次验收记录与 `rounds check` 显式放行（V1.1-B0 33 件）：新增 `--acceptance <JSON>`（默认不放宽；schema v1，路径＋SHA-256＋错误码绑定；只降级 `E_ROUNDS_META`／`E_ROUNDS_FN_SPLIT`／`E_ROUNDS_CONTINUATION` 为 `W_*_ACCEPTED`）；清单 `baseline/transcription/vol1/rounds-acceptance.json` 覆盖 33 件（r04/scan_0056 另记脚注切分缺陷与第三读依据）；默认仍 34 errors，带清单 0 errors／34 降级；E0 验收命令落定 | accepted（2027-01-02） |

## 编号分界与上游 ADR 处置（ADR-0131，2026-12-19）

* `0001`–`0126`：继承 SEP-CN 的同号 ADR（内容按各文件本体与本书覆盖层读）。
* `0127` 起：本书自有 ADR 号段；不得与 SEP-CN 上游同号文件混用。
* SEP-CN 自 `0127` 起新增的 ADR 不按原号继承。若其内容与本书相关，须先做适配审查，再以本书新号登记并注明“承 SEP-CN ADR-xxxx”；否则仅在 `rules/00-book-project.md` §8 映射中作语义参照。
* 上游 `0127-B3.1判官复刻写盘链与引块空行规范形`：B3.1 判官与引块空行规范属 SEP-CN `html/`→`en/` 转换链，不适用本书；其“判官复刻写盘链、同视图、禁以判官等值消音”的通用原则已随 `rules/05/judgment-rights.md` 同步继承。

## 第四次再基线上游新增 ADR 处置（ADR-0134，2026-12-20）

* 上游 0128（缺失本地条目链接按引用标题存否回退纯文字）：属 SEP-CN 词条链接与 `en/` 转换链，不适用本书；仅作参照。
* 上游 0129（术语指纹算法与 profile 版本规则）：经适配审查后以本书 ADR-0135 登记（承 SEP-CN ADR-0129）。
* 上游 0130（站点身份契约扩展与主题工具下沉）：属 SEP-CN 站点与主题仓，不适用本书（本书无站点构建链）。
* 上游 0127-B3.1 的后续修订不继承（见上节）。
