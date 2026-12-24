pub(super) fn bound_cut(error: String, launched: usize, saved: bool) -> Result<String, String> {
    let internal = cjin_cases::ToolFault::from_text(&error).is_some_and(|fault| fault == cjin_cases::ToolFault::internal());
    if internal || cjin_runner::ended_by_stop(&error) || !cjin_runner::at_bound(&error) {
        return Err(error);
    }
    let detail = error.split_once(':')
        .filter(|(tag, _)| tag.parse::<u8>().is_ok())
        .map_or(error.as_str(), |(_, detail)| detail);
    let (faults, said): (Vec<&str>, Vec<&str>) = detail.lines().partition(|line| line.starts_with("tool fault:"));
    if saved {
        return if faults.is_empty() { Ok(said.join("\n")) } else { Err(error) };
    }
    let runs = if launched == 1 { "run was" } else { "runs were" };
    let named = std::iter::once(format!("{launched} test {runs} started, but no test result was saved before the bound passed."))
        .chain(said.iter().map(|line| (*line).to_owned()))
        .collect::<Vec<_>>()
        .join("\n");
    let no_progress = crate::tool_fault::tool_fault("no-progress", "a longer --within, or none", &named);
    Err(std::iter::once(no_progress.as_str()).chain(faults).collect::<Vec<_>>().join("\n"))
}
