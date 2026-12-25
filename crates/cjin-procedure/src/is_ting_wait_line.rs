use crate::ting_wait_parts::TING_WAIT_PARTS;
use crate::wide_reason::TING;

pub(crate) fn is_ting_wait_line(text: &str) -> bool {
    let [start, end] = TING_WAIT_PARTS;
    text.strip_prefix(TING).unwrap_or(text).starts_with(start) && text.ends_with(end)
}
