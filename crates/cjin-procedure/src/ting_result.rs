use crate::attempt::attempt;
use crate::restart_report::restart_report;
use crate::ting_fallback::ting_fallback;
use crate::ting_not_ready::ting_not_ready;
use crate::wide_reason::TING;
use crate::{Ask, BoundedRows, World};
use cjin_cases::ToolFault;
use cjin_discovery::MissingStore;
use cjin_report::{Report, StopKind};
use cjin_runner::{RunFault, StopKind as RunStop};

pub(crate) fn ting_result(
    first: Result<(), RunFault>, world: &World, missing: &MissingStore, bound: &BoundedRows,
    ask: &Ask, report: &mut Report, state: &mut crate::attempt_state::AttemptState,
) -> Result<(), RunFault> {
    let Err(error) = first else { return Ok(()) };
    let Some(reason) = error.message().strip_prefix(TING) else { return Err(error) };
    let launched = state.proved.launched != 0 || !report.ran.is_empty();
    let saved = if let RunFault::Stopped(kind, _) = &error {
        if *kind == RunStop::Bound {
            state.work.at_bound();
        }
        let told = state.told.is_some() || matches!(kind, RunStop::Ended | RunStop::Refused);
        state.work.settle(state.watch, world, missing, state.proved, report, told)?;
        crate::saved_work::saved_work(state.proved.listings_saved, &report.ran)
    } else {
        false
    };
    match &error {
        RunFault::Stopped(RunStop::Bound, _) => {
            bound_ending(world, state, reason, saved, report);
            Ok(())
        }
        RunFault::Stopped(_, _) => {
            let ended = crate::runs_ended_since::runs_ended_since(state.runs_from);
            crate::stop_ending::stop_ending(StopKind::Told, reason, &[], state.proved.launched, ended, saved, report);
            Ok(())
        }
        _ if launched => ting_stop(report, (ting_not_ready(), Some(format!("Ting not ready: {reason}"))), *state.unlistable)
            .map_err(RunFault::Failed),
        _ if ask.full && !ask.because.is_empty() => {
            report.add_slower_path(cjin_report::SlowerReason::TingNotReady, bound.now());
            report.findings.push("Ting not ready".into());
            restart_report(report, |report| attempt(world, missing, bound, ask, true, report, state))
        }
        _ => ting_stop(report, ting_fallback(reason), *state.unlistable).map_err(RunFault::Failed),
    }
}

fn bound_ending(world: &World, state: &mut crate::attempt_state::AttemptState, reason: &str, saved: bool, report: &mut Report) {
    crate::bound_stop::bound_stop(world, state, reason, state.proved.launched, saved, report);
    for cause in std::mem::take(&mut state.placement_causes) {
        if !report.findings.contains(&cause) {
            report.findings.push(cause);
        }
    }
}

fn ting_stop(report: &mut Report, (not_ready, stop): (ToolFault, Option<String>), unlistable: bool) -> Result<(), String> {
    report.add_fault(not_ready.clone());
    let stop = stop.unwrap_or_default();
    if unlistable {
        return Err(format!("1:{stop}"));
    }
    Err(not_ready.error(&stop))
}
