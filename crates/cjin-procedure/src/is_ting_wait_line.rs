use crate::ting_wait_parts::TING_WAIT_PARTS;
use crate::wide_reason::TING;

pub(crate) fn is_ting_wait_line(text: &str) -> bool {
    let [start, said, end] = TING_WAIT_PARTS;
    text.strip_prefix(TING)
        .unwrap_or(text)
        .strip_prefix(start)
        .and_then(|rest| rest.split_once(said))
        .is_some_and(|(_, tail)| !tail.contains('\n') && tail.ends_with(end))
}
