use crate::{
    ends_failed::ends_failed, found_failure::found_failure, is_ting_wait_line::is_ting_wait_line,
    late_store::late_store, launch_stop::launch_stop, no_progress_met::no_progress_met,
    probe_store::probe_store, restart_report::restart_report, result_stop::result_stop, results_kept::results_kept, saved_work::saved_work,
    stop_kept::stop_kept, store_leaves_ending::store_leaves_ending, store_ready::store_ready,
    store_ready_fault::store_ready_fault, unkept_ending::unkept_ending, watch_save_failed::watch_save_failed, Ask, BoundedRows, Proved, PruneContext, World,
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
        let store_first = passed_over && !launched && missing.unusable() && !missing.read_budget_passed();
        if store_first { report.add_fault(ToolFault::store_not_ready()); }
        if launched || passed_over {
            launch_stop(report, &result, proved.launched, &unlisted, saved_work(proved.listings_saved, &report.ran));
        }
        if passed_over { result = Ok(()); }
        if launched { return (proved, work_ending(world, missing, ask, report, result)); }
        let stopped = passed_over || stop_met(report, &result);
        if stopped { probe_store(missing); }
        let Err(error) = store_ready(missing) else { return (proved, result) };
        if !stopped && !retried && !watch_save_failed(world, missing, ask) && missing.read_budget_passed() && open_window(missing, bound) {
            retried = true;
            result = restart_report(report, |report| attempt(report, &mut proved, &mut unlisted));
            continue;
        }
        if report.saveable_work() { return (proved, work_ending(world, missing, ask, report, result)); }
        let (now, end) = (bound.now(), cjin_discovery::work_stopped_at(true));
        let cut = (!stopped && store_only(&result)).then(|| {
            (cjin_runner::deadline() == end, saved_work(proved.listings_saved, &report.ran), unlisted.as_slice(), crate::runs_ended_since::runs_ended_since(runs_from))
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
        report.exit = if ends_failed(report, &result) { 1 } else { cjin_report::finish::exit_code(report) };
        stop_kept(report, results_kept(report, &result));
        return (proved, if cut.is_some() { Ok(()) } else { result });
    }
}

fn work_ending(
    world: &World, missing: &MissingStore, ask: &Ask, report: &mut Report, result: Result<(), RunFault>,
) -> Result<(), RunFault> {
    let reason = missing.unusable_reason();
    let lost = reason.is_some() && report.saveable_work();
    let result = match result {
        Err(RunFault::Stopped(_, text)) if !lost => {
            report.add_finding(text);
            if reason.is_none() { report.exit = cjin_report::finish::exit_code(report); }
            Ok(())
        }
        other => other,
    };
    let ended = match reason {
        Some(reason) if lost => unkept_ending(report, result, &reason),
        Some(reason) => {
            let cause = crate::nothing_run::nothing_run(&reason);
            let fault = report.faults.iter().find(|fault| !report.is_late(&fault.reason)).cloned().unwrap_or_else(ToolFault::store_not_ready);
            let only = store_only(&result);
            let ended = named_with_stop(report, result, &fault.error(&cause));
            if report.exit == 1 && only { report.add_finding(cause); Ok(()) } else { ended }
        }
        None => result,
    };
    stop_kept(report, report.receipt_written != Some(false) && results_kept(report, &ended));
    prune_slow_store(world, missing, ask, report);
    ended
}

fn stop_met(report: &Report, result: &Result<(), RunFault>) -> bool {
    !report.stop_kind.is_empty() || report.stop_line.is_some() || report.exit == 5 || no_progress_met(report)
        || found_failure(result).is_some() || matches!(result, Err(RunFault::Stopped(..)))
}

fn prune_slow_store(world: &World, missing: &MissingStore, ask: &Ask, report: &mut Report) {
    if ask.plan || watch_save_failed(world, missing, ask) || !missing.read_budget_passed() {
        return;
    }
    if let Ok(prune) = crate::saving_prune(&PruneContext {
        top: world.top, config: world.config, repo: world.repo, runners: world.runners,
    }) {
        if let Err(reason) = missing.prune_after_stop(&prune) {
            let reason = if ToolFault::is_read_only_refusal(&reason) {
                ToolFault::cause(&reason).unwrap_or(reason)
            } else {
                reason
            };
            push_prune_not_done(&mut report.findings, &reason);
        }
    }
}

fn open_window(missing: &MissingStore, bound: &BoundedRows) -> bool {
    missing.read_window(crate::read_window::window_total(bound.now(), crate::time_left::time_left(cjin_runner::deadline(), std::time::Instant::now())))
}

pub(crate) fn named_with_stop(report: &mut Report, result: Result<(), RunFault>, error: &str) -> Result<(), RunFault> {
    report.add_fault(ToolFault::store_not_ready());
    let failed = ends_failed(report, &result);
    let store_only = store_only(&result);
    if !store_only {
        if let Some(cause) = ToolFault::cause(error) { report.add_finding(cause); }
    }
    if let Some(stop) = found_failure(&result)
        .filter(|_| (report.stop_line.is_none() && report.stop_kind.is_empty()) || report.ending_held()) {
        result_stop(report, stop);
    }
    report.exit = if failed { 1 } else { 4 };
    if !store_only { return result; }
    let ending = (!failed && report.ending_held()).then(|| report.stop_line.take()).flatten();
    if let Some(line) = ending {
        let wait = report.findings.iter()
            .position(|finding| report.stop_kind.contains(&StopKind::Bound) && is_ting_wait_line(finding))
            .map(|at| report.remove_finding(at));
        report.held_endings.insert(0, (0, line));
        report.held_endings.iter_mut().for_each(|(position, _)| *position += usize::from(wait.is_some()));
        report.findings.splice(0..0, wait);
    }
    Err(RunFault::Failed(error.to_owned()))
}

fn store_only(result: &Result<(), RunFault>) -> bool {
    result.is_ok() || matches!(result, Err(RunFault::Failed(text))
        if ToolFault::from_text(text).is_some_and(|fault| fault.reason == STORE_NOT_READY))
}

