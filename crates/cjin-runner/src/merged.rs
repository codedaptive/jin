//! An untraced command whose output and error are read as one, ended by the invocation's one deadline.
use crate::{bounded::too_late, own_group, wait_bounded, Ended, Pipes};
use std::process::{Command, Stdio};

/// `run_bounded` with the command's standard error written into its standard output, in the order it wrote them: a
/// tool that heads each part of its answer on one and writes the part on the other (Cargo's `Doc-tests <lib>` and
/// rustdoc's list). `stdout` holds both; `stderr` is empty. Once the invocation's bound has passed, nothing is started:
/// the command ends at once as stopped by the bound.
pub fn run_bounded_merged(command: &mut Command) -> Result<Ended, String> {
    if let Some(ended) = too_late() {
        return Ok(ended);
    }
    let program = command.get_program().to_string_lossy().into_owned();
    let (limit, bounded) = crate::build_limit();
    let (reader, writer) = std::io::pipe().map_err(|e| format!("{program}: {e}"))?;
    let error = writer.try_clone().map_err(|e| format!("{program}: {e}"))?;
    let started = own_group(command).stdin(Stdio::null()).stdout(writer).stderr(error).spawn();
    command.stdout(Stdio::null()).stderr(Stdio::null());
    let mut child = started.map_err(|e| format!("{program}: {e}"))?;
    let pipes = Pipes::merged(reader);
    let status = wait_bounded(&mut child, limit)?;
    let (stdout, _) = pipes.finish();
    Ok(Ended { status, stdout: String::from_utf8_lossy(&stdout).into_owned(), stderr: String::new(), limit, bounded })
}
