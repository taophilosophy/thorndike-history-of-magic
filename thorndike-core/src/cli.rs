//! 命令行接口与输出渲染（命令枚举集中于此，入口仅作薄壳）。

use std::path::{Path, PathBuf};

use clap::{Parser, Subcommand};
use serde_json::Value;

use crate::checks;
use crate::outcome::{AppError, Outcome};

/// 工具名（JSON 信封 `tool` 字段）。
pub const TOOL: &str = "thorndike";

/// `thorndike` 命令行参数。
#[derive(Debug, Parser)]
#[command(name = "thorndike", version, about = "《魔法与实验科学史》翻译项目检查与工具内核")]
pub struct Cli {
    /// 输出 JSON 信封
    #[arg(long, global = true)]
    pub json: bool,

    /// 仓库根目录
    #[arg(long, global = true, default_value = ".")]
    pub root: PathBuf,

    /// 子命令
    #[command(subcommand)]
    pub command: Command,
}

/// 顶层子命令。
// `Lane` 含 `EventArgs` 的多个可选参数（ADR-0176）；CLI 枚举只解析一次，不该为尺寸做无谓装箱。
#[allow(clippy::large_enum_variant)]
#[derive(Debug, Subcommand)]
pub enum Command {
    /// 判据检查
    Check {
        /// 要执行的检查项
        #[command(subcommand)]
        what: CheckWhat,
    },
    /// 术语／人名 TBX 机器载体
    Termbase {
        /// 要执行的子命令
        #[command(subcommand)]
        what: TermbaseWhat,
    },
    /// TEI P5 校勘正本的校验与 JSONL 投影（001-C0）
    Tei {
        /// 要执行的子命令
        #[command(subcommand)]
        what: crate::tei::TeiWhat,
    },
    /// 逐页多轮独立直读记录的校验、比较与 ALTO 4.4 导出（001-B0）
    Rounds {
        /// 要执行的子命令
        #[command(subcommand)]
        what: crate::rounds::RoundsWhat,
    },
    /// 全局勘误表的校验与人读渲染（001-I1）
    Errata {
        /// 要执行的子命令
        #[command(subcommand)]
        what: crate::errata::ErrataWhat,
    },
    /// 俄语译本 FB2 的校验与 GitBook Markdown 转换（001-J1）
    Fb2 {
        /// 要执行的子命令
        #[command(subcommand)]
        what: crate::fb2::Fb2What,
    },
    /// PDF 文本层见证本的抽取、剥离、投影与登记校验（001-K1）
    Witness {
        /// 要执行的子命令
        #[command(subcommand)]
        what: crate::witness::WitnessWhat,
    },
    /// 内容形态台账与 `en/` 禁止形态的只读校验（001-L1）
    Content {
        /// 要执行的子命令
        #[command(subcommand)]
        what: crate::content::ContentWhat,
    },
    /// 扫描件水印的文件层清洗与复算（084-W）
    Wm {
        /// 要执行的子命令
        #[command(subcommand)]
        what: crate::wm::WmWhat,
    },
    /// 由 `baseline/toc.json` 生成三语 SUMMARY（ADR-0167）
    Summary {
        /// 要执行的子命令
        #[command(subcommand)]
        what: crate::summary::SummaryWhat,
    },
    /// lane 批次日志的哈希链追加与复算（088 T-5）
    Lane {
        /// 要执行的子命令
        #[command(subcommand)]
        what: crate::lane::LaneWhat,
    },
}

/// `termbase` 子命令。
#[derive(Debug, Clone, PartialEq, Eq, Subcommand)]
pub enum TermbaseWhat {
    /// 校验 TBX 与装配产物一致性
    Check,
    /// 由 TBX 渲染两份 Markdown 登记册
    Render,
    /// 术语／人名 TBX 跨项目双向同步（ADR-0177）
    Sync {
        /// 要执行的同步子命令
        #[command(subcommand)]
        what: crate::termbase_sync::SyncWhat,
    },
}

