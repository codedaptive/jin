use crate::{own_group, Ended, Pipes};
use std::process::{Command, Stdio};

pub fn run_bounded(command: &mut Command, end: Option<std::time::Instant>) -> Result<Ended, String> {
    let program = command.get_program().to_string_lossy().into_owned();
    let (limit, bounded) = crate::build_limit(end);
    if let Some(ended) = Ended::too_late(limit, bounded) {
        return Ok(ended);
    }
    let deadline = std::time::Instant::now() + limit;
    let until = end.map_or(deadline, |end| end.min(deadline));
    let mut child = own_group(command).stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn()
        .map_err(|e| format!("{program}: {e}"))?;
    let pipes = Pipes::take(&mut child);
    let waited = crate::wait_stoppable(&mut child, Some(until))?;
    Ok(Ended::from_drained(&program, waited, pipes.drain(), bounded))
}
