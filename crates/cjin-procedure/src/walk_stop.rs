use crate::attempt_state::AttemptState;
use crate::wide_reason::TING;
use crate::World;
use cjin_report::Report;

pub(crate) fn walk_stop(
    world: &World, state: &mut AttemptState, error: String, listing_bound: Option<String>, report: &mut Report,
) -> Result<(), String> {
    report.total_unknown = true;
    if let Some(bound) = listing_bound {
        if let Some(failure) = error.strip_prefix("1:") {
            *state.unlistable = true;
            crate::failed_listing_stop::failed_listing_stop(report, failure);
        }
        let saved = state.proved.listings_saved > 0 || !report.ran.is_empty();
        crate::bound_stop::bound_stop(world, state, &bound, state.proved.launched, saved, report);
        if !error.starts_with("1:") {
            name_late_fault(&error, report);
        }
        return Ok(());
    }
    if !cjin_runner::ended_by_stop(&error) || cjin_cases::ToolFault::from_text(&error).is_some() {
        return Err(error);
    }
    report.findings.push(error.strip_prefix(TING).unwrap_or(&error).to_owned());
    if state.proved.launched == 0 && report.ran.is_empty() {
        state.told.get_or_insert(error);
    }
    Ok(())
}

pub(crate) fn name_late_fault(error: &str, report: &mut Report) {
    if crate::stopped::stopped(error) {
        return;
    }
    let mut text = error.strip_prefix("4:").unwrap_or(error).to_owned();
    if cjin_cases::ToolFault::from_text(&text).is_none() {
        text = format!("{text}\n{}", cjin_cases::ToolFault::internal().line());
    }
    if !report.findings.contains(&text) {
        report.findings.push(text);
    }
}

#[cfg(test)]
#[path = "walk_stop_tests.rs"]
mod tests;
