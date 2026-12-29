use super::told_kept::told_kept;

pub(super) fn error_told(kept: Option<bool>, ended: u64, said: &dyn Fn(usize) -> Option<String>) -> Option<String> {
    told_kept(said(usize::try_from(ended).unwrap_or(usize::MAX)), kept)
}
