use crate::{Ask, BoundedRows, Proved, PruneContext, World};
use cjin_cases::ToolFault;
use cjin_discovery::MissingStore;
use cjin_report::Report;
use cjin_store::History;

pub(crate) fn store_ready(missing: &MissingStore, ask: &Ask) -> Result<(), String> {
    if ask.full && !ask.because.is_empty() {
        return Ok(());
    }
    match missing.unusable_reason() {
        Some(reason) => Err(ToolFault::new("store-not-ready", "the same command once ready")
            .error(&format!("store not ready, nothing run: {reason}"))),
        None => Ok(()),
    }
}

pub(crate) fn with_store(
    world: &World, missing: &MissingStore, ask: &Ask, bound: &BoundedRows, report: &mut Report,
    mut attempt: impl FnMut(&mut Report, &mut usize) -> Result<Proved, String>,
) -> Result<Proved, String> {
    let mut retried = false;
    loop {
        let mut launched = 0;
        let result = attempt(report, &mut launched);
        if launched != 0 || !report.ran.is_empty() {
            return after_launch(missing, ask, report, result, launched);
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
        *report = Report::default();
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
    missing: &MissingStore, ask: &Ask, report: &mut Report, result: Result<Proved, String>, launched: usize,
) -> Result<Proved, String> {
    if report.stopped || result.as_ref().is_err_and(|e| cjin_runner::ended_by_stop(e)) || ask.full && !ask.because.is_empty() {
        return result;
    }
    let Some(reason) = missing.unusable_reason() else { return result };
    if report.exit == 1 || cjin_report::finish::exit_code(report) == 1 {
        report.exit = 1;
        return Ok(result.unwrap_or_else(|_| Proved { launched, ..Proved::default() }));
    }
    Err(ToolFault::new("store-not-ready", "the same command once ready")
        .error(&format!("store not ready, results not kept: {reason}")))
}
