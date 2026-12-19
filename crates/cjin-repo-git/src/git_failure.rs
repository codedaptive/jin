pub(crate) fn git_failure(what: &str, stopped: bool, run: &cjin_runner::GitRun) -> Option<String> {
    if stopped {
        return Some(cjin_runner::told_to_stop(what));
    }
    if !run.status.success() {
        return Some(format!("{what}: {}", String::from_utf8_lossy(&run.stderr).trim()));
    }
    None
}
