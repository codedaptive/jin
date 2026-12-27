use cjin_runner::{RunFault, StopKind};
use cjin_ting::{NotReady, TingError};
use std::path::Path;

pub(crate) fn ting_refusal(top: &Path, command: &str, error: TingError) -> RunFault {
    let reason = NotReady::from_error(error, cjin_ting_cli::CATCH_UP);
    let top = top.display();
    let fix = match reason {
        NotReady::Stopped(cjin_ting::StopKind::Told, text, _) => return RunFault::Stopped(StopKind::Ended, text),
        NotReady::Stopped(cjin_ting::StopKind::Bound, text, _) => return RunFault::Stopped(StopKind::Bound, text),
        NotReady::Missing => "put ccting on PATH or set CJIN_CCTING to its path".to_string(),
        NotReady::NoIndex => format!("ccting init {top}"),
        NotReady::TooOld(_) => "install Ting 1.0.1 or later".to_string(),
        _ => return RunFault::Failed(format!("4:Ting is not ready for {top}: {reason}. Nothing was written.\n\
            tool fault: ting-not-ready; slower path: {command} once Ting is ready, or a jin.toml written by hand")),
    };
    RunFault::Failed(format!("4:Ting cannot answer for {top}: {reason}. Nothing was written.\n\
        tool fault: no-ting; slower path: {fix}, then {command}; or a jin.toml written by hand"))
}
