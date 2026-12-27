//! # thorndike-core
//!
//! 《A History of Magic and Experimental Science》中译项目的只读检查内核。
//!
//! * [`checks`]：底本哈希、目录 H1、引号体例、文档体积、根目录白名单、
//!   页码脚注配对与原文转写/版式台账检查。
//! * [`outcome`]：统一的结果、发现与 JSON 信封模型。
//! * [`cli`]：`clap` 命令面与文本渲染；二进制入口仅作薄壳。
//! * [`witness`]：PDF 文本层的抽取、剥离、流式投影与登记校验（001-K1）。
//! * [`wm`]：扫描件水印的文件层清洗与复算（084-W／ADR-0155）。
//!
//! 约束：crate 级 `#![forbid(unsafe_code)]`；检查器只读，不写入仓库。

#![forbid(unsafe_code)]
#![warn(missing_docs)]

pub mod checks;
pub mod cli;
pub mod content;
pub mod errata;
pub mod fb2;
pub mod outcome;
pub mod rounds;
pub mod tei;
pub mod termbase;
pub mod util;
pub mod witness;
pub mod wm;

use std::path::Path;

pub use cli::{CheckWhat, Cli};
pub use outcome::{AppError, Finding, Outcome};

/// 以指定检查项对 `root` 执行检查。
pub fn check(what: CheckWhat, root: &Path) -> Result<Outcome, AppError> {
    cli::run(what, root)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn check_wrapper_delegates_to_cli() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
        assert!(check(CheckWhat::Summary, root).unwrap().is_ok());
        let err = check(CheckWhat::Summary, Path::new("definitely-missing-root")).unwrap_err();
        assert_eq!(err.exit_code(), 2);
    }
}
