use crate::{own_group, wait_bounded, Ended, Pipes};
use std::process::{Command, Stdio};

pub fn run_bounded(command: &mut Command) -> Result<Ended, String> {
    let program = command.get_program().to_string_lossy().into_owned();
    let (limit, bounded) = crate::build_limit();
    if let Some(ended) = Ended::too_late() {
        return Ok(ended);
    }
    let mut child = own_group(command).stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn()
        .map_err(|e| format!("{program}: {e}"))?;
    let pipes = Pipes::take(&mut child);
    let status = wait_bounded(&mut child, limit)?;
    Ok(Ended::from_drained(&program, status, pipes.drain(), limit, bounded))
}
