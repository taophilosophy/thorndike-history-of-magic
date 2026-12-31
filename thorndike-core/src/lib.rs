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
//! * [`summary`]：由 `baseline/toc.json` 确定性生成三语 `SUMMARY.md`（ADR-0167）。
//! * [`errata`]：全局勘误表的校验、装配与人读渲染（001-I1）。
//!
//! 约束：crate 级 `#![forbid(unsafe_code)]`。**`check` 族只读**；写盘仅限显式的
//! 生成／装配入口（`summary build`（无 `--check`）、`errata render`、`witness extract`、
//! `wm clean` 等），且均为原子写、只写各自声明的产物路径。

#![forbid(unsafe_code)]
#![warn(missing_docs)]
// C-14 分区治理 Tier A（ADR-0175）：非测试代码禁止 `.unwrap()`，新代码改用 `expect` 或显式错误。
#![cfg_attr(not(test), deny(clippy::unwrap_used))]

pub mod checks;
pub mod cli;
pub mod content;
pub mod errata;
pub mod fb2;
pub mod lane;
pub mod lane_guard;
pub mod outcome;
pub mod rounds;
pub mod summary;
pub mod tei;
pub mod termbase;
pub mod termbase_sync;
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