/// 判据检查项。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Subcommand)]
pub enum CheckWhat {
    /// 核对底本 PDF 的 SHA-256 与字节数
    Sources,
    /// 核对三语 SUMMARY 的链接与 H1（`zh` 必查、`en`／`ru` 存在即查，ADR-0167）
    Summary,
    /// 检查 zh/ 中的引号体例
    Quotes,
    /// 检查叙事/规则/规格文件体积
    DocSize,
    /// 检查根目录白名单
    Junk,
    /// 检查页锚点与页码脚注配对
    Pages,
    /// 检查原文转写：页锚点、脚注配对、页级与版式台账
    Transcription,
    /// 核对已建逐轮 Markdown 投影与轮次记录一致（ADR-0191）
    MdDraft,
    /// 检查工具链铁律：LLVM 原生、淘汰 MSVC 通道、禁 GNU（ADR-0156）
    Toolchain,
    /// 核对三语 SUMMARY 与 `toc.json` 生成结果一致（禁手改，ADR-0167）
    SummaryBuild,
    /// 核对俄语 FB2 生成物与渲染结果一致（`fb2 render --check`，ADR-0170）
    Fb2,
    /// 校验子代理期间性授权与台账（`lane-phase.json`、`batch-log.jsonl`／`.md`，ADR-0176）
    SubagentPolicy,
    /// 校验术语／人名同步清单与本地一致、上游漂移（`baseline/termbase/sync.json`，ADR-0177）
    TermbaseSync,
    /// 运行全部检查（含底本 PDF 哈希，本地/打包环境用）
    All,
    /// 运行不含底本 PDF 哈希的全部仓库检查（CI 用）
    Repo,
}

/// 一次 CLI 执行的完整输出。
#[derive(Debug)]
pub struct CliOutput {
    /// 进程退出码。
    pub exit_code: u8,
    /// 标准输出文本。
    pub stdout: String,
    /// 标准错误文本。
    pub stderr: String,
}

/// 按检查项分派；`All` 聚合全部检查。
pub fn run(what: CheckWhat, root: &Path) -> Result<Outcome, AppError> {
    match what {
        CheckWhat::Sources => checks::sources::check(root),
        CheckWhat::Summary => checks::summary::check(root),
        CheckWhat::Quotes => checks::quotes::check(root),
        CheckWhat::DocSize => checks::doc_size::check(root),
        CheckWhat::Junk => checks::junk::check(root),
        CheckWhat::Pages => checks::pages::check(root),
        CheckWhat::Transcription => checks::transcription::check(root),
        CheckWhat::MdDraft => crate::rounds::check_md_draft(root),
        CheckWhat::Toolchain => checks::toolchain::check(root),
        CheckWhat::SubagentPolicy => checks::subagent_policy::check(root),
        CheckWhat::TermbaseSync => crate::termbase_sync::check(root),
        CheckWhat::SummaryBuild => crate::summary::run(
            &crate::summary::SummaryWhat::Build {
                check: true,
                lang: None,
            },
            root,
        ),
        CheckWhat::Fb2 => crate::fb2::run(
            &crate::fb2::Fb2What::Render {
                registry: None,
                check: true,
            },
            root,
        ),
        CheckWhat::All => aggregate(
            root,
            &[
                ("sources", CheckWhat::Sources),
                ("summary", CheckWhat::Summary),
                ("quotes", CheckWhat::Quotes),
                ("doc-size", CheckWhat::DocSize),
                ("junk", CheckWhat::Junk),
                ("pages", CheckWhat::Pages),
                ("transcription", CheckWhat::Transcription),
                ("md-draft", CheckWhat::MdDraft),
                ("summary-build", CheckWhat::SummaryBuild),
                ("fb2", CheckWhat::Fb2),
                ("toolchain", CheckWhat::Toolchain),
                ("subagent-policy", CheckWhat::SubagentPolicy),
                ("termbase-sync", CheckWhat::TermbaseSync),
            ],
        ),
        CheckWhat::Repo => aggregate(
            root,
            &[
                ("summary", CheckWhat::Summary),
                ("quotes", CheckWhat::Quotes),
                ("doc-size", CheckWhat::DocSize),
                ("junk", CheckWhat::Junk),
                ("pages", CheckWhat::Pages),
                ("transcription", CheckWhat::Transcription),
                ("md-draft", CheckWhat::MdDraft),
                ("summary-build", CheckWhat::SummaryBuild),
                ("fb2", CheckWhat::Fb2),
                ("toolchain", CheckWhat::Toolchain),
                ("subagent-policy", CheckWhat::SubagentPolicy),
                ("termbase-sync", CheckWhat::TermbaseSync),
            ],
        ),
    }
}

