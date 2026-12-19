pub(crate) fn git_failure(what: &str, ended_by_signal: bool, stopped: bool, fault: String) -> String {
    if ended_by_signal && stopped {
        return cjin_runner::told_to_stop(what);
    }
    fault
}
