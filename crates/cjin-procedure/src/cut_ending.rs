use crate::attempt_state::AttemptState;
use crate::later_stop::later_stop;
use crate::listing_cut::ListingCut;
use crate::told_line::told_line;
use crate::World;
use cjin_report::{LateFault, Report, StopKind};

pub(crate) fn cut_ending(
    world: &World, state: &mut AttemptState, end: &str, cut: ListingCut, wait: Option<&str>, report: &mut Report,
) -> Result<(), String> {
    let ended = if cjin_runner::ended_by_stop(end) {
        told_ending(world, state, end, &cut, wait, report)
    } else {
        bound_ending(world, state, end, &cut, wait, report);
        Ok(())
    };
    name_late(cut.late, cut.causes, report);
    ended
}

fn name_late(late: Vec<LateFault>, causes: Vec<String>, report: &mut Report) {
    for fault in late {
        report.add_late_fault(fault);
    }
    for cause in causes {
        push_once(report, cause);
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
    if let Some(told) = &cut.later_end {
        later_stop(report, StopKind::Told, told_line(told, state.proved.stopped + 1));
    }
}

fn told_ending(
    world: &World, state: &AttemptState, end: &str, cut: &ListingCut, wait: Option<&str>, report: &mut Report,
) -> Result<(), String> {
    if !report.findings.iter().any(|line| line.ends_with(end)) {
        report.findings.push(end.to_owned());
    }
    if let Some(bound) = cut.later_end.as_deref().or(wait) {
        let roots = crate::unlisted_roots::unlisted_roots(
            &world.config.runners, state.paths, &state.listed, &state.refused, state.call_scope.as_deref(),
        );
        if !report.pending.is_empty() || !roots.is_empty() {
            let line = crate::bound_line::bound_line(bound, &roots, state.proved.launched, true, report);
            push_once(report, line);
        }
    }
    let line = told_line(end, state.proved.stopped + 1);
    let Some((first, later)) = cut.stops.split_first() else {
        later_stop(report, StopKind::Told, line);
        return Ok(());
    };
    push_once(report, line);
    for stop in later {
        push_once(report, stop.strip_prefix("1:").unwrap_or(stop).to_owned());
    }
    Err(first.clone())
}

fn push_once(report: &mut Report, line: String) {
    if !report.findings.contains(&line) {
        report.findings.push(line);
    }
}

#[cfg(test)]
#[path = "cut_ending_tests.rs"]
mod tests;
