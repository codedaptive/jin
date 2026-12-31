pub(crate) fn failed_look(
    reached: Option<procio::StopCause>, requested: bool, error: String, seen: std::time::Instant,
) -> Result<procio::StopCause, String> {
    match procio::failed_wait(reached, requested, error, seen) {
        procio::Outcome::CouldNotFinish { reason, .. } => Err(reason),
        _ => Ok(reached.unwrap_or(procio::StopCause::Told)),
    }
}

#[cfg(test)]
#[path = "failed_look_tests.rs"]
mod tests;
