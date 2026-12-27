use crate::{
    exit_one::exit_one, found_failure::found_failure, is_ting_wait_line::is_ting_wait_line,
    late_store::late_store, launch_stop::launch_stop, no_progress_met::no_progress_met,
    probe_store::probe_store, restart_report::restart_report, result_stop::result_stop, saved_work::saved_work,
    stop_kept::stop_kept, store_leaves_ending::store_leaves_ending, store_ready::store_ready,
    store_ready_fault::store_ready_fault, unkept_ending::unkept_ending, Ask, BoundedRows, Proved, PruneContext, World,
};
use cjin_cases::{push_prune_not_done, ToolFault, STORE_NOT_READY};
use cjin_discovery::MissingStore;
use cjin_report::{Report, StopKind};
use cjin_runner::{RunFault, StopKind as RunStop};
use cjin_store::History;

pub(crate) fn with_store(
    world: &World, missing: &MissingStore, ask: &Ask, bound: &BoundedRows, runs_from: u64, report: &mut Report,
    mut attempt: impl FnMut(&mut Report, &mut Proved, &mut Vec<String>) -> Result<(), RunFault>,
) -> (Proved, Result<(), RunFault>) {
    let mut retried = false;
    let mut proved = Proved::default();
    let mut unlisted = Vec::new();
    let mut result = attempt(report, &mut proved, &mut unlisted);
    loop {
        let launched = proved.launched != 0 || !report.ran.is_empty();
        let passed_over = matches!(result, Err(RunFault::Stopped(RunStop::PassedOver, _)))
            || (result.is_ok() && report.passed_over);
        let store_first = passed_over && !launched && missing.unusable_reason().is_some() && !missing.read_budget_passed();
        if store_first {
            report.add_fault(crate::store_not_ready::store_not_ready());
        }
        if launched || passed_over {
            launch_stop(report, &result, proved.launched, &unlisted, saved_work(proved.listings_saved, &report.ran));
        }
        if passed_over { result = Ok(()); }
        if launched {
            return (proved, launched_ending(world, missing, ask, report, result));
        }
        let stopped = passed_over || stop_met(report, &result);
        if stopped { probe_store(missing); }
        let Err(error) = store_ready(missing) else { return (proved, result) };
        if !stopped && !retried && missing.read_budget_passed() && open_window(missing, bound) {
            retried = true;
            result = restart_report(report, |report| attempt(report, &mut proved, &mut unlisted));
            continue;
        }
        let (now, end) = (bound.now(), cjin_discovery::work_stopped_at(true));
        let cut = (!stopped && store_only(&result)).then(|| {
            (saved_work(proved.listings_saved, &report.ran), unlisted.as_slice(), crate::runs_ended_since::runs_ended_since(runs_from))
        });
        let leaves_ending = !store_first && if stopped && !retried {
            store_leaves_ending(missing, now, end, report)
        } else {
            late_store(missing, now, end, cut, report)
        };
        prune_slow_store(world, missing, ask, report);
        if !leaves_ending {
            return (proved, if stopped {
                named_with_stop(report, result, &error)
            } else {
                store_ready_fault(missing, report).map_err(RunFault::Failed)
            });
        }
        report.exit = if failed(report, &result) { 1 } else { cjin_report::finish::exit_code(report) };
        stop_kept(report, !report.faults.iter().any(|fault| fault.reason == STORE_NOT_READY));
        return (proved, if cut.is_some() { Ok(()) } else { result });
    }
}

fn launched_ending(
    world: &World, missing: &MissingStore, ask: &Ask, report: &mut Report, result: Result<(), RunFault>,
) -> Result<(), RunFault> {
    let ended = match (missing.unusable_reason(), result) {
        (Some(reason), result) => unkept_ending(report, result, &reason),
        (None, Err(RunFault::Stopped(_, text))) => {
            report.add_finding(text);
            report.exit = cjin_report::finish::exit_code(report);
            Ok(())
        }
        (None, result) => result,
    };
    let kept = missing.unusable_reason().is_none() && !report.faults.iter().any(|fault| fault.reason == STORE_NOT_READY);
    stop_kept(report, kept);
    prune_slow_store(world, missing, ask, report);
    ended
}

fn stop_met(report: &Report, result: &Result<(), RunFault>) -> bool {
    !report.stop_kind.is_empty() || report.stop_line.is_some() || report.exit == 5 || no_progress_met(report)
        || found_failure(result).is_some() || matches!(result, Err(RunFault::Stopped(..)))
}

fn prune_slow_store(world: &World, missing: &MissingStore, ask: &Ask, report: &mut Report) {
    if ask.plan || !missing.read_budget_passed() {
        return;
    }
    if let Ok(prune) = crate::saving_prune(&PruneContext {
        top: world.top, config: world.config, repo: world.repo, runners: world.runners,
    }) {
        if let Err(reason) = missing.prune_after_stop(&prune) {
            push_prune_not_done(&mut report.findings, &reason);
        }
    }
}

fn open_window(missing: &MissingStore, bound: &BoundedRows) -> bool {
    missing.read_window(crate::read_window::window_total(bound.now(), crate::time_left::time_left(cjin_runner::deadline(), std::time::Instant::now())))
}

fn named_with_stop(report: &mut Report, result: Result<(), RunFault>, error: &str) -> Result<(), RunFault> {
    report.add_fault(crate::store_not_ready::store_not_ready());
    let failed = failed(report, &result);
    let store_only = store_only(&result);
    if !store_only {
        if let Some(cause) = ToolFault::cause(error) {
            report.add_finding(cause);
        }
    }
    if let Some(stop) = found_failure(&result)
        .filter(|_| (report.stop_line.is_none() && report.stop_kind.is_empty()) || report.ending_held()) {
        result_stop(report, stop);
    }
    report.exit = if failed { 1 } else { 4 };
    if !store_only {
        return result;
    }
    if !failed && report.ending_held() {
        if let Some(line) = report.stop_line.take() {
            let wait = report.findings.iter()
                .position(|finding| report.stop_kind.contains(&StopKind::Bound) && is_ting_wait_line(finding))
                .map(|at| report.findings.remove(at));
            report.findings.splice(0..0, wait.into_iter().chain([line]));
        }
    }
    Err(RunFault::Failed(error.to_owned()))
}

fn store_only(result: &Result<(), RunFault>) -> bool {
    match result {
        Ok(()) => true,
        Err(RunFault::Failed(text)) => ToolFault::from_text(text).is_some_and(|fault| fault.reason == STORE_NOT_READY),
        Err(RunFault::Stopped(..)) => false,
    }
}

fn failed(report: &Report, result: &Result<(), RunFault>) -> bool {
    exit_one(report)
        || report.stop_kind.iter().any(|kind| kind.is_real())
        || found_failure(result).is_some()
}
