use cjin_cases::ToolFault;
use cjin_runner::{passes_through, RunFault};

pub(super) fn metadata_fault(command: &str, result: Result<String, RunFault>) -> Result<serde_json::Value, RunFault> {
    let text = result.map_err(|fault| match fault {
        RunFault::Failed(error) if !passes_through(&error) => {
            RunFault::Failed(format!("1:{command} failed: {}", printed(&error)))
        }
        fault => fault,
    })?;
    serde_json::from_str(&text)
        .map_err(|error| RunFault::Failed(ToolFault::internal().error(&format!("cargo: {command}: {error}"))))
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
