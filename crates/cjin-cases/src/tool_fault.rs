#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ToolFault {
    pub reason: String,
    pub slower_path: String,
    pub paths: Vec<String>,
}

pub const STORE_NOT_READY: &str = "store-not-ready";
pub const READ_ONLY_REFUSAL: &str = "a write reached a store Jin opened read-only and the store refused it";
pub const NO_PROGRESS: &str = "no-progress";
pub const NO_TEMP_FOLDER: &str = "no-temp-folder";
pub const STORE_NOT_READY_NOT_KEPT: &str = "store not ready, results not kept: ";
pub const STORE_NOT_READY_NOTHING_RUN: &str = "store not ready, nothing run: ";

impl ToolFault {
    pub fn new(reason: impl Into<String>, slower_path: impl Into<String>) -> Self {
        Self { reason: reason.into(), slower_path: slower_path.into(), paths: Vec::new() }
    }

    pub fn internal() -> Self {
        Self::new("internal", "the tests run by their own tool, without Jin")
    }

    pub fn store_not_ready() -> Self {
        Self::new(STORE_NOT_READY, "The same command once the store is ready; if it stays slow, cjin prune first")
    }

    pub fn test_file_missing() -> Self {
        Self::new("test-file-missing", "The same command: the next listing drops a deleted file; if it repeats, report it")
    }

    pub fn listing_incomplete() -> Self {
        Self::new("listing-incomplete", "The same command once the runner lists its tests whole")
    }

    pub fn listing_incomplete_at_init() -> Self {
        Self::new("listing-incomplete", "The same command once the runner lists its tests whole, or the declarations written by hand")
    }

    pub fn line(&self) -> String {
        format!("tool fault: {}; slower path: {}", self.reason, self.slower_path)
    }

    pub fn error(&self, cause: &str) -> String {
        format!("4:{cause}\n{}", self.line())
    }

    pub fn cause(text: &str) -> Option<String> {
        let mut lines = text.lines();
        lines.next_back()?;
        let first = lines.next()?;
        let mut cause = first.strip_prefix("4:").unwrap_or(first).to_owned();
        for line in lines {
            cause.push('\n');
            cause.push_str(line);
        }
        Some(cause)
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
