use cjin_cases::ToolFault;

pub(super) fn bound_cut(error: String, past_bound: bool, launched: bool) -> Result<String, String> {
    if !past_bound || cjin_runner::ended_by_stop(&error) || error.starts_with("1:") {
        return Err(error);
    }
    let detail = error.split_once(':')
        .filter(|(tag, _)| tag.parse::<u8>().is_ok())
        .map_or(error.as_str(), |(_, detail)| detail);
    if launched {
        let unsaved = detail.starts_with(super::store_not_ready::STORE_NOT_READY)
            && ToolFault::from_text(&error).is_some_and(|fault| fault.reason == "store-not-ready");
        return if unsaved { Err(error) } else { Ok(detail.to_owned()) };
    }
    let (met, cause): (Vec<&str>, Vec<&str>) = detail.lines().partition(|line| ToolFault::from_text(line).is_some());
    let cut = crate::tool_fault::tool_fault(
        "no-progress",
        "a longer --within, or none",
        &super::no_runs_started::no_runs_started(&cause.join("\n")),
    );
    Err(std::iter::once(cut.as_str()).chain(met).collect::<Vec<_>>().join("\n"))
}
