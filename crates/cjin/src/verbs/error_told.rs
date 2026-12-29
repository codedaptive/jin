pub(super) fn error_told(kept: Option<bool>, ended: u64, said: &dyn Fn(usize) -> Option<String>) -> Option<String> {
    let line = said(usize::try_from(ended).unwrap_or(usize::MAX))?;
    Some(match kept {
        Some(kept) => cjin_report::kept_line(&line, kept),
        None => line,
    })
}
