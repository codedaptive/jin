use cjin_runner::RunError;

pub(crate) fn tool_fault(e: String) -> RunError {
    RunError::from(
        if e.starts_with("1:") || e.starts_with("4:") || cjin_runner::at_bound(&e) || cjin_runner::ended_by_stop(&e) { e } else { format!("4:{e}") },
    )
}
