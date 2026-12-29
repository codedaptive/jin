pub(super) fn worded_stop(line: String, kept: Option<bool>) -> String {
    match kept {
        Some(kept) => cjin_report::kept_line(&line, kept),
        None => line,
    }
}
