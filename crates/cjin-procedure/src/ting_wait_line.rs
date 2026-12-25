use crate::ting_wait_parts::TING_WAIT_PARTS;

pub(crate) fn ting_wait_line(top: &std::path::Path) -> String {
    let [start, end] = TING_WAIT_PARTS;
    format!("{start}{}{end}", top.display())
}
