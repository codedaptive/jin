pub(super) fn error_told(kept: Option<bool>, ended: u64, said: &dyn Fn(usize) -> Option<String>) -> Option<String> {
    said(usize::try_from(ended).unwrap_or(usize::MAX)).map(|line| super::worded_stop::worded_stop(line, kept))
}
