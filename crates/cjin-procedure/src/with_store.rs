use crate::restart_report::restart_report;
use crate::store_ready::store_ready;
use crate::{Ask, BoundedRows, Proved, PruneContext, World};
use cjin_cases::ToolFault;
use cjin_discovery::MissingStore;
use cjin_report::Report;
use cjin_store::History;

pub(crate) fn with_store(
    world: &World, missing: &MissingStore, ask: &Ask, bound: &BoundedRows, report: &mut Report,
    mut attempt: impl FnMut(&mut Report, &mut usize) -> Result<Proved, String>,
) -> Result<Proved, String> {
    let mut retried = false;
    let mut launched = 0;
    let mut result = attempt(report, &mut launched);
    loop {
        if launched != 0 || !report.ran.is_empty() {
            return after_launch(world, missing, report, result, launched);
        }
        if report.stopped || result.as_ref().is_err_and(|e| crate::stopped::stopped(e)) {
            return result;
        }
        let Err(error) = store_ready(missing, ask) else { return result };
        if !missing.read_budget_passed() {
            return Err(error);
        }
        if retried || !open_window(missing, bound) {
            prune_slow_store(world, missing);
            return Err(error);
        }
        retried = true;
        result = restart_report(report, |report| attempt(report, &mut launched));
    }
}

fn prune_slow_store(world: &World, missing: &MissingStore) {
    if !missing.read_budget_passed() {
        return;
    }
    if let Ok(prune) = crate::prune_request(&PruneContext {
        top: world.top, config: world.config, repo: world.repo, runners: world.runners,
    }) {
        let _ = missing.prune_after_stop(&prune);
    }
}

fn open_window(missing: &MissingStore, bound: &BoundedRows) -> bool {
    let elapsed = bound.elapsed();
    let left = cjin_runner::deadline().map(|end| end.saturating_duration_since(std::time::Instant::now()));
    missing.read_window(crate::read_window::window_total(elapsed, left))
}

fn after_launch(
    world: &World, missing: &MissingStore, report: &mut Report, result: Result<Proved, String>, launched: usize,
) -> Result<Proved, String> {
    prune_slow_store(world, missing);
    if report.stopped || result.as_ref().is_err_and(|e| cjin_runner::ended_by_stop(e)) {
        return result;
    }
    let Some(reason) = missing.unusable_reason() else { return result };
    if report.exit == 1 || cjin_report::finish::exit_code(report) == 1 {
        report.exit = 1;
        return Ok(result.unwrap_or_else(|error| {
            if let Some(fault) = ToolFault::from_text(&error) {
                report.add_fault(fault);
                let first = error.lines().next().unwrap_or_default();
                let cause = first.split_once(':').filter(|(code, _)| code.parse::<u8>().is_ok())
                    .map_or(first, |(_, cause)| cause);
                report.findings.push(cause.to_owned());
            } else {
                report.findings.push(error);
            }
            Proved { launched, ..Proved::default() }
        }));
    }
    report.exit = 4;
    Err(ToolFault::new("store-not-ready", "the same command once ready")
        .error(&format!("store not ready, results not kept: {reason}")))
}
