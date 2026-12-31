use cjin_cases::ToolFault;
use cjin_runner::{MetFault, RunFault, StepFault};

pub(super) fn metadata_fault(
    command: &str, result: Result<String, StepFault>, top: &std::path::Path, locked: bool, seen: std::time::Instant,
) -> Result<serde_json::Value, StepFault> {
    let text = result.map_err(|fault| match fault {
        StepFault::Run(RunFault::Failed(error)) => super::workspace_fault::workspace_fault(top, locked, &error, seen)
            .unwrap_or_else(|| format!("1:{command} failed: {}", printed(&error)).into()),
        fault => fault,
    })?;
    serde_json::from_str(&text).map_err(|error| StepFault::Tool(MetFault {
        met: std::time::Instant::now(), fault: ToolFault::internal(), cause: format!("cargo: {command}: {error}"),
    }))
}

fn printed(error: &str) -> String {
    let Some((header, tail)) = error.split_once(":\n") else { return error.to_owned() };
    let status = header.rsplit_once(" exited with ").map(|(_, status)| status);
    match (status, tail) {
        (Some(status), "") => status.to_owned(),
        (Some(status), tail) if status.starts_with("signal") => format!("{status}\n{tail}"),
        (None, "") => header.to_owned(),
        (_, tail) => tail.to_owned(),
    }
}
