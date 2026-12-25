use crate::wide_reason::{wide_reason, TING};
use cjin_ting::TingError;

pub(crate) fn ting_error(error: TingError, top: &std::path::Path) -> String {
    format!("{TING}{}", wide_reason(&error, top))
}
