use crate::wide_reason::TING;

pub(crate) fn cause_line(text: &str) -> &str {
    let text = text.trim_start_matches(TING);
    text.strip_prefix("4:").unwrap_or(text).trim_start_matches(TING)
}
