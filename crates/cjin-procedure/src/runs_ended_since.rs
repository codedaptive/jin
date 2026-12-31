pub(crate) fn runs_ended_since(baseline: u64) -> usize {
    usize::try_from(cjin_runner::runs_ended().saturating_sub(baseline)).unwrap_or(usize::MAX)
}
