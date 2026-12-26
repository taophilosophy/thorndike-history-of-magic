//! `check toolchain`：工具链铁律门禁（ADR-0156）——全仓 LLVM 原生、淘汰 MSVC 通道、禁 GNU。
//!
//! 判定面（只看可执行配置与命令；注释行与行内 `#` 注释放过）：
//!
//! 1. 活体宿主：`rustc -vV` 的 `host` 三元组须属 LLVM 原生宿主集（Windows 为
//!    `*-windows-gnullvm`，Linux 为 `*-linux-gnu`／`*-linux-musl`，macOS 为 `*-apple-darwin`）；
//!    `*-windows-msvc`（MSVC 通道）与 `*-windows-gnu`（MinGW GNU 工具链）即红。
//! 2. `.cargo/config.toml`：不得出现 `windows-msvc`／`windows-gnu` 目标段；gnullvm 与
//!    linux-gnu 目标段的链接器、C 编译器、归档器与 CMake 生成器须为 LLVM 系；可执行配置中
//!    不得出现无歧义的 MSVC／GNU 工具名。**库不是工具链**：取值为路径（含分隔符）的赋值
//!    是载荷目录标识，其中的三元组不计违例。
//! 3. `.github/workflows/*.yml`：action 须钉 40 位提交 SHA；工具链安装／选择不得引用
//!    msvc／gnu 宿主；工作流须以 pwsh 为默认 shell；`run:` 脚本里不得调用 MSVC／GNU 工具
//!    （GNU coreutils 的别名在 pwsh 下是内建命令，故仅在非 pwsh 时计违例）。
//! 4. `rust-toolchain.toml`：`channel` 须为滚动 `stable`，组件须含 rustfmt／clippy／llvm-tools。
//! 5. `deny.toml`：不得出现 `windows-msvc`／`windows-gnu` 三元组与 MSVC／GNU 工具名。
//!
//! 防复活：单元测试含植入样本（msvc 目标段、msvc 工具链名、GNU 构建工具、未钉 SHA 的
//! action 必须被抓到；注释样本、载荷路径与 gnullvm 配置必须放过）。

use std::collections::BTreeSet;
use std::path::Path;
use std::process::Command;

use serde_json::json;

use crate::outcome::{AppError, Outcome};
use crate::util::rel;

/// 无歧义的 MSVC／GNU 工具名：出现在任何可执行配置即违例（库名、路径段不会撞上）。
/// `clang-cl` 与 `lld-link` 属 LLVM，但服务的是 MSVC 通道，一并淘汰。
const MSVC_GNU_PROGRAMS: &[&str] = &[
    "cl.exe",
    "link.exe",
    "lib.exe",
    "msbuild",
    "nmake",
    "vcvarsall",
    "vcvars64",
    "dumpbin",
    "clang-cl",
    "lld-link",
    "gcc",
    "g++",
    "binutils",
    "gmake",
    "mingw32-make",
    "gdb",
    "gdbserver",
    "gprof",
    "gcov",
];

/// 带版本号或目标前缀的 GNU 编译器（`gcc-12`、`x86_64-w64-mingw32-g++`）。
const GNU_COMPILER_PREFIXES: &[&str] = &["gcc-", "g++-", "-w64-mingw32-gcc", "-w64-mingw32-g++"];

/// 有歧义的短名（`link`、`lib`、`ar` 等也是普通英文词）：仅在命令位置计违例。
/// 与 [`MSVC_GNU_COMMAND_FAMILIES`] 逐项对齐。
const MSVC_GNU_COMMANDS: &[&str] = &[
    "cl", "link", "lib", "gcc", "g++", "cc", "c++", "ld", "ar", "as", "nm", "strip", "ranlib", "make", "bash", "sh",
    "gdb",
];

/// 与 [`MSVC_GNU_COMMANDS`] 逐项对齐的家族说明。
const MSVC_GNU_COMMAND_FAMILIES: &[&str] = &[
    "MSVC 编译器",
    "MSVC 链接器",
    "MSVC 库管理器",
    "GNU 编译器",
    "GNU 编译器",
    "GNU 编译器",
    "GNU 编译器",
    "GNU 链接器",
    "GNU 归档器",
    "GNU 汇编器",
    "GNU 二进制工具",
    "GNU 二进制工具",
    "GNU 二进制工具",
    "GNU Make",
    "GNU Bash",
    "Unix shell",
    "GDB",
];

/// 外部 GNU 程序（grep／sed／coreutils 一类）：pwsh 下不是内建别名，调用即落到系统 GNU 件。
const GNU_PROGRAMS: &[&str] = &[
    "grep",
    "egrep",
    "fgrep",
    "sed",
    "awk",
    "gawk",
    "find",
    "xargs",
    "wc",
    "cut",
    "tr",
    "uniq",
    "head",
    "tail",
    "sha256sum",
    "shasum",
    "tar",
    "date",
    "env",
    "printf",
    "basename",
    "dirname",
    "touch",
    "chmod",
    "ln",
    "rmdir",
];

/// GNU coreutils 名在 pwsh 下是内建别名（`mkdir`→`New-Item`、`cat`→`Get-Content` 等），
/// 仅在非 pwsh shell 中计违例。
const GNU_SHELL_ALIASES: &[&str] = &["ls", "cp", "mv", "rm", "mkdir", "cat", "sort", "tee"];

