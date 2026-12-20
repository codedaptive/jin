#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ToolFault {
    pub reason: String,
    pub slower_path: String,
    pub paths: Vec<String>,
    pub commands: Vec<String>,
}

impl ToolFault {
    pub fn new(reason: impl Into<String>, slower_path: impl Into<String>) -> Self {
        Self { reason: reason.into(), slower_path: slower_path.into(), paths: Vec::new(), commands: Vec::new() }
    }

    pub fn internal() -> Self {
        Self::new("internal", "the tests run by their own tool, without Jin")
    }

    pub fn line(&self) -> String {
        format!("tool fault: {}; slower path: {}", self.reason, self.slower_path)
    }

    pub fn lines(&self) -> Vec<String> {
        let mut lines: Vec<_> = self.commands.iter().map(|command| format!("command: {command}")).collect();
        lines.extend(self.paths.iter().map(|path| format!("path: {path}")));
        lines.push(self.line());
        lines
    }

    pub fn error(&self, cause: &str) -> String {
        let mut text = String::from("4:");
        for line in cause.split_inclusive('\n') {
            if line.starts_with("command: ") || line.starts_with("path: ") {
                text.push(' ');
            }
            text.push_str(line);
        }
        text.push('\n');
        text.push_str(&self.lines().join("\n"));
        text
    }

    pub fn from_text(text: &str) -> Option<Self> {
        let mut lines = text.lines();
        let last = lines.next_back()?;
        let line = last.strip_prefix("4:").unwrap_or(last);
        let (reason, path) = line.strip_prefix("tool fault: ")?.split_once("; slower path: ")?;
        if reason.is_empty() || reason.contains(char::is_whitespace) || path.trim().is_empty() {
            return None;
        }
        let mut fault = Self::new(reason, path);
        for line in lines.rev() {
            if let Some(command) = line.strip_prefix("command: ") {
                fault.commands.push(command.to_owned());
            } else if let Some(path) = line.strip_prefix("path: ") {
                fault.paths.push(path.to_owned());
            } else {
                break;
            }
        }
        fault.commands.reverse();
        fault.paths.reverse();
        Some(fault)
    }

    pub fn json(&self) -> serde_json::Value {
        let mut fault = serde_json::json!({"reason": self.reason, "slower_path": self.slower_path});
        if !self.paths.is_empty() {
            fault["paths"] = serde_json::json!(self.paths);
        }
        if !self.commands.is_empty() {
            fault["commands"] = serde_json::json!(self.commands);
        }
        fault
    }
}
