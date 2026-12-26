use super::told_kept::told_kept;

pub(super) fn error_told(
    error: &str, lost: bool, ended: usize, said: &dyn Fn(usize) -> Option<String>,
) -> Option<String> {
    told_kept(said(ended), ended, !lost && !crate::save_failed::save_failed(error))
}