/// 一条违例：(行号, 错误码, 说明)；行号 0 表示整份文件。
type Violation = (usize, &'static str, String);

fn violation(line: usize, code: &'static str, message: impl Into<String>) -> Violation {
    (line, code, message.into())
}

/// 取工具名：去引号、去目录、去 `.exe` 后缀、转小写。
fn tool_name(value: &str) -> String {
    let value = value.trim().trim_matches(['"', '\'']);
    let base = value.rsplit(['/', '\\']).next().unwrap_or(value);
    base.strip_suffix(".exe").unwrap_or(base).to_ascii_lowercase()
}

/// LLVM 系 C／C++ 编译器驱动（`clang`、`clang++` 或 llvm-mingw 的带前缀驱动）。
fn is_llvm_compiler(value: &str) -> bool {
    let name = tool_name(value);
    name == "clang"
        || name == "clang++"
        || name.ends_with("-w64-mingw32-clang")
        || name.ends_with("-w64-mingw32-clang++")
}

/// LLVM 系归档器。
fn is_llvm_archiver(value: &str) -> bool {
    tool_name(value) == "llvm-ar"
}

/// 去掉行首与行内 `#` 注释（TOML／YAML 注释），返回可执行代码部分。
fn code_part(line: &str) -> &str {
    let trimmed = line.trim_start();
    if trimmed.starts_with('#') {
        return "";
    }
    match line.find(" #") {
        Some(index) => &line[..index],
        None => line,
    }
}

/// 把文本切成标识符样记号：字母数字与 `+ . - _` 连续为词，其余为分隔。
fn tokens(text: &str) -> impl Iterator<Item = &str> {
    text.split(|ch: char| !(ch.is_ascii_alphanumeric() || matches!(ch, '+' | '.' | '-' | '_')))
        .filter(|token| !token.is_empty() && token.chars().any(|ch| ch.is_ascii_alphanumeric()))
}

/// 判定一个记号是否为无歧义的 MSVC／GNU 工具名；命中时返回其家族名。
fn msvc_gnu_program(token: &str) -> Option<&'static str> {
    let lower = token.to_ascii_lowercase();
    let lower = lower.strip_suffix(".exe").unwrap_or(&lower);
    if let Some(name) = MSVC_GNU_PROGRAMS.iter().find(|name| lower == **name) {
        return Some(name);
    }
    let gnu_prefixed = GNU_COMPILER_PREFIXES.iter().any(|prefix| {
        if let Some(suffix) = prefix.strip_prefix('-') {
            lower.ends_with(&format!("-{suffix}"))
        } else {
            lower.starts_with(prefix)
        }
    });
    gnu_prefixed.then_some("GNU 编译器")
}

/// 判定三元组是否属已淘汰通道；命中时返回 (错误码, 家族说明)。
/// GNU 通道只认词尾，避免把 `windows-gnullvm` 的前缀误判为 `windows-gnu`。
fn retired_triple(triple: &str) -> Option<(&'static str, &'static str)> {
    let lower = triple.to_ascii_lowercase();
    if lower.contains("-windows-msvc") {
        Some(("E_TOOLCHAIN_MSVC_TARGET", "MSVC 目标三元组"))
    } else if lower.ends_with("-windows-gnu") {
        Some(("E_TOOLCHAIN_GNU_TARGET", "GNU 目标三元组"))
    } else {
        None
    }
}

/// 判定宿主三元组是否属 LLVM 原生宿主集；不合规时给出原因。
fn host_issue(host: &str) -> Option<String> {
    let lower = host.to_ascii_lowercase();
    let native = lower.ends_with("-windows-gnullvm")
        || lower.ends_with("-linux-gnu")
        || lower.ends_with("-linux-musl")
        || lower.ends_with("-apple-darwin");
    if native {
        return None;
    }
    let reason = if lower.contains("-windows-msvc") {
        "MSVC 工具链通道（ADR-0156 R2 已淘汰）"
    } else if lower.ends_with("-windows-gnu") {
        "MinGW GNU 工具链（ADR-0156 R1 禁 GNU）"
    } else {
        "不在 LLVM 原生宿主集内"
    };
    Some(format!("{host}：{reason}"))
}

/// 读取 `rustc -vV` 的 `host` 三元组；rustc 不可用或输出异常时返回 `None`。
fn rustc_host() -> Option<String> {
    let output = Command::new("rustc").arg("-vV").output().ok()?;
    if !output.status.success() {
        return None;
    }
    let text = String::from_utf8_lossy(&output.stdout);
    text.lines()
        .find_map(|line| line.strip_prefix("host: "))
        .map(|host| host.trim().to_string())
        .filter(|host| !host.is_empty())
}

/// 取一行脚本里各命令位置的命令名：按 `|`、`;`、`(`、`)`、`` ` ``、`&` 切段，
/// 去掉前导环境赋值与 `sudo`／`env` 包装，取首个词并转小写。
/// 前导赋值若把工具名赋给变量（`CC=gcc cargo build`），该工具名一并作为命令名返回。
fn command_names(line: &str) -> Vec<String> {
    let mut names = Vec::new();
    for segment in line.split(['|', ';', '(', ')', '`', '&']) {
        let mut words = segment.split_whitespace().peekable();
        while let Some(word) = words.peek().copied() {
            let assignment = !word.starts_with(['-', '$', '@']) && word.contains('=');
            let wrapper = word.eq_ignore_ascii_case("sudo") || word.eq_ignore_ascii_case("env");
            if !assignment && !wrapper {
                break;
            }
            if let Some((_, value)) = word.split_once('=') {
                let tool = tool_name(value);
                if MSVC_GNU_COMMANDS.contains(&tool.as_str()) || GNU_PROGRAMS.contains(&tool.as_str()) {
                    names.push(tool);
                }
            }
            words.next();
        }
        if let Some(name) = words.next() {
            let name = name
                .trim_start_matches(['$', '@', '{', '"', '\''])
                .trim_matches(['"', '\'', '{', '}']);
            if !name.is_empty() && !name.starts_with(['-', '#']) && !name.contains('=') {
                names.push(name.to_ascii_lowercase());
            }
        }
    }
    names
}

