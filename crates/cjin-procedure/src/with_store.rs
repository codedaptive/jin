use crate::bound_call_line::bound_call_line;
use crate::exit_one::exit_one;
use crate::found_failure::found_failure;
use crate::is_ting_wait_line::is_ting_wait_line;
use crate::late_store::late_store;
use crate::no_progress_met::no_progress_met;
use crate::probe_store::probe_store;
use crate::restart_report::restart_report;
use crate::result_stop::result_stop;
use crate::stop_kept::stop_kept;
use crate::stop_of::stop_of;
use crate::store_leaves_ending::store_leaves_ending;
use crate::store_ready::store_ready;
use crate::store_ready_fault::store_ready_fault;
use crate::unkept_ending::unkept_ending;
use crate::{Ask, BoundedRows, Proved, PruneContext, World};
use cjin_cases::{push_prune_not_done, ToolFault, STORE_NOT_READY};
use cjin_discovery::MissingStore;
use cjin_report::{Report, StopKind};
use cjin_store::History;

pub(crate) fn with_store(
    world: &World, missing: &MissingStore, ask: &Ask, bound: &BoundedRows, report: &mut Report,
    mut attempt: impl FnMut(&mut Report, &mut Proved, &mut Vec<String>) -> Result<(), String>,
) -> (Proved, Result<(), String>) {
    let mut retried = false;
    let mut proved = Proved::default();
    let mut unlisted = Vec::new();
    let mut result = attempt(report, &mut proved, &mut unlisted);
    loop {
        if proved.launched != 0 || !report.ran.is_empty() {
            let ended = launched_ending(world, missing, ask, report, result, proved.launched, &unlisted);
            return (proved, ended);
        }
        let stopped = stop_met(report, &result);
        if stopped {
            probe_store(missing);
        }
        let Err(error) = store_ready(missing) else { return (proved, result) };
        if !stopped && !retried && missing.read_budget_passed() && open_window(missing, bound) {
            retried = true;
            result = restart_report(report, |report| attempt(report, &mut proved, &mut unlisted));
            continue;
        }
        let (now, end) = (bound.now(), crate::stopped_at::stopped_at());
        let cut = (!stopped && store_only(&result)).then_some((proved.listings_saved > 0, unlisted.as_slice()));
        let leaves_ending = if stopped && !retried {
            store_leaves_ending(missing, now, end, report)
        } else {
            late_store(missing, now, end, cut, report)
        };
        prune_slow_store(world, missing, ask, report);
        if !leaves_ending {
            return (proved, if stopped { named_with_stop(report, result, &error) } else { store_ready_fault(missing, report) });
        }
        report.exit = if failed(report, &result) { 1 } else { cjin_report::finish::exit_code(report) };
        stop_kept(report, !report.faults.iter().any(|fault| fault.reason == STORE_NOT_READY));
        return (proved, if cut.is_some() { Ok(()) } else { result });
    }
}

fn launched_ending(
    world: &World, missing: &MissingStore, ask: &Ask, report: &mut Report, result: Result<(), String>, launched: usize,
    unlisted: &[String],
) -> Result<(), String> {
    launch_stop(report, &result, launched, unlisted);
    let ended = match missing.unusable_reason() {
        Some(reason) => unkept_ending(report, result, &reason),
        None => result,
    };
    let kept = missing.unusable_reason().is_none() && !report.faults.iter().any(|fault| fault.reason == STORE_NOT_READY);
    stop_kept(report, kept);
    prune_slow_store(world, missing, ask, report);
    ended
}

fn stop_met(report: &Report, result: &Result<(), String>) -> bool {
    report.stop_kind.is_some() || report.stop_line.is_some() || report.exit == 5 || no_progress_met(report)
        || report.findings.iter().any(|line| crate::stopped::stopped(line))
        || found_failure(result).is_some() || result.as_ref().is_err_and(|error| crate::stopped::stopped(error))
}

fn prune_slow_store(world: &World, missing: &MissingStore, ask: &Ask, report: &mut Report) {
    if ask.plan || !missing.read_budget_passed() {
        return;
    }
    if let Ok(prune) = crate::prune_request(&PruneContext {
        top: world.top, config: world.config, repo: world.repo, runners: world.runners,
    }) {
        if let Err(reason) = missing.prune_after_stop(&prune) {
            push_prune_not_done(&mut report.findings, &reason);
        }
    }
}

fn open_window(missing: &MissingStore, bound: &BoundedRows) -> bool {
    let elapsed = bound.now();
    let left = cjin_runner::deadline().map(|end| end.saturating_duration_since(std::time::Instant::now()));
    missing.read_window(crate::read_window::window_total(elapsed, left))
}

fn launch_stop(report: &mut Report, result: &Result<(), String>, launched: usize, unlisted: &[String]) {
    if report.stop_kind.is_some() {
        return;
    }
    report.stop_kind = report.findings.iter().map(String::as_str).chain(result.as_ref().err().map(String::as_str))
        .flat_map(str::lines).find_map(stop_of);
    if report.stop_kind == Some(StopKind::Bound) {
        bound_call_line(report, launched, unlisted);
    }
}

fn named_with_stop(report: &mut Report, result: Result<(), String>, error: &str) -> Result<(), String> {
    report.add_fault(crate::store_not_ready::store_not_ready());
    let failed = failed(report, &result);
    let store_only = store_only(&result);
    if !store_only {
        if let Some(cause) = ToolFault::cause(error) {
            report.add_finding(cause);
        }
    }
    if let Some(stop) = found_failure(&result)
        .filter(|_| (report.stop_line.is_none() && report.stop_kind.is_none()) || report.stop_kind.is_some_and(StopKind::is_ending)) {
        result_stop(report, stop);
    }
    report.exit = if failed { 1 } else { 4 };
    if !store_only {
        return result;
    }
    if !failed && report.stop_kind.is_some_and(StopKind::is_ending) {
        if let Some(line) = report.stop_line.take() {
            let wait = report.findings.iter()
                .position(|finding| report.stop_kind == Some(StopKind::Bound) && is_ting_wait_line(finding))
                .map(|at| report.findings.remove(at));
            report.findings.splice(0..0, wait.into_iter().chain([line]));
        }
    }
    Err(error.to_owned())
}

fn store_only(result: &Result<(), String>) -> bool {
    result.as_ref().err().is_none_or(|ended| ToolFault::from_text(ended).is_some_and(|fault| fault.reason == STORE_NOT_READY))
}

fn failed(report: &Report, result: &Result<(), String>) -> bool {
    exit_one(report)
        || report.stop_kind.is_some_and(StopKind::is_real)
        || found_failure(result).is_some()
}
