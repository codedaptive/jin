pub(super) fn bound_cut(error: String, bound_caused: bool, launched: bool) -> Result<String, String> {
    if !bound_caused || cjin_runner::ended_by_stop(&error) {
        return Err(error);
    }
    let detail = error.split_once(':')
        .filter(|(tag, _)| tag.parse::<u8>().is_ok())
        .map_or(error.as_str(), |(_, detail)| detail);
    if launched {
        Ok(detail.to_owned())
    } else {
        Err(crate::tool_fault::tool_fault("no-progress", "a longer --within, or none", detail))
    }
}
