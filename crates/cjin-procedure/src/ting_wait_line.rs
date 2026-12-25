pub(crate) const WAIT_START: &str = "the --within bound passed while Jin waited for Ting to be ready for ";
pub(crate) const WAIT_END: &str = "; the wait was stopped.";

pub(crate) fn ting_wait_line(top: &std::path::Path) -> String {
    format!("{WAIT_START}{}{WAIT_END}", top.display())
}
