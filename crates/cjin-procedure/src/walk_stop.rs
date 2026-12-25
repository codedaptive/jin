use crate::attempt_state::AttemptState;
use crate::wide_reason::TING;
use crate::World;
use cjin_report::Report;

pub(crate) fn walk_stop(
    world: &World, state: &mut AttemptState, error: String, mut cut: crate::listing_cut::ListingCut, wait_cut: Option<String>,
    report: &mut Report,
) -> Result<(), String> {
    report.total_unknown = true;
    if let Some(end) = cut.end.take() {
        let wait = wait_cut.as_deref().map(|wait| wait.strip_prefix(TING).unwrap_or(wait));
        return crate::cut_ending::cut_ending(world, state, &end, cut, wait, report);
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
