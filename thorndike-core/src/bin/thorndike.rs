#![forbid(unsafe_code)]
//! `thorndike` 可执行入口：解析参数、调用内核、输出并设定退出码。

use clap::Parser;
use std::process::ExitCode;
use thorndike_core::cli::{Cli, execute};

fn main() -> ExitCode {
    let cli = Cli::parse();
    let output = execute(&cli);
    if !output.stdout.is_empty() {
        println!("{}", output.stdout);
    }
    if !output.stderr.is_empty() {
        eprintln!("{}", output.stderr);
    }
    ExitCode::from(output.exit_code)
}
