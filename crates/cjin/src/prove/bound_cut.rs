pub(super) fn bound_cut(error: String, past_bound: bool, launched: bool) -> Result<String, String> {
    if !past_bound || cjin_runner::ended_by_stop(&error) || error.starts_with("1:") {
        return Err(error);
    }
    let detail = error.split_once(':')
        .filter(|(tag, _)| tag.parse::<u8>().is_ok())
        .map_or(error.as_str(), |(_, detail)| detail);
    if !launched {
        return Err(crate::tool_fault::tool_fault(
            "no-progress",
            "a longer --within, or none",
            &super::no_runs_started::no_runs_started(detail),
        ));
    }
    if detail.lines().any(|line| line.starts_with("tool fault:")) {
        return Err(error);
    }
    Ok(detail.to_owned())
}