fn aggregate(root: &Path, items: &[(&str, CheckWhat)]) -> Result<Outcome, AppError> {
    let mut all = Outcome::new(Value::Object(serde_json::Map::new()));
    let mut data = serde_json::Map::new();
    for &(name, what) in items {
        match run(what, root) {
            Ok(outcome) => {
                data.insert(name.to_string(), outcome.data.clone());
                all.merge(outcome);
            }
            Err(err) => {
                let message = format!("{name}: {}", err.message());
                all.err(err.code(), message.as_str());
                let wrapped = match err {
                    AppError::Missing(_) => AppError::Missing(message),
                    AppError::Data(_) => AppError::Data(message),
                };
                all.fail(wrapped);
            }
        }
    }
    all.data = Value::Object(data);
    Ok(all)
}

fn render_text(outcome: &Outcome) -> String {
    let mut lines = Vec::new();
    lines.push(if outcome.is_ok() {
        "ok".to_string()
    } else {
        "fail".to_string()
    });
    for finding in &outcome.errors {
        lines.push(format!("error [{}]: {}", finding.code, finding.message));
    }
    for finding in &outcome.warnings {
        lines.push(format!("warn  [{}]: {}", finding.code, finding.message));
    }
    lines.join("\n")
}

/// 执行 CLI 并渲染为可直接打印的文本。
#[must_use]
pub fn execute(cli: &Cli) -> CliOutput {
    let result = match &cli.command {
        Command::Check { what } => run(*what, &cli.root),
        Command::Termbase { what } => crate::termbase::run(what.clone(), &cli.root),
        Command::Tei { what } => crate::tei::run(what, &cli.root),
        Command::Rounds { what } => crate::rounds::run(what, &cli.root),
        Command::Errata { what } => crate::errata::run(what, &cli.root),
        Command::Fb2 { what } => crate::fb2::run(what, &cli.root),
        Command::Witness { what } => crate::witness::run(what, &cli.root),
        Command::Content { what } => crate::content::run(what, &cli.root),
        Command::Wm { what } => crate::wm::run(what, &cli.root),
        Command::Summary { what } => crate::summary::run(what, &cli.root),
        Command::Lane { what } => crate::lane::run(what, &cli.root),
    };
    match result {
        Ok(outcome) => {
            let exit_code = outcome.exit_code();
            if cli.json {
                let envelope = outcome.envelope(TOOL);
                CliOutput {
                    exit_code,
                    stdout: serde_json::to_string_pretty(&envelope).unwrap_or_else(|_| "{}".to_string()),
                    stderr: String::new(),
                }
            } else {
                CliOutput {
                    exit_code,
                    stdout: render_text(&outcome),
                    stderr: String::new(),
                }
            }
        }
        Err(err) => {
            let exit_code = err.exit_code();
            if cli.json {
                let envelope = Outcome::error_envelope(TOOL, &err);
                CliOutput {
                    exit_code,
                    stdout: serde_json::to_string_pretty(&envelope).unwrap_or_else(|_| "{}".to_string()),
                    stderr: String::new(),
                }
            } else {
                CliOutput {
                    exit_code,
                    stdout: String::new(),
                    stderr: format!("error: {}", err.message()),
                }
            }
        }
    }
}

impl Cli {
    /// 若为 `check` 子命令，提取当前检查项。
    #[must_use]
    pub fn check_what(&self) -> Option<CheckWhat> {
        match &self.command {
            Command::Check { what } => Some(*what),
            _ => None,
        }
    }

    /// 若为 `termbase` 子命令，提取其子命令。
    #[must_use]
    pub fn termbase_what(&self) -> Option<TermbaseWhat> {
        match &self.command {
            Command::Termbase { what } => Some(what.clone()),
            _ => None,
        }
    }

    /// 若为 `tei` 子命令，提取其子命令。
    #[must_use]
    pub fn tei_what(&self) -> Option<&crate::tei::TeiWhat> {
        match &self.command {
            Command::Tei { what } => Some(what),
            _ => None,
        }
    }

