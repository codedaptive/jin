use crate::{Ended, MetFault, RunFault, StepFault, StopKind};

pub fn version_question(
    ended: Result<Ended, MetFault>, tool: &str, asked: &str, stopped: &str, root: &str, reason: &str,
) -> Result<String, StepFault> {
    let end = ended?;
    if end.fault.is_some() {
        return Err(RunFault::Stopped(StopKind::Bound, crate::cut_text(stopped)).into());
    }
    let Some(status) = end.status else { return end.output(stopped, reason) };
    if status.success() {
        return Ok(end.stdout + &end.stderr);
    }
    let mut cause = crate::exit_cause::exit_cause(&status);
    if let Some(line) = end.stderr.lines().rfind(|line| !line.trim().is_empty()) {
        cause.push_str(": ");
        cause.push_str(line);
    }
    let shown = if root.is_empty() { "the top" } else { root };
    Err(MetFault::new(tool, asked, &format!("{shown}: {cause}"), "tool-failed", end.seen).into())
}

#[cfg(test)]
#[path = "version_question_tests.rs"]
mod tests;
