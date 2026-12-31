use crate::wide_reason::{wide_reason, TING};
use cjin_runner::{RunFault, StopKind};
use cjin_ting::{NotReady, TingError};

pub(crate) fn ting_error(error: TingError, top: &std::path::Path) -> RunFault {
    let text = format!("{TING}{}", wide_reason(&error, top));
    match error {
        TingError::Stopped(kind, _) | TingError::NotReady(NotReady::Stopped(kind, _, _)) => {
            let kind = match kind {
                cjin_ting::StopKind::Bound => StopKind::Bound,
                cjin_ting::StopKind::Told => StopKind::Ended,
            };
            RunFault::Stopped(kind, text)
        }
        _ => RunFault::Failed(text),
    }
}
