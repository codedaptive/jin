use cjin_cases::ToolFault;
use cjin_ting::{NotReady, TingError};
use std::path::Path;

pub(crate) fn ting_refusal(top: &Path, command: &str, error: TingError) -> String {
    let reason = NotReady::from_error(error, cjin_ting_cli::CATCH_UP);
    let top = top.display();
    let fix = match reason {
        NotReady::Missing => "put ccting on PATH or set CJIN_CCTING to its path".to_string(),
        NotReady::NoIndex => format!("ccting init {top}"),
        NotReady::TooOld(_) => "install Ting 1.0.1 or later".to_string(),
        _ => return ToolFault::new(
            "ting-not-ready", format!("{command} once Ting is ready, or a jin.toml written by hand"),
        ).error(&format!("Ting is not ready for {top}: {reason}. Nothing was written.")),
    };
    ToolFault::new("no-ting", format!("{fix}, then {command}; or a jin.toml written by hand"))
        .error(&format!("Ting cannot answer for {top}: {reason}. Nothing was written."))
}
