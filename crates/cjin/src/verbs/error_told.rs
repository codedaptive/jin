use super::told_kept::told_kept;

pub(super) fn error_told(
    error: &str, lost: bool, ended: usize, wrote: bool, said: &dyn Fn(usize) -> Option<String>,
) -> Option<String> {
    told_kept(said(ended), if wrote { ended } else { 0 }, !lost && !crate::save_failed::save_failed(error))
}
