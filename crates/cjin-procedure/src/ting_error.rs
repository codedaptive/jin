use crate::wide_reason::{wide_reason, TING};
use cjin_ting::TingError;

pub(crate) fn ting_error(error: TingError) -> String {
    let reason = wide_reason(&error);
    if cjin_runner::ended_by_stop(&reason) {
        return reason;
    }
    format!("{TING}{reason}")
}
