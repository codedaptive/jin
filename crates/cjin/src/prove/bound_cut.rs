use cjin_runner::{RunFault, StopKind};

pub(super) fn bound_cut(error: RunFault, launched: usize, saved: bool) -> Result<String, RunFault> {
    let RunFault::Stopped(StopKind::Bound, text) = &error else { return Err(error) };
    let detail = text.split_once(':')
        .filter(|(tag, _)| tag.parse::<u8>().is_ok())
        .map_or(text.as_str(), |(_, detail)| detail);
    let (faults, said): (Vec<&str>, Vec<&str>) = detail.lines().partition(|line| line.starts_with("tool fault:"));
    if saved {
        return if faults.is_empty() { Ok(said.join("\n")) } else { Err(error) };
    }
    let named = std::iter::once(format!("{launched} test runs started, and neither a finished test nor the whole listing of a root was saved."))
        .chain(said.iter().map(|line| (*line).to_owned()))
        .collect::<Vec<_>>()
        .join("\n");
    let no_progress = crate::tool_fault::tool_fault(cjin_cases::NO_PROGRESS, "a longer --within, or none", &named);
    Err(RunFault::Failed(std::iter::once(no_progress.as_str()).chain(faults).collect::<Vec<_>>().join("\n")))
}
