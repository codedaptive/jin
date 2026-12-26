use cjin_runner::RunFault;

pub(crate) fn git_read_error(code: &str, error: RunFault) -> RunFault {
    let RunFault::Failed(text) = &error else { return error };
    if cjin_runner::passes_through(text) && !text.starts_with("1:") {
        return error;
    }
    RunFault::Failed(format!("{code}:{text}"))
}