/// 判定命令名是否违例：返回 (家族说明, 是否仅非 pwsh shell 计违例)。
fn command_issue(name: &str) -> Option<(&'static str, bool)> {
    if let Some(index) = MSVC_GNU_COMMANDS.iter().position(|candidate| *candidate == name) {
        return Some((MSVC_GNU_COMMAND_FAMILIES[index], false));
    }
    if GNU_PROGRAMS.contains(&name) {
        return Some(("GNU 程序", false));
    }
    GNU_SHELL_ALIASES.contains(&name).then_some(("GNU coreutils", true))
}

/// 返回一行命令文本里的违例命令／工具：(名称, 家族, 是否仅非 pwsh shell 计违例)。
/// 记号层面抓无歧义工具名（含 `apt-get install binutils` 这类安装），命令位置抓短名。
fn command_violations(code: &str) -> Vec<(String, &'static str, bool)> {
    let mut found = Vec::new();
    let mut seen = BTreeSet::new();
    for token in tokens(code) {
        let lower = token.to_ascii_lowercase();
        if let Some(family) = msvc_gnu_program(&lower)
            && seen.insert(lower.clone())
        {
            found.push((lower, family, false));
        }
    }
    for name in command_names(code) {
        if let Some((family, shell_only)) = command_issue(&name)
            && seen.insert(name.clone())
        {
            found.push((name, family, shell_only));
        }
    }
    found
}

/// 是否为指定 C 工具链取值的 `[env]` 键。
fn is_compiler_key(key: &str) -> bool {
    key.starts_with("CC_") || key.starts_with("CXX_") || key.starts_with("AS_") || key.starts_with("AR_")
}

/// 扫描 `.cargo/config.toml` 文本，返回违例列表。
fn scan_cargo_config(text: &str) -> Vec<Violation> {
    let mut found = Vec::new();
    let mut section = String::new();
    let mut gnullvm_linker = false;
    let mut linux_linker = false;
    let mut cmake_generator = false;
    for (index, raw) in text.lines().enumerate() {
        let line = index + 1;
        let code = code_part(raw);
        let trimmed = code.trim();
        if trimmed.is_empty() {
            continue;
        }
        if trimmed.starts_with('[') {
            section = trimmed.trim_matches(['[', ']']).trim().to_string();
            if let Some((kind, family)) = retired_triple(&section) {
                found.push(violation(line, kind, format!("{family}：{trimmed}")));
            }
            continue;
        }
        let assignment = trimmed
            .split_once('=')
            .map(|(key, value)| (key.trim(), value.trim().trim_matches(['"', '\''])));
        let compiler_assignment = assignment.is_some_and(|(key, _)| section == "env" && is_compiler_key(key));
        let payload_path = assignment.is_some_and(|(_, value)| value.contains(['/', '\\']));
        for token in tokens(code) {
            if !payload_path && let Some((kind, family)) = retired_triple(token) {
                found.push(violation(line, kind, format!("{family}：{trimmed}")));
            }
            if !compiler_assignment && let Some(family) = msvc_gnu_program(token) {
                found.push(violation(
                    line,
                    "E_TOOLCHAIN_TOOL",
                    format!("MSVC／GNU 工具 `{family}`：{trimmed}"),
                ));
            }
        }
        let Some((key, value)) = assignment else {
            continue;
        };
        match section.as_str() {
            "target.x86_64-pc-windows-gnullvm" | "target.aarch64-pc-windows-gnullvm" => {
                if key == "linker" && value.ends_with("-w64-mingw32-clang") {
                    gnullvm_linker = true;
                }
            }
            "target.x86_64-unknown-linux-gnu" => {
                if key == "linker" {
                    if tool_name(value) == "clang" {
                        linux_linker = true;
                    } else {
                        found.push(violation(
                            line,
                            "E_TOOLCHAIN_LINKER",
                            format!("Linux 链接驱动须为 LLVM clang（不得取 cc／gcc／ld）：{value}"),
                        ));
                    }
                }
                if key == "rustflags" && value.contains("linker-features=-lld") {
                    found.push(violation(
                        line,
                        "E_TOOLCHAIN_LINKER",
                        format!("不得以 `-C linker-features=-lld` 退回 GNU ld：{value}"),
                    ));
                }
            }
            "env" => {
                if is_compiler_key(key) && !key.starts_with("AR_") && !is_llvm_compiler(value) {
                    found.push(violation(
                        line,
                        "E_TOOLCHAIN_C_COMPILER",
                        format!("{key} 须为 LLVM 系编译器（clang／clang++ 或 llvm-mingw 带前缀驱动）：{value}"),
                    ));
                }
                if key.starts_with("AR_") && !is_llvm_archiver(value) {
                    found.push(violation(
                        line,
                        "E_TOOLCHAIN_C_COMPILER",
                        format!("{key} 须为 llvm-ar：{value}"),
                    ));
                }
                if key == "CMAKE_GENERATOR" {
                    cmake_generator = value == "Ninja";
                }
            }
            _ => {}
        }
    }
    if !gnullvm_linker {
        found.push(violation(
            0,
            "E_TOOLCHAIN_LINKER",
            "缺 `[target.*-windows-gnullvm] linker`，须显式取 llvm-mingw 驱动 `*-w64-mingw32-clang`",
        ));
    }
    if !linux_linker {
        found.push(violation(
            0,
            "E_TOOLCHAIN_LINKER",
            "缺 `[target.x86_64-unknown-linux-gnu] linker = \"clang\"`（rustc 默认经该驱动用 lld）",
        ));
    }
    if !cmake_generator {
        found.push(violation(
            0,
            "E_TOOLCHAIN_CMAKE",
            "缺 `[env] CMAKE_GENERATOR = \"Ninja\"`（不得落回 GNU Make 或 MSBuild）",
        ));
    }
    found
}

