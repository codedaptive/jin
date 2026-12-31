use cjin_runner::WaitEnd;
use cjin_ting::TingError;
use std::process::ExitStatus;

pub(crate) fn call_end(
    end: Result<WaitEnd, String>,
    stopped: TingError,
    at_end: TingError,
) -> Result<ExitStatus, TingError> {
    match end {
        Ok(WaitEnd::Exited(status)) => Ok(status),
        Ok(WaitEnd::Stopped) => Err(stopped),
        Ok(WaitEnd::Deadline) => Err(at_end),
        Err(message) => Err(TingError::Other(message)),
    }
}
