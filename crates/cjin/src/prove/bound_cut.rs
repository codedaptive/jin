pub(super) fn bound_cut(error: String, past_bound: bool, launched: bool) -> Result<String, String> {
    let internal = cjin_cases::ToolFault::from_text(&error).is_some_and(|fault| fault == cjin_cases::ToolFault::internal());
    if !past_bound || internal || cjin_runner::ended_by_stop(&error) {
        return Err(error);
    }
    let detail = error.split_once(':')
        .filter(|(tag, _)| tag.parse::<u8>().is_ok())
        .map_or(error.as_str(), |(_, detail)| detail);
    if launched {
        Ok(detail.lines().filter(|line| !line.starts_with("tool fault:")).collect::<Vec<_>>().join("\n"))
    } else {
        Err(crate::tool_fault::tool_fault("no-progress", "a longer --within, or none", detail))
    }
}