/// 扫描 `rust-toolchain.toml` 文本，返回违例列表。
fn scan_toolchain_toml(text: &str) -> Vec<Violation> {
    let mut found = Vec::new();
    let mut channel = None;
    let mut components: Vec<String> = Vec::new();
    for (index, raw) in text.lines().enumerate() {
        let line = index + 1;
        let code = code_part(raw);
        let trimmed = code.trim();
        if trimmed.is_empty() {
            continue;
        }
        for token in tokens(code) {
            if let Some((kind, family)) = retired_triple(token) {
                found.push(violation(line, kind, format!("{family}：{trimmed}")));
            }
        }
        if let Some((key, value)) = trimmed.split_once('=') {
            let key = key.trim();
            let value = value.trim();
            if key == "channel" {
                channel = Some(value.trim_matches('"').to_string());
            }
            if key == "components" {
                components = value
                    .split([',', '[', ']'])
                    .map(|item| item.trim().trim_matches('"'))
                    .filter(|item| !item.is_empty())
                    .map(str::to_string)
                    .collect();
            }
        }
    }
    match channel.as_deref() {
        Some("stable") => {}
        Some(other) => found.push(violation(
            0,
            "E_TOOLCHAIN_CHANNEL",
            format!("channel 须为滚动 `stable`（ADR-0109），现为 `{other}`"),
        )),
        None => found.push(violation(0, "E_TOOLCHAIN_CHANNEL", "缺 `channel = \"stable\"`")),
    }
    for required in ["rustfmt", "clippy", "llvm-tools"] {
        if !components.iter().any(|item| item == required) {
            found.push(violation(
                0,
                "E_TOOLCHAIN_COMPONENT",
                format!("components 须含 `{required}`"),
            ));
        }
    }
    found
}

/// 扫描 `deny.toml` 文本，返回违例列表。
fn scan_deny_config(text: &str) -> Vec<Violation> {
    let mut found = Vec::new();
    for (index, raw) in text.lines().enumerate() {
        let line = index + 1;
        let code = code_part(raw);
        let trimmed = code.trim();
        if trimmed.is_empty() {
            continue;
        }
        for token in tokens(code) {
            if let Some((kind, family)) = retired_triple(token) {
                found.push(violation(line, kind, format!("{family}：{trimmed}")));
            }
            if let Some(family) = msvc_gnu_program(token) {
                found.push(violation(
                    line,
                    "E_TOOLCHAIN_TOOL",
                    format!("MSVC／GNU 工具 `{family}`：{trimmed}"),
                ));
            }
        }
    }
    found
}

/// 判定工作流是否声明了 `defaults.run.shell: pwsh`。
fn has_pwsh_default(text: &str) -> bool {
    let mut defaults_indent: Option<usize> = None;
    for raw in text.lines() {
        let code = code_part(raw).trim_start();
        if code.is_empty() {
            continue;
        }
        let indent = raw.len() - raw.trim_start().len();
        if let Some(start) = defaults_indent {
            if indent <= start {
                defaults_indent = None;
            } else if let Some(value) = code.strip_prefix("shell:") {
                let value = value.trim().trim_matches(['"', '\'']);
                if value == "pwsh" || value.starts_with("powershell") {
                    return true;
                }
            }
        }
        if code.trim_end() == "defaults:" {
            defaults_indent = Some(indent);
        }
    }
    false
}

/// 判定 action 引用是否已钉 40 位提交 SHA（`docker://` 与本地 `./` 路径豁免）。
fn is_pinned(reference: &str) -> bool {
    let reference = reference.trim().trim_matches(['"', '\'']);
    if reference.starts_with("docker://") || reference.starts_with("./") {
        return true;
    }
    reference
        .rsplit_once('@')
        .is_some_and(|(_, commit)| commit.len() == 40 && commit.bytes().all(|byte| byte.is_ascii_hexdigit()))
}

/// 判定一行是否在工具链安装／选择语境引用了 msvc／gnu 宿主工具链。
fn is_retired_toolchain_reference(code: &str) -> bool {
    let lower = code.to_ascii_lowercase();
    let context = lower.contains("rustup toolchain install")
        || lower.contains("rustup default")
        || lower.contains("rustup override")
        || lower.contains("default-toolchain")
        || lower.contains("toolchain:")
        || lower.contains("rustup_toolchain");
    context && tokens(code).any(|token| retired_triple(token).is_some())
}

/// 记录 `run:` 脚本行里的违例命令；`pwsh_default` 为真时 GNU coreutils 别名放过。
fn record_commands(found: &mut Vec<Violation>, line: usize, code: &str, pwsh_default: bool, detail: &str) {
    for (name, family, shell_only) in command_violations(code) {
        if shell_only && pwsh_default {
            continue;
        }
        found.push(violation(
            line,
            "E_TOOLCHAIN_TOOL",
            format!("命令 `{name}`（{family}）：{detail}"),
        ));
    }
}

