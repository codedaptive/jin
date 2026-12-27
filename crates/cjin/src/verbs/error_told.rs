use super::told_kept::told_kept;

pub(super) fn error_told(
    error: &str, lost: bool, ended: u64, said: &dyn Fn(usize) -> Option<String>,
) -> Option<String> {
    let ended = usize::try_from(ended).unwrap_or(usize::MAX);
    told_kept(said(ended), ended, !lost && !crate::save_failed::save_failed(error))
}
