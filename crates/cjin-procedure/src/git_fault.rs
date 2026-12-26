use cjin_cases::ToolFault;
use cjin_runner::RunFault;

pub fn git_fault(error: RunFault) -> RunFault {
    let RunFault::Failed(text) = &error else { return error };
    if ToolFault::from_text(text).is_some() {
        return error;
    }
    let cause = text.split_once("; tool fault: git; ").map_or(text.as_str(), |(cause, _)| cause);
    RunFault::Failed(ToolFault::new("git", "the same command once git answers").error(cause.strip_prefix("4:").unwrap_or(cause)))
}