/// 扫描一份工作流文本，返回违例列表。
fn scan_workflow(text: &str) -> Vec<Violation> {
    let mut found = Vec::new();
    let pwsh_default = has_pwsh_default(text);
    let mut run_indent: Option<usize> = None;
    let mut has_run = false;
    for (index, raw) in text.lines().enumerate() {
        let line = index + 1;
        let code = code_part(raw);
        let trimmed = code.trim();
        if trimmed.is_empty() {
            continue;
        }
        let indent = raw.len() - raw.trim_start().len();
        if let Some(run) = run_indent {
            if indent > run {
                record_commands(&mut found, line, code, pwsh_default, trimmed);
                continue;
            }
            run_indent = None;
        }
        let retired_reference = is_retired_toolchain_reference(code);
        for token in tokens(code) {
            if !retired_reference && let Some((kind, family)) = retired_triple(token) {
                found.push(violation(line, kind, format!("{family}：{trimmed}")));
            }
            if let Some(family) = msvc_gnu_program(token) {
                found.push(violation(
                    line,
                    "E_TOOLCHAIN_TOOL",
                    format!("MSVC／GNU 工具 `{family}`：{trimmed}"),
                ));
            }
        }
        if retired_reference {
            found.push(violation(
                line,
                "E_TOOLCHAIN_MSVC_TARGET",
                format!("工具链选择引用已淘汰宿主：{trimmed}"),
            ));
        }
        let item = trimmed.strip_prefix("- ").unwrap_or(trimmed);
        if let Some(reference) = item.strip_prefix("uses:")
            && !is_pinned(reference)
        {
            found.push(violation(
                line,
                "E_ACTION_UNPINNED",
                format!("action 未钉 40 位提交 SHA：{}", reference.trim()),
            ));
        }
        if let Some(value) = item.strip_prefix("shell:") {
            let value = value.trim().trim_matches(['"', '\'']);
            if !value.is_empty() && value != "pwsh" && !value.starts_with("powershell") {
                found.push(violation(
                    line,
                    "E_TOOLCHAIN_SHELL",
                    format!("步骤 shell 须为 pwsh：{value}"),
                ));
            }
        }
        if let Some(rest) = item.strip_prefix("run:") {
            has_run = true;
            let rest = rest.trim();
            if rest.is_empty() || rest.starts_with('|') || rest.starts_with('>') {
                run_indent = Some(indent);
            } else {
                record_commands(&mut found, line, rest, pwsh_default, rest);
            }
        }
    }
    if has_run && !pwsh_default {
        found.push(violation(
            0,
            "E_TOOLCHAIN_SHELL",
            "工作流须声明 `defaults.run.shell: pwsh`（不以 GNU Bash 为默认 shell）",
        ));
    }
    found
}

fn record(outcome: &mut Outcome, path: &str, found: Vec<Violation>) {
    for (line, code, message) in found {
        let location = if line == 0 {
            path.to_string()
        } else {
            format!("{path}:{line}")
        };
        outcome.err(code, format!("{location}: {message}"));
    }
}

fn read(root: &Path, relative: &str) -> Result<String, AppError> {
    let path = root.join(relative);
    std::fs::read_to_string(&path).map_err(|err| AppError::Missing(format!("无法读取 {}: {err}", rel(root, &path))))
}

/// 执行工具链铁律检查。
pub fn check(root: &Path) -> Result<Outcome, AppError> {
    let mut outcome = Outcome::new(json!({"host": null, "workflows": 0}));
    match rustc_host() {
        Some(host) => {
            if let Some(reason) = host_issue(&host) {
                outcome.err("E_TOOLCHAIN_HOST", format!("宿主工具链 {reason}"));
            }
            outcome.data["host"] = json!(host);
        }
        None => outcome.warn(
            "W_TOOLCHAIN_HOST_UNKNOWN",
            "未取得 rustc 宿主三元组（rustc 不可用？），活体宿主判定跳过",
        ),
    }
    if root.join(".cargo/config.toml").is_file() {
        record(
            &mut outcome,
            ".cargo/config.toml",
            scan_cargo_config(&read(root, ".cargo/config.toml")?),
        );
    } else {
        outcome.err(
            "E_TOOLCHAIN_CONFIG",
            "缺 `.cargo/config.toml`：工具链铁律要求显式声明 LLVM 系链接器与 C 编译器",
        );
    }
    record(
        &mut outcome,
        "rust-toolchain.toml",
        scan_toolchain_toml(&read(root, "rust-toolchain.toml")?),
    );
    if root.join("deny.toml").is_file() {
        record(&mut outcome, "deny.toml", scan_deny_config(&read(root, "deny.toml")?));
    }
    let workflows = root.join(".github/workflows");
    let mut paths: Vec<_> = std::fs::read_dir(&workflows)
        .map_err(|err| AppError::Missing(format!("无法读取 {}: {err}", rel(root, &workflows))))?
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .filter(|path| path.extension().is_some_and(|ext| ext == "yml" || ext == "yaml"))
        .collect();
    paths.sort();
    for path in &paths {
        let name = path.file_name().map_or_else(
            || path.display().to_string(),
            |name| name.to_string_lossy().into_owned(),
        );
        let relative = format!(".github/workflows/{name}");
        record(&mut outcome, &relative, scan_workflow(&read(root, &relative)?));
    }
    outcome.data["workflows"] = json!(paths.len());
    outcome.data["violations"] = json!(outcome.errors.len());
    Ok(outcome)
}

#[cfg(test)]
mod tests {
    use super::*;

    const GOOD_CONFIG: &str = r#"
# 注释：不得出现 cl.exe／gcc（注释放过）
[target.x86_64-pc-windows-gnullvm]
linker = "x86_64-w64-mingw32-clang"

[target.x86_64-unknown-linux-gnu]
linker = "clang"

[env]
CC_x86_64_pc_windows_gnullvm = "x86_64-w64-mingw32-clang"
CXX_x86_64_pc_windows_gnullvm = "x86_64-w64-mingw32-clang++"
AR_x86_64_pc_windows_gnullvm = "llvm-ar"
CC_x86_64_unknown_linux_gnu = "clang"
CMAKE_GENERATOR = "Ninja"
"#;

    const GOOD_TOOLCHAIN: &str = r#"
[toolchain]
channel = "stable"
components = ["rustfmt", "clippy", "llvm-tools"]
profile = "minimal"
"#;

    const GOOD_WORKFLOW: &str = r#"
defaults:
  run:
    shell: pwsh
jobs:
  build:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1 # v7.0.1
      - name: Test
        run: |
          cargo test --locked
          mkdir -Force target/llvm-cov | Out-Null
      - run: cargo build --locked
"#;

