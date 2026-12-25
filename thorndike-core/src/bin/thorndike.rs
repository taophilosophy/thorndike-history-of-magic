#![forbid(unsafe_code)]
//! `thorndike` 可执行入口：解析参数、调用内核、输出并设定退出码。

use clap::Parser;
use std::io::Write;
use std::process::ExitCode;
use thorndike_core::cli::{Cli, execute};

fn json_requested() -> bool {
    std::env::args_os().any(|arg| arg == "--json")
}

fn write_stream(to_stdout: bool, text: &str) {
    if text.is_empty() {
        return;
    }
    let result = if to_stdout {
        writeln!(std::io::stdout().lock(), "{text}")
    } else {
        writeln!(std::io::stderr().lock(), "{text}")
    };
    match result {
        Ok(()) => {}
        Err(err) if err.kind() == std::io::ErrorKind::BrokenPipe => {}
        Err(err) => {
            // stdout 已断开时退回 stderr 报告，但不再触发 panic（避免退出码 101 越出 0–3 契约）。
            let _ = writeln!(std::io::stderr().lock(), "输出失败：{err}");
        }
    }
}

fn handle_parse_error(err: clap::Error) -> ExitCode {
    use clap::error::ErrorKind;
    let kind = err.kind();
    if matches!(kind, ErrorKind::DisplayHelp | ErrorKind::DisplayVersion) {
        let _ = err.print();
        return ExitCode::SUCCESS;
    }
    let message = err.to_string().trim().to_string();
    if json_requested() {
        let envelope = serde_json::json!({
            "tool": "thorndike",
            "ok": false,
            "exit_code": 3,
            "failure": {"code": "E_DATA", "message": message},
            "warnings": [],
            "errors": [{"level": "error", "code": "E_DATA", "message": message}],
            "data": {},
        });
        let text = serde_json::to_string_pretty(&envelope).unwrap_or_else(|_| "{}".to_string());
        write_stream(true, &text);
    } else {
        write_stream(false, &format!("error: {message}"));
    }
    ExitCode::from(3u8)
}

fn main() -> ExitCode {
    let cli = match Cli::try_parse() {
        Ok(cli) => cli,
        Err(err) => return handle_parse_error(err),
    };
    let output = execute(&cli);
    write_stream(true, &output.stdout);
    write_stream(false, &output.stderr);
    ExitCode::from(output.exit_code)
}
