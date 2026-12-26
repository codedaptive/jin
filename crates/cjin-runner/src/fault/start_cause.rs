use procio::ProcError;

pub(crate) fn start_cause(error: ProcError) -> (String, &'static str) {
    match error {
        ProcError::NotFound { .. } => ("not installed".into(), "tool-missing"),
        ProcError::Spawn { io, .. } => (io.to_string(), "tool-failed"),
        error @ ProcError::TimedOut { .. } => (error.to_string(), "tool-failed"),
    }
}
