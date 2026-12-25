use crate::ting_wait_line::{WAIT_END, WAIT_START};
use crate::wide_reason::TING;

pub(crate) fn is_ting_wait_line(text: &str) -> bool {
    text.strip_prefix(TING).unwrap_or(text).starts_with(WAIT_START) && text.ends_with(WAIT_END)
}
