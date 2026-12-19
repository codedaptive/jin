use crate::{deadline, own_group, wait_stoppable, Ended, Pipes};
use std::path::Path;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

const GIT_DEADLINE: Duration = Duration::from_secs(60);

pub(crate) fn git_call(top: &Path, args: &[&str], answers: &[i32]) -> Result<(i32, String), String> {
    let limit = deadline().map_or(GIT_DEADLINE, |end| end.saturating_duration_since(Instant::now()).min(GIT_DEADLINE));
    let bounded = limit < GIT_DEADLINE;
    let timeout = || {
        let when = if bounded { "the time --within left".to_owned() } else { format!("{} s", limit.as_secs()) };
        fault(args, format!("did not answer within {when}; it was stopped with every process it started"))
    };
    if limit.is_zero() {
        return Err(timeout());
    }
    let mut command = Command::new("git");
    command.arg("-C").arg(top).args(args);
    let mut child = own_group(&mut command).stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn()
        .map_err(|e| fault(args, format!("could not start: {e}")))?;
    let pipes = Pipes::take(&mut child);
    let end = wait_stoppable(&mut child, Some(Instant::now() + limit)).map_err(|e| fault(args, e))?;
    let ended = Ended::from_drained("git", end, pipes.drain(), limit, bounded);
    let status = ended.status.ok_or_else(timeout)?;
    if let Some(code) = status.code().filter(|code| answers.contains(code)) {
        return Ok((code, ended.stdout));
    }
    let exit = status.code().map_or_else(|| status.to_string(), |code| code.to_string());
    let tail = ended.stderr.lines().rev().find(|line| !line.trim().is_empty());
    let detail = tail.map_or_else(String::new, |line| format!(": {line}"));
    Err(fault(args, format!("exited with {exit}{detail}")))
}

fn fault(args: &[&str], why: String) -> String {
    format!("4:git {} {why}. The same command runs once git answers.", args.join(" "))
}
