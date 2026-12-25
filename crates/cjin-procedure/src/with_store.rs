use crate::restart_report::restart_report;
use crate::store_ready::store_ready;
use crate::store_ready_fault::store_ready_fault;
use crate::{Ask, BoundedRows, Proved, PruneContext, World};
use crate::unkept_stop::{unkept_stop, NOT_KEPT};
use cjin_cases::{push_prune_not_done, ToolFault, STORE_NOT_READY_NOT_KEPT};
use cjin_discovery::MissingStore;
use cjin_report::Report;
use cjin_store::History;

pub(crate) fn with_store(
    world: &World, missing: &MissingStore, ask: &Ask, bound: &BoundedRows, report: &mut Report,
    mut attempt: impl FnMut(&mut Report, &mut Proved) -> Result<(), String>,
) -> (Proved, Result<(), String>) {
    let mut retried = false;
    let mut proved = Proved::default();
    let mut result = attempt(report, &mut proved);
    loop {
        if proved.launched != 0 || !report.ran.is_empty() {
            let result = after_launch(missing, report, result);
            prune_slow_store(world, missing, ask, report);
            return (proved, result);
        }
        if report.exit == 5 || report.faults.iter().any(|fault| fault.reason == "no-progress")
            || report.findings.iter().any(|line| crate::stopped::stopped(line))
            || result.as_ref().is_err_and(|e| crate::stopped::stopped(e)) {
            return (proved, result);
        }
        if store_ready(missing).is_ok() {
            return (proved, result);
        }
        if !missing.read_budget_passed() {
            return (proved, store_ready_fault(missing, report));
        }
        if retried || !open_window(missing, bound) {
            prune_slow_store(world, missing, ask, report);
            return (proved, store_ready_fault(missing, report));
        }
        retried = true;
        result = restart_report(report, |report| attempt(report, &mut proved));
    }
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

fn after_launch(
    missing: &MissingStore, report: &mut Report, mut result: Result<(), String>,
) -> Result<(), String> {
    let Some(reason) = missing.unusable_reason() else { return result };
    let failed = report.exit == 1 || cjin_report::finish::exit_code(report) == 1;
    for text in report.findings.iter_mut().chain(result.as_mut().err()) {
        rewrite_stops(text);
    }
    let fault = crate::store_not_ready::store_not_ready();
    report.add_fault(fault.clone());
    let mut cause = format!("{STORE_NOT_READY_NOT_KEPT}{reason}");
    if failed {
        report.exit = 1;
        if let Err(error) = result {
            if let Some(fault) = ToolFault::from_text(&error) {
                report.add_fault(fault);
                report.findings.extend(ToolFault::cause(&error));
            } else {
                report.findings.push(error);
            }
        }
        report.findings.push(cause);
        return Ok(());
    }
    report.exit = 4;
    let stop = result.as_ref().err().into_iter().flat_map(|error| error.lines())
        .chain(report.findings.iter().rev().flat_map(|finding| finding.lines().rev()))
        .find(|line| line.ends_with(NOT_KEPT));
    if let Some(stop) = stop.map(str::to_owned) {
        report.findings.retain_mut(|finding| {
            if !finding.lines().any(|line| line == stop) {
                return true;
            }
            *finding = finding.lines().filter(|line| *line != stop).collect::<Vec<_>>().join("\n");
            !finding.is_empty()
        });
        cause = format!("{stop}\n{cause}");
    }
    Err(fault.error(&cause))
}

fn rewrite_stops(text: &mut String) {
    if text.lines().any(crate::stopped::stopped) {
        *text = text.lines().map(|line| {
            if crate::stopped::stopped(line) {
                unkept_stop(line)
            } else {
                line.to_owned()
            }
        }).collect::<Vec<_>>().join("\n");
    }
}
