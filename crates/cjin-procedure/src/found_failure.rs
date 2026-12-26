use cjin_runner::RunFault;

pub(crate) fn found_failure(result: &Result<(), RunFault>) -> Option<&str> {
    let Err(RunFault::Failed(text)) = result else { return None };
    text.strip_prefix("1:")
}
