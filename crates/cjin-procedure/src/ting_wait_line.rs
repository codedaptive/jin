use crate::ting_wait_parts::TING_WAIT_PARTS;

pub(crate) fn ting_wait_line(top: &std::path::Path, state: Option<&str>) -> String {
    let [start, said, end] = TING_WAIT_PARTS;
    format!("{start}{}{said}{}{end}", top.display(), state.unwrap_or("no state"))
}