    /// 若为 `rounds` 子命令，提取其子命令。
    #[must_use]
    pub fn rounds_what(&self) -> Option<&crate::rounds::RoundsWhat> {
        match &self.command {
            Command::Rounds { what } => Some(what),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_all_check_subcommands() {
        for (arg, expected) in [
            ("sources", CheckWhat::Sources),
            ("summary", CheckWhat::Summary),
            ("quotes", CheckWhat::Quotes),
            ("doc-size", CheckWhat::DocSize),
            ("junk", CheckWhat::Junk),
            ("pages", CheckWhat::Pages),
            ("transcription", CheckWhat::Transcription),
            ("toolchain", CheckWhat::Toolchain),
            ("subagent-policy", CheckWhat::SubagentPolicy),
            ("all", CheckWhat::All),
            ("repo", CheckWhat::Repo),
        ] {
            let cli = Cli::try_parse_from(["thorndike", "check", arg]).unwrap();
            assert_eq!(cli.check_what(), Some(expected));
            assert!(!cli.json);
        }
    }

    #[test]
    fn parse_termbase_subcommands() {
        let cli = Cli::try_parse_from(["thorndike", "termbase", "check"]).unwrap();
        assert_eq!(cli.check_what(), None);
        assert_eq!(cli.termbase_what(), Some(TermbaseWhat::Check));
        let cli = Cli::try_parse_from(["thorndike", "termbase", "render"]).unwrap();
        assert_eq!(cli.termbase_what(), Some(TermbaseWhat::Render));
    }

    #[test]
    fn parse_content_subcommand() {
        let cli = Cli::try_parse_from(["thorndike", "content", "check", "--volume", "1"]).unwrap();
        assert!(matches!(
            cli.command,
            Command::Content {
                what: crate::content::ContentWhat::Check { volume: Some(1) }
            }
        ));
        let cli = Cli::try_parse_from(["thorndike", "content", "check"]).unwrap();
        assert!(matches!(
            cli.command,
            Command::Content {
                what: crate::content::ContentWhat::Check { volume: None }
            }
        ));
    }

    #[test]
    fn parse_global_flags() {
        let cli = Cli::try_parse_from(["thorndike", "--json", "--root", "x", "check", "sources"]).unwrap();
        assert!(cli.json);
        assert_eq!(cli.root, PathBuf::from("x"));
    }

    #[test]
    fn parse_tei_subcommands() {
        let cli = Cli::try_parse_from(["thorndike", "tei", "check", "a.xml"]).unwrap();
        assert_eq!(cli.check_what(), None);
        assert_eq!(
            cli.tei_what(),
            Some(&crate::tei::TeiWhat::Check {
                file: PathBuf::from("a.xml")
            })
        );
        let cli = Cli::try_parse_from(["thorndike", "tei", "project", "a.xml", "--out", "b.jsonl"]).unwrap();
        assert_eq!(
            cli.tei_what(),
            Some(&crate::tei::TeiWhat::Project {
                file: PathBuf::from("a.xml"),
                out: PathBuf::from("b.jsonl")
            })
        );
    }

    #[test]
    fn render_text_includes_fail_and_findings() {
        let mut outcome = Outcome::new(serde_json::json!({}));
        outcome.err("E_X", "boom");
        outcome.warn("W_X", "careful");
        let text = render_text(&outcome);
        assert!(text.starts_with("fail"));
        assert!(text.contains("error [E_X]: boom"));
        assert!(text.contains("warn  [W_X]: careful"));
    }
    #[test]
    fn execute_missing_root_renders_json_and_text_errors() {
        let json_cli =
            Cli::try_parse_from(["thorndike", "--json", "--root", "no-such-root", "check", "summary"]).unwrap();
        let json_out = execute(&json_cli);
        assert_eq!(json_out.exit_code, 2);
        assert!(json_out.stderr.is_empty());
        let value: Value = serde_json::from_str(&json_out.stdout).unwrap();
        assert_eq!(value["exit_code"], 2);
        assert_eq!(value["errors"][0]["code"], "E_INPUT");

        let text_cli = Cli::try_parse_from(["thorndike", "--root", "no-such-root", "check", "summary"]).unwrap();
        let text_out = execute(&text_cli);
        assert_eq!(text_out.exit_code, 2);
        assert!(text_out.stdout.is_empty());
        assert!(text_out.stderr.starts_with("error: "));
    }
}
