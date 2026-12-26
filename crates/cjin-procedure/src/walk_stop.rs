use crate::attempt_state::AttemptState;
use crate::wide_reason::TING;
use crate::World;
use cjin_report::Report;
use cjin_runner::{RunFault, StopKind};

pub(crate) fn walk_stop(
    world: &World, state: &mut AttemptState, error: RunFault, mut cut: crate::listing_cut::ListingCut, wait_cut: Option<String>,
    report: &mut Report,
) -> Result<(), RunFault> {
    report.total_unknown = true;
    if let Some(end) = cut.end.take() {
        let wait = wait_cut.as_deref().map(|wait| wait.strip_prefix(TING).unwrap_or(wait));
        return crate::cut_ending::cut_ending(world, state, &end, cut, wait, report);
    }
    let RunFault::Stopped(kind @ (StopKind::Ended | StopKind::Refused), text) = error else { return Err(error) };
    report.add_finding(text.strip_prefix(TING).unwrap_or(&text).to_owned());
    if state.proved.launched == 0 && report.ran.is_empty() {
        state.told.get_or_insert((kind, text));
    } else {
        report.stop_kind.insert(cjin_report::StopKind::Told);
    }
    Ok(())
}
