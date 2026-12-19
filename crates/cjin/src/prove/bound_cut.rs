pub(super) fn bound_cut(error: String, past_bound: bool) -> String {
    if !past_bound || cjin_runner::ended_by_stop(&error) {
        return error;
    }
    let cause = error.split_once(':')
        .filter(|(tag, _)| tag.parse::<u8>().is_ok())
        .map_or(error.as_str(), |(_, detail)| detail);
    let cause = cause.split_once("\ntool fault:").map_or(cause, |(detail, _)| detail);
    crate::tool_fault::tool_fault("no-progress", "a longer --within, or none", cause)
}
