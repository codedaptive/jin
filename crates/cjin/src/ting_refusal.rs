use cjin_ting::{NotReady, NotYetWhy, TingError};
use std::path::Path;

pub(crate) fn ting_refusal(top: &Path, command: &str, error: TingError) -> String {
    let top = top.display();
    let not_ready = |reason: String| format!(
        "4:Ting is not ready for {top}: {reason}. Nothing was written.\n\
         tool fault: ting-not-ready; slower path: {command} once Ting is ready, or a jin.toml written by hand"
    );
    let reason = match error {
        TingError::NotFound => NotReady::Missing,
        TingError::NoIndex(_) => NotReady::NoIndex,
        TingError::TooOld(version) => NotReady::TooOld(version),
        TingError::NotYet { why: NotYetWhy::Silent, .. } => NotReady::Silent(cjin_ting_cli::CATCH_UP.as_secs()),
        TingError::NotYet { why, .. } => NotReady::NotYet(why),
        TingError::NotReady(reason) => reason,
        TingError::Other(message) => return not_ready(message),
    };
    let fix = match reason {
        NotReady::Missing => "put ccting on PATH or set CJIN_CCTING to its path".to_string(),
        NotReady::NoIndex => format!("ccting init {top}"),
        NotReady::TooOld(_) => "install Ting 1.0.1 or later".to_string(),
        _ => return not_ready(reason.to_string()),
    };
    format!("4:Ting cannot answer for {top}: {reason}. Nothing was written.\n\
        tool fault: no-ting; slower path: {fix}, then {command}; or a jin.toml written by hand")
}
