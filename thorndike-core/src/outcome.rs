//! 结果模型：检查发现、运行结果与错误类型。
//!
//! 所有检查器统一返回 [`Outcome`]；CLI 将其包装为 SEP-CN 约定的 JSON 信封，
//! 退出码遵循：`0` 成功、`1` 判据违例、`2` 输入缺失、`3` 数据或实现错误。

use serde_json::{Value, json};

/// 导致检查无法继续的错误。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AppError {
    /// 必要输入缺失（退出码 2）。
    Missing(String),
    /// 输入数据无效（退出码 3）。
    Data(String),
}

impl AppError {
    /// 对应的进程退出码。
    #[must_use]
    pub fn exit_code(&self) -> u8 {
        match self {
            Self::Missing(_) => 2,
            Self::Data(_) => 3,
        }
    }

    /// 错误信息正文。
    #[must_use]
    pub fn message(&self) -> &str {
        match self {
            Self::Missing(s) | Self::Data(s) => s,
        }
    }
}

impl std::fmt::Display for AppError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.message())
    }
}

impl std::error::Error for AppError {}

/// 单条检查发现（错误或告警）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Finding {
    /// 级别：`error` 或 `warn`。
    pub level: &'static str,
    /// 稳定错误码。
    pub code: String,
    /// 人读说明。
    pub message: String,
}

impl Finding {
    /// 构造错误级发现。
    #[must_use]
    pub fn error(code: &str, message: impl Into<String>) -> Self {
        Self {
            level: "error",
            code: code.to_string(),
            message: message.into(),
        }
    }

    /// 构造告警级发现。
    #[must_use]
    pub fn warn(code: &str, message: impl Into<String>) -> Self {
        Self {
            level: "warn",
            code: code.to_string(),
            message: message.into(),
        }
    }

    /// 转换为 JSON 对象。
    #[must_use]
    pub fn to_json(&self) -> Value {
        json!({"level": self.level, "code": self.code, "message": self.message})
    }
}

/// 一次检查的聚合结果。
#[derive(Debug, Default)]
pub struct Outcome {
    /// 错误列表；非空即判据违例。
    pub errors: Vec<Finding>,
    /// 告警列表；不改变退出码。
    pub warnings: Vec<Finding>,
    /// 结构化统计数据。
    pub data: Value,
}

impl Outcome {
    /// 以给定统计对象创建空结果。
    #[must_use]
    pub fn new(data: Value) -> Self {
        Self {
            errors: Vec::new(),
            warnings: Vec::new(),
            data,
        }
    }

    /// 追加一条错误。
    pub fn err(&mut self, code: &str, message: impl Into<String>) {
        self.errors.push(Finding::error(code, message));
    }

    /// 追加一条告警。
    pub fn warn(&mut self, code: &str, message: impl Into<String>) {
        self.warnings.push(Finding::warn(code, message));
    }

    /// 合并另一结果的全部发现（数据由调用方决定是否合并）。
    pub fn merge(&mut self, other: Self) {
        self.errors.extend(other.errors);
        self.warnings.extend(other.warnings);
    }

    /// 是否无错误。
    #[must_use]
    pub fn is_ok(&self) -> bool {
        self.errors.is_empty()
    }

    /// 判据退出码：无错误为 0，否则为 1。
    #[must_use]
    pub fn exit_code(&self) -> u8 {
        if self.is_ok() { 0 } else { 1 }
    }

    /// 渲染标准 JSON 信封。
    #[must_use]
    pub fn envelope(&self, tool: &str) -> Value {
        let code = self.exit_code();
        json!({
            "tool": tool,
            "ok": self.is_ok(),
            "exit_code": code,
            "warnings": self.warnings.iter().map(Finding::to_json).collect::<Vec<_>>(),
            "errors": self.errors.iter().map(Finding::to_json).collect::<Vec<_>>(),
            "data": self.data,
        })
    }

    /// 渲染输入/数据错误的标准 JSON 信封。
    #[must_use]
    pub fn error_envelope(tool: &str, err: &AppError) -> Value {
        json!({
            "tool": tool,
            "ok": false,
            "exit_code": err.exit_code(),
            "warnings": [],
            "errors": [{"level": "error", "code": "E_INPUT", "message": err.message()}],
            "data": {},
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn app_error_exit_codes() {
        assert_eq!(AppError::Missing(String::new()).exit_code(), 2);
        assert_eq!(AppError::Data(String::new()).exit_code(), 3);
        assert_eq!(AppError::Missing("abc".into()).message(), "abc");
    }

    #[test]
    fn outcome_tracks_errors_and_warnings() {
        let mut outcome = Outcome::new(json!({"k": 1}));
        assert!(outcome.is_ok());
        assert_eq!(outcome.exit_code(), 0);
        outcome.warn("W", "warn");
        assert!(outcome.is_ok());
        outcome.err("E", "err");
        assert!(!outcome.is_ok());
        assert_eq!(outcome.exit_code(), 1);
        let envelope = outcome.envelope("thorndike");
        assert_eq!(envelope["ok"], false);
        assert_eq!(envelope["exit_code"], 1);
        assert_eq!(envelope["warnings"].as_array().unwrap().len(), 1);
        assert_eq!(envelope["errors"][0]["code"], "E");
    }

    #[test]
    fn outcome_merge_and_error_envelope() {
        let mut a = Outcome::new(json!({}));
        let mut b = Outcome::new(json!({}));
        b.err("E_B", "b");
        b.warn("W_B", "wb");
        a.merge(b);
        assert_eq!(a.errors.len(), 1);
        assert_eq!(a.warnings.len(), 1);
        let envelope = Outcome::error_envelope("thorndike", &AppError::Data("bad".into()));
        assert_eq!(envelope["exit_code"], 3);
        assert_eq!(envelope["errors"][0]["message"], "bad");
    }
}