    fn codes(found: &[Violation]) -> Vec<&'static str> {
        found.iter().map(|(_, code, _)| *code).collect()
    }

    fn fixture_root(tag: &str) -> std::path::PathBuf {
        let root = std::env::temp_dir().join(format!("thorndike-toolchain-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        root
    }

    #[test]
    fn good_config_toolchain_workflow_and_deny_pass() {
        assert!(
            scan_cargo_config(GOOD_CONFIG).is_empty(),
            "{:?}",
            scan_cargo_config(GOOD_CONFIG)
        );
        assert!(scan_toolchain_toml(GOOD_TOOLCHAIN).is_empty());
        assert!(
            scan_workflow(GOOD_WORKFLOW).is_empty(),
            "{:?}",
            scan_workflow(GOOD_WORKFLOW)
        );
        assert!(
            scan_deny_config(
                "targets = [{ triple = \"x86_64-unknown-linux-gnu\" }]\nallow = [\"Apache-2.0 WITH LLVM-exception\"]"
            )
            .is_empty()
        );
    }

    #[test]
    fn host_set_accepts_gnullvm_linux_and_apple_but_rejects_msvc_and_mingw() {
        assert_eq!(host_issue("x86_64-pc-windows-gnullvm"), None);
        assert_eq!(host_issue("x86_64-unknown-linux-gnu"), None);
        assert_eq!(host_issue("aarch64-apple-darwin"), None);
        let msvc = host_issue("x86_64-pc-windows-msvc").unwrap();
        assert!(msvc.contains("MSVC 工具链通道"), "{msvc}");
        let mingw = host_issue("x86_64-pc-windows-gnu").unwrap();
        assert!(mingw.contains("MinGW"), "{mingw}");
        assert!(
            host_issue("x86_64-unknown-none")
                .unwrap()
                .contains("不在 LLVM 原生宿主集内")
        );
    }

    #[test]
    fn retired_triples_map_to_distinct_codes_without_confusing_gnullvm() {
        assert_eq!(
            retired_triple("x86_64-pc-windows-msvc"),
            Some(("E_TOOLCHAIN_MSVC_TARGET", "MSVC 目标三元组"))
        );
        assert_eq!(
            retired_triple("x86_64-pc-windows-gnu"),
            Some(("E_TOOLCHAIN_GNU_TARGET", "GNU 目标三元组"))
        );
        assert_eq!(retired_triple("x86_64-pc-windows-gnullvm"), None);
        assert_eq!(retired_triple("aarch64-pc-windows-gnullvm"), None);
        assert_eq!(retired_triple("x86_64-unknown-linux-gnu"), None);
    }

    #[test]
    fn cargo_config_flags_msvc_target_gnu_compiler_and_wrong_cmake() {
        let text = r#"
[target.x86_64-pc-windows-msvc]
rustflags = ["/Brepro"]
[env]
CC_x86_64_pc_windows_gnullvm = "gcc"
AR_x86_64_unknown_linux_gnu = "ar"
CMAKE_GENERATOR = "Unix Makefiles"
"#;
        let found = scan_cargo_config(text);
        assert_eq!(
            codes(&found),
            vec![
                "E_TOOLCHAIN_MSVC_TARGET",
                "E_TOOLCHAIN_C_COMPILER",
                "E_TOOLCHAIN_C_COMPILER",
                "E_TOOLCHAIN_LINKER",
                "E_TOOLCHAIN_LINKER",
                "E_TOOLCHAIN_CMAKE",
            ],
            "{found:?}"
        );
        assert_eq!(found[0].0, 2, "段头违例须带行号");
        assert!(
            found[1].2.contains("gcc") && found[2].2.contains("llvm-ar"),
            "{found:?}"
        );
    }

    #[test]
    fn cargo_config_flags_unambiguous_tools_but_spares_payload_paths() {
        let text = format!(
            "{GOOD_CONFIG}\n[build]\nrustflags = [\"-C\", \"link-arg=-fuse-ld=lld-link\"]\n# gcc 在注释里放过\n"
        );
        let found = scan_cargo_config(&text);
        assert_eq!(codes(&found), vec!["E_TOOLCHAIN_TOOL"], "{found:?}");
        assert!(found[0].2.contains("lld-link") && found[0].0 > 0);

        // 库不是工具链：载荷目录标识里的三元组不计违例。
        let payload = scan_cargo_config(&format!(
            "{GOOD_CONFIG}\n[env]\nPAYLOAD_DIR = \"vendor/lib/2.0.1/x86_64-pc-windows-msvc\"\n"
        ));
        assert!(payload.is_empty(), "{payload:?}");
        // 非路径取值里的三元组仍是目标配置。
        let target = scan_cargo_config(&format!(
            "{GOOD_CONFIG}\n[build]\ntarget = \"x86_64-pc-windows-msvc\"\n"
        ));
        assert_eq!(codes(&target), vec!["E_TOOLCHAIN_MSVC_TARGET"], "{target:?}");
    }

    #[test]
    fn cargo_config_linux_lane_requires_clang_and_rejects_lld_disable() {
        let found = scan_cargo_config("[target.x86_64-unknown-linux-gnu]\nlinker = \"cc\"\n");
        assert_eq!(
            codes(&found),
            vec![
                "E_TOOLCHAIN_LINKER",
                "E_TOOLCHAIN_LINKER",
                "E_TOOLCHAIN_LINKER",
                "E_TOOLCHAIN_CMAKE"
            ],
            "{found:?}"
        );
        assert!(found[0].2.contains("clang"), "{found:?}");
        let disabled = scan_cargo_config(&format!(
            "{GOOD_CONFIG}\n[target.x86_64-unknown-linux-gnu]\nrustflags = [\"-C\", \"linker-features=-lld\"]\n"
        ));
        assert_eq!(codes(&disabled), vec!["E_TOOLCHAIN_LINKER"], "{disabled:?}");
        assert!(disabled[0].2.contains("-lld"), "{disabled:?}");
    }

    #[test]
    fn cargo_config_requires_every_env_compiler_to_be_llvm() {
        let text = format!(
            "{GOOD_CONFIG}\nCXX_x86_64_unknown_linux_gnu = \"g++\"\nAS_x86_64_pc_windows_gnullvm = \"clang-cl\"\nCFLAGS_x = \"-O2\"\n"
        );
        let found = scan_cargo_config(&text);
        assert_eq!(
            codes(&found),
            vec!["E_TOOLCHAIN_C_COMPILER", "E_TOOLCHAIN_C_COMPILER"],
            "{found:?}"
        );
    }

    #[test]
    fn toolchain_toml_requires_rolling_stable_and_llvm_tools() {
        let found = scan_toolchain_toml("[toolchain]\nchannel = \"1.101.0\"\ncomponents = [\"rustfmt\"]\n");
        assert_eq!(
            codes(&found),
            vec!["E_TOOLCHAIN_CHANNEL", "E_TOOLCHAIN_COMPONENT", "E_TOOLCHAIN_COMPONENT"]
        );
        assert_eq!(
            codes(&scan_toolchain_toml("[toolchain]\ncomponents = []\n")),
            vec![
                "E_TOOLCHAIN_CHANNEL",
                "E_TOOLCHAIN_COMPONENT",
                "E_TOOLCHAIN_COMPONENT",
                "E_TOOLCHAIN_COMPONENT"
            ]
        );
        let retired = "[toolchain]\nchannel = \"stable\"\ncomponents = [\"rustfmt\", \"clippy\", \"llvm-tools\"]\ntargets = [\"x86_64-pc-windows-msvc\"]\n";
        assert_eq!(codes(&scan_toolchain_toml(retired)), vec!["E_TOOLCHAIN_MSVC_TARGET"]);
    }

    #[test]
    fn deny_config_flags_windows_channels_and_tools() {
        let text = "[graph]\ntargets = [\n  { triple = \"x86_64-pc-windows-msvc\" },\n  { triple = \"x86_64-pc-windows-gnu\" },\n]\n# cl.exe 已淘汰\nx = \"clang-cl\"\n";
        assert_eq!(
            codes(&scan_deny_config(text)),
            vec!["E_TOOLCHAIN_MSVC_TARGET", "E_TOOLCHAIN_GNU_TARGET", "E_TOOLCHAIN_TOOL"]
        );
    }

    #[test]
    fn workflow_flags_unpinned_actions_and_retired_toolchain_reference() {
        let text = "jobs:\n  a:\n    steps:\n      - uses: actions/checkout@v4\n      - uses: dtolnay/rust-toolchain@master\n        with:\n          toolchain: stable-x86_64-pc-windows-msvc\n";
        let found = scan_workflow(text);
        assert_eq!(
            codes(&found),
            vec!["E_ACTION_UNPINNED", "E_ACTION_UNPINNED", "E_TOOLCHAIN_MSVC_TARGET"],
            "{found:?}"
        );
        assert_eq!(found[2].0, 7);
        assert!(found[2].2.contains("已淘汰宿主"));
    }

    #[test]
    fn workflow_without_run_steps_needs_no_shell_default() {
        let text = "on:\n  schedule:\n    - cron: \"0 0 * * 1\"\njobs:\n  a:\n    runs-on: ubuntu-latest\n    steps:\n      - uses: actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1\n";
        assert!(scan_workflow(text).is_empty(), "{:?}", scan_workflow(text));
    }

    #[test]
    fn docker_and_local_actions_are_exempt_from_sha_pin() {
        assert!(is_pinned("docker://alpine:3.20"));
        assert!(is_pinned("./.github/actions/local"));
        assert!(is_pinned("actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1"));
        assert!(!is_pinned("actions/checkout@v7.0.1"));
        assert!(!is_pinned("actions/checkout@3d3c42e5"));
        assert!(!is_pinned("actions/checkout"));
    }

    #[test]
    fn command_violations_catch_toolchain_and_shell_tools() {
        for line in [
            "gcc -O2 a.c",
            "x86_64-w64-mingw32-gcc a.c",
            "CC=gcc cargo build",
            "sudo apt-get install -y binutils",
            "cargo build && ld -shared a.o",
            "echo $(wc -l < f)",
            "cl /nologo a.c",
            "link /OUT:a a.obj",
            "make -j4",
            "bash script.sh",
            "grep -Ev '^en/' f | xargs -r cargo run --",
            "vcvars64 && cargo build",
            "mkdir -p out",
        ] {
            assert!(
                !command_violations(line).is_empty(),
                "未抓到：{line}（{:?}）",
                command_violations(line)
            );
        }
        assert_eq!(command_violations("gcc -O2 a.c").len(), 1, "同一工具不重复上报");
        assert!(command_violations("cargo test --locked").is_empty());
        assert!(command_violations("if ($x) { cargo build }").is_empty());
        assert!(command_violations("$env:Path = \"C:\\\\tools;$env:Path\"").is_empty());
        assert!(command_violations("- name: GNU tools").is_empty());
        assert!(command_violations("PATH=/usr/local/bin:$PATH cargo build --locked").is_empty());
    }

    #[test]
    fn shell_alias_violations_depend_on_pwsh_default() {
        let no_default = "jobs:\n  a:\n    steps:\n      - run: mkdir -p out\n";
        assert_eq!(
            codes(&scan_workflow(no_default)),
            vec!["E_TOOLCHAIN_TOOL", "E_TOOLCHAIN_SHELL"]
        );
        let with_default = "defaults:\n  run:\n    shell: pwsh\njobs:\n  a:\n    runs-on: ubuntu-latest\n    steps:\n      - run: mkdir -Force out | Out-Null\n";
        assert!(
            scan_workflow(with_default).is_empty(),
            "{:?}",
            scan_workflow(with_default)
        );
        let explicit = "defaults:\n  run:\n    shell: pwsh\njobs:\n  a:\n    steps:\n      - shell: bash\n        run: cargo test\n";
        assert_eq!(codes(&scan_workflow(explicit)), vec!["E_TOOLCHAIN_SHELL"]);
        let quoted = "defaults:\n  run:\n    shell: \"pwsh\"\njobs:\n  a:\n    steps:\n      - run: cargo test\n";
        assert!(scan_workflow(quoted).is_empty());
    }

    #[test]
    fn pwsh_does_not_exempt_external_gnu_programs() {
        let text = "defaults:\n  run:\n    shell: pwsh\njobs:\n  a:\n    steps:\n      - run: |\n          $n = (Get-Content f).Count\n          cargo test --locked\n          wc -l < f\n";
        let found = scan_workflow(text);
        assert_eq!(found.len(), 1, "{found:?}");
        assert_eq!((found[0].0, found[0].1), (10, "E_TOOLCHAIN_TOOL"));
        assert!(found[0].2.contains("wc"));
    }

    #[test]
    fn comments_and_inline_notes_are_not_commands() {
        assert_eq!(code_part("x = \"a\" # gcc"), "x = \"a\"");
        assert_eq!(code_part("# [target.x86_64-pc-windows-msvc]"), "");
        assert_eq!(code_part("   # gcc"), "");
        let text = "defaults:\n  run:\n    shell: pwsh\njobs:\n  a:\n    steps:\n      # gcc 在注释里放过\n      - run: |\n          # gcc 在注释里放过\n          cargo build --locked # binutils\n";
        assert!(scan_workflow(text).is_empty(), "{:?}", scan_workflow(text));
        assert_eq!(
            tokens("a-b.c d+e _f ---").collect::<Vec<_>>(),
            vec!["a-b.c", "d+e", "_f"]
        );
    }

    #[test]
    fn tool_names_ignore_quotes_path_and_suffix() {
        assert!(is_llvm_compiler("\"C:\\\\tools\\\\bin\\\\clang.exe\""));
        assert!(is_llvm_compiler("x86_64-w64-mingw32-clang"));
        assert!(is_llvm_compiler("/usr/bin/clang++"));
        assert!(!is_llvm_compiler("gcc"));
        assert!(!is_llvm_compiler("cc"));
        assert!(!is_llvm_compiler("clang-cl"));
        assert!(is_llvm_archiver("llvm-ar"));
        assert!(!is_llvm_archiver("ar"));
        assert!(is_compiler_key("CC_x86_64_unknown_linux_gnu"));
        assert!(!is_compiler_key("CFLAGS_x"));
    }

    #[test]
    fn full_check_on_fixture_root_reports_and_recovers() {
        let root = fixture_root("fixture");
        std::fs::create_dir_all(root.join(".cargo")).unwrap();
        std::fs::create_dir_all(root.join(".github/workflows")).unwrap();
        std::fs::write(root.join(".cargo/config.toml"), GOOD_CONFIG).unwrap();
        std::fs::write(root.join("rust-toolchain.toml"), GOOD_TOOLCHAIN).unwrap();
        std::fs::write(
            root.join("deny.toml"),
            "[advisories]\ndb-urls = [\"https://github.com/rustsec/advisory-db\"]\n",
        )
        .unwrap();
        std::fs::write(root.join(".github/workflows/ci.yml"), GOOD_WORKFLOW).unwrap();
        std::fs::write(root.join(".github/workflows/notes.txt"), "not a workflow\n").unwrap();
        let outcome = check(&root).unwrap();
        let host_errors = outcome
            .errors
            .iter()
            .filter(|finding| finding.code == "E_TOOLCHAIN_HOST")
            .count();
        let others: Vec<&str> = outcome
            .errors
            .iter()
            .filter(|finding| finding.code != "E_TOOLCHAIN_HOST")
            .map(|finding| finding.code.as_str())
            .collect();
        assert!(others.is_empty(), "{others:?}");
        assert_eq!(outcome.data["workflows"], 1);
        assert_eq!(outcome.data["violations"], host_errors);
        assert!(rustc_host().is_some_and(|host| !host.is_empty()));

        std::fs::write(
            root.join(".cargo/config.toml"),
            "[target.x86_64-pc-windows-msvc]\nrustflags = [\"/Brepro\"]\n",
        )
        .unwrap();
        let broken = check(&root).unwrap();
        assert!(broken.errors.iter().any(
            |finding| finding.code == "E_TOOLCHAIN_MSVC_TARGET" && finding.message.contains(".cargo/config.toml:1")
        ));
        assert!(broken.errors.iter().any(|finding| finding.code == "E_TOOLCHAIN_LINKER"));

        std::fs::remove_file(root.join(".cargo/config.toml")).unwrap();
        let missing = check(&root).unwrap();
        assert!(
            missing
                .errors
                .iter()
                .any(|finding| finding.code == "E_TOOLCHAIN_CONFIG")
        );
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn missing_inputs_are_missing_input_errors() {
        let root = fixture_root("empty");
        std::fs::create_dir_all(&root).unwrap();
        assert_eq!(check(&root).unwrap_err().exit_code(), 2);
        let _ = std::fs::remove_dir_all(&root);

        let root = fixture_root("no-workflows");
        std::fs::create_dir_all(root.join(".cargo")).unwrap();
        std::fs::write(root.join(".cargo/config.toml"), GOOD_CONFIG).unwrap();
        std::fs::write(root.join("rust-toolchain.toml"), GOOD_TOOLCHAIN).unwrap();
        assert_eq!(check(&root).unwrap_err().exit_code(), 2);
        let _ = std::fs::remove_dir_all(&root);
    }
}
