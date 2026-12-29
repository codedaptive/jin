use crate::attempt_state::AttemptState;
use crate::later_stop::later_stop;
use crate::listing_cut::ListingCut;
use crate::runs_ended_since::runs_ended_since;
use crate::World;
use cjin_report::{told_stop_line, LateFault, Report, StopKind};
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
        RunStop::PassedOver => Err(RunFault::Stopped(RunStop::PassedOver, end.1.clone())),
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
    *state.unlistable |= !cut.stops.is_empty();
    with_listing_stops(&cut.stops, report, |report| {
        let saved = crate::saved_work::saved_work(state.proved.listings_saved, &report.ran);
        crate::bound_stop::bound_stop(world, state, end, state.proved.launched, saved, report);
        if let Some(wait) = wait.filter(|_| !crate::is_ting_wait_line::is_ting_wait_line(end)) {
            crate::name_wait_line::name_wait_line(wait, report);
        }
        if let Some((_, told)) = &cut.later_end {
            report.add_finding(told.clone());
            later_stop(report, StopKind::Told, told_stop_line(runs_ended_since(state.runs_from)));
        }
    });
}

fn with_listing_stops(stops: &[String], report: &mut Report, name_bound: impl FnOnce(&mut Report)) {
    let failures = stops.iter().map(|stop| stop.strip_prefix("1:").unwrap_or(stop));
    for failure in failures.clone() {
        crate::failed_listing_stop::failed_listing_stop(report, failure);
    }
    name_bound(report);
    let mut moved = Vec::new();
    for failure in failures {
        for line in failure.lines() {
            if let Some(at) = report.findings.iter().position(|finding| finding == line) {
                moved.push(report.findings.remove(at));
            }
        }
    }
    report.findings.extend(moved);
}

fn told_ending(
    world: &World, state: &AttemptState, end: &(RunStop, String), cut: &ListingCut, wait: Option<&str>, report: &mut Report,
) -> Result<(), String> {
    let (_, text) = end;
    if !report.findings.iter().any(|line| line.ends_with(text)) {
        report.findings.push(text.clone());
    }
    let mut named_bound = false;
    if let Some(bound) = cut.later_end.as_ref().map(|(_, line)| line.as_str()).or(wait) {
        let roots = crate::unlisted_in_scope::unlisted_in_scope(world, state).unwrap_or_else(|| {
            report.bound_left_unknown = true;
            Vec::new()
        });
        report.add_bound_left(&roots, std::iter::empty());
        named_bound = report.bound_left_work();
        if named_bound {
            report.add_finding(crate::bound_line::bound_line(
                cjin_report::ENDING_STARTS[1], bound, state.proved.launched, false, report,
            ));
        }
    }
    let line = told_stop_line(runs_ended_since(state.runs_from));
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
