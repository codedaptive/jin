pub(crate) fn reason_suffix(reason: Option<&cjin_rows::Reason>) -> String {
    reason.map_or_else(String::new, |reason| format!(" ({reason})"))
}
