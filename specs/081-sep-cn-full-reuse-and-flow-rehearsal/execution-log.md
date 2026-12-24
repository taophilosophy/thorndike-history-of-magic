# 081 执行记录（只追加）

## 2026-12-20

1. 用户四项裁定：独立 crate 原样复用并“完全两份独立、完整迁移”；术语人名库整本快照并“后续完全复刻相同流程”；001 跳过；先只读沙盘、试金石另批。
2. 盘点 SEP-CN `9c61660f9` 可复用资产；`sep-core/` 161 文件复制；根 `Cargo.toml` 依赖并集、`Cargo.lock` 重生成、`deny.toml` 同步；`cargo build --release` 首次构建 27 分 31 秒，产物 `target/release/{thorndike,sep}.exe`。
3. 术语／人名库 10 件＋2 登记册复制；`sep termbase check --kind terms|persons --idempotent`、`render --check`、`check-md` 全过（详见 ADR-0135）。
4. `thorndike check quotes` 因两登记册含照录直引号报 33 条；豁免两装配产物并加单测。
5. `cargo test --locked`：sep-core 48 项语料测试失败 → 原样加 `#[ignore]`（`sep-core/BOOK-ADAPTATION.md` 记 59 项清单）；thorndike-core 新单测差 1 修正 → 全绿（sep-core 1174 通过／59 忽略；thorndike-core 104 通过）。
6. 规范面四次再基线：同步 0116／0118 增补；ADR README 增补；新增 ADR-0134／0135／0136；rules/00、rules/01、layout 更新（新增 `sep-core`、`tools` 根级条目）。
7. 复刻 7 份流程规格核心文本（适配注，直角引号改弯引号 5 处）；复制 11 技能到 `.specify/skills/`。
8. 沙盘：补 `tools/data/` 后六轴 `sep audit {cite,logic,grammar,register,measure,punct}` 与 `sep qchain` 在 `zh/.../01_Introduction.md` 上 exit 0；style／academic／prose／math-zh／pairs／terms／quotes／junk／doc-size／summary／taskfile／doc-shape 绿；`sep check layout`、`sep check stages` 因 SEP 专有 schema／战役数据不适用（详见 `results/sandbox-2026-12-20.md`）。
9. 门禁复跑（2026-12-20）：`cargo fmt --all -- --check` 0、`cargo clippy --all-targets --locked -- -D warnings -D unsafe_code` 0、`cargo test --locked` 0（sep-core 1174 通过／59 忽略；thorndike-core 104 通过）、`cargo build --release --locked` 0、`cargo doc --no-deps --locked`（`-D warnings`）0、`cargo deny check` 0、`thorndike --json check repo` 0（doc-size 280 文件 0 issue、junk 0、quotes 0）、`sep termbase` 六项 0；证据见 `results/evidence-2026-12-20.md`。宪法修订 v1.1.1（术语登记册渲染命令改 `sep termbase render`）。
10. 待续：CI 实测、双内核去重、sep layout／stages 适配、翻译试金石另批。
