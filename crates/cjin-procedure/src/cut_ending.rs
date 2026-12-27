use crate::attempt_state::AttemptState;
use crate::later_stop::later_stop;
use crate::listing_cut::ListingCut;
use crate::told_line::told_line;
use crate::World;
use cjin_report::{BoundLeft, LateFault, Report, StopKind};
use cjin_runner::{RunFault, StopKind as RunStop};

pub(crate) fn cut_ending(
    world: &World, state: &mut AttemptState, end: &(RunStop, String), cut: ListingCut, wait: Option<&str>, report: &mut Report,
) -> Result<(), RunFault> {
    let ended = match end.0 {
        RunStop::Bound => {
            bound_ending(world, state, &end.1, &cut, wait, report);
            Ok(())
        }
        RunStop::Ended | RunStop::Refused => told_ending(world, state, end, &cut, wait, report).map_err(RunFault::Failed),
    };
    name_late(cut.late, cut.causes, report);
    ended
}

fn name_late(late: Vec<LateFault>, causes: Vec<String>, report: &mut Report) {
    for fault in late {
        report.add_late_fault(fault);
    }
    for cause in causes {
        report.add_finding(cause);
    }
}

fn bound_ending(world: &World, state: &mut AttemptState, end: &str, cut: &ListingCut, wait: Option<&str>, report: &mut Report) {
    for stop in &cut.stops {
        *state.unlistable = true;
        crate::failed_listing_stop::failed_listing_stop(report, stop.strip_prefix("1:").unwrap_or(stop));
    }
    let saved = state.proved.listings_saved > 0 || !report.ran.is_empty();
    crate::bound_stop::bound_stop(world, state, end, state.proved.launched, saved, report);
    if let Some(wait) = wait.filter(|_| !crate::is_ting_wait_line::is_ting_wait_line(end)) {
        crate::name_wait_line::name_wait_line(wait, report);
    }
    if let Some((kind, told)) = &cut.later_end {
        later_stop(report, StopKind::Told, told_line(told, state.proved.stopped + usize::from(*kind == RunStop::Ended)));
    }
}

fn told_ending(
    world: &World, state: &AttemptState, end: &(RunStop, String), cut: &ListingCut, wait: Option<&str>, report: &mut Report,
) -> Result<(), String> {
    let (kind, text) = end;
    if !report.findings.iter().any(|line| line.ends_with(text)) {
        report.findings.push(text.clone());
    }
    let mut named_bound = false;
    if let Some(bound) = cut.later_end.as_ref().map(|(_, line)| line.as_str()).or(wait) {
        let roots = crate::unlisted_roots::unlisted_roots(
            &world.config.runners, state.paths, &state.listed, &state.refused, state.call_scope.as_deref(),
        );
        report.add_bound_left(&roots, std::iter::empty());
        named_bound = report.bound_left != BoundLeft::default();
        if named_bound {
            let line = crate::bound_line::bound_line(bound, state.proved.launched, true, report);
            report.add_finding(line);
        }
    }
    let line = told_line(text, state.proved.stopped + usize::from(*kind == RunStop::Ended));
    if cut.stops.is_empty() {
        later_stop(report, StopKind::Told, line);
    } else {
        report.stop_kind.insert(StopKind::Told);
        report.add_finding(line);
    }
    if named_bound {
        report.stop_kind.insert(StopKind::Bound);
    }
    let Some((first, later)) = cut.stops.split_first() else { return Ok(()) };
    for stop in later {
        report.add_finding(stop.strip_prefix("1:").unwrap_or(stop).to_owned());
    }
    Err(first.clone())
}

#[cfg(test)]
#[path = "cut_ending_tests.rs"]
mod tests;
