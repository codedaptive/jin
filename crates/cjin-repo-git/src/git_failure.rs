use crate::failure_reason::failure_reason;
use cjin_runner::GitRun;

pub(crate) fn git_failure(what: &str, args: &[&str], stopped: bool, run: &GitRun) -> Option<String> {
    if stopped {
        return Some(cjin_runner::told_to_stop(what));
    }
    if !run.status.success() {
        return Some(format!("{what}: {}", failure_reason(args, run)));
    }
    None
}
