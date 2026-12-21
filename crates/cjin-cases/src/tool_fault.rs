#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ToolFault {
    pub reason: String,
    pub slower_path: String,
    pub paths: Vec<String>,
}

impl ToolFault {
    pub fn new(reason: impl Into<String>, slower_path: impl Into<String>) -> Self {
        Self { reason: reason.into(), slower_path: slower_path.into(), paths: Vec::new() }
    }

    pub fn internal() -> Self {
        Self::new("internal", "the tests run by their own tool, without Jin")
    }

    pub fn test_file_missing() -> Self {
        Self::new("test-file-missing", "The same command: the next listing drops a deleted file; if it repeats, report it")
    }

    pub fn line(&self) -> String {
        format!("tool fault: {}; slower path: {}", self.reason, self.slower_path)
    }

    pub fn error(&self, cause: &str) -> String {
        format!("4:{cause}\n{}", self.line())
    }

    pub fn from_text(text: &str) -> Option<Self> {
        let last = text.lines().next_back()?;
        let line = last.strip_prefix("4:").unwrap_or(last);
        let (reason, path) = line.strip_prefix("tool fault: ")?.split_once("; slower path: ")?;
        if reason.is_empty() || reason.contains(char::is_whitespace) || path.trim().is_empty() {
            return None;
        }
        Some(Self::new(reason, path))
    }

    pub fn json(&self) -> serde_json::Value {
        let mut fault = serde_json::json!({"reason": self.reason, "slower_path": self.slower_path});
        if !self.paths.is_empty() {
            fault["paths"] = serde_json::json!(self.paths);
        }
        fault
    }
}
