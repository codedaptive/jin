use cjin_runner::{passes_through, tool_fault_lines};

pub(super) fn metadata_fault(command: &str, result: Result<String, String>) -> Result<serde_json::Value, String> {
    let fault = |cause: &str| tool_fault_lines("cargo", command, cause, "tool-failed");
    let text = match result {
        Ok(text) => text,
        Err(error) if passes_through(&error) => return Err(error),
        Err(error) => return Err(fault(&exit_cause(&error))),
    };
    serde_json::from_str(&text).map_err(|error| fault(&error.to_string()))
}

fn exit_cause(error: &str) -> String {
    let Some((header, tail)) = error.split_once(":\n") else { return error.to_owned() };
    let Some((_, status)) = header.rsplit_once(" exited with ") else { return header.to_owned() };
    let mut cause = format!(
        "exited with {}",
        status.strip_prefix("exit status: ").or_else(|| status.strip_prefix("exit code: ")).unwrap_or(status)
    );
    if let Some(line) = tail.lines().rfind(|line| !line.trim().is_empty()) {
        cause.push_str(": ");
        cause.push_str(line);
    }
    cause
}
