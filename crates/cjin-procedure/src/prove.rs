mod attempt;
mod check_placement;
mod climb;
mod decide;
mod decision;
mod nodes;
mod not_yet_known;
mod open;
mod plan;
mod report_ignored;
mod run;
mod undeclared;
mod undeclared_planned;
mod unlistable;
mod walk;

use self::attempt::attempt;
pub(crate) use self::decision::Decision;
pub(crate) use self::run::Run;
use crate::wide_reason::TING;
use crate::{Ask, Proved, World};
use cjin_discovery::MissingStore;
use cjin_report::Report;

pub fn prove(world: &World, ask: &Ask, report: &mut Report) -> Result<Proved, String> {
    let missing = MissingStore::new(world.store);
    let world = &World { store: &missing, ..*world };
    let fallback = |reason: String, launched, restart: bool, report: &mut Report| {
        if let Some(result) = crate::stop_ending::stop_ending(&reason, report, launched) {
            return result;
        }
        let met = std::mem::take(report);
        let wide = if restart { world.runners.wide() } else { None };
        let retry = World { runners: wide.unwrap_or(world.runners), ..*world };
        let result = attempt(&retry, &missing, ask, Some(reason), report).map_err(|(error, _)| error);
        if let Some(runners) = wide {
            runners.finish();
            report.findings.extend(runners.notes());
        }
        let stopped = report.exit == 1;
        crate::restart::keep_met(met, report);
        if stopped {
            report.exit = 1;
        }
        result
    };
    let result = match world.ting.ready() {
        Err(reason) => fallback(reason.to_string(), 0, false, report),
        Ok(()) => match attempt(world, &missing, ask, None, report) {
            Err((error, launched)) if error.starts_with(TING) => fallback(error[TING.len()..].to_string(), launched, true, report),
            result => result.map_err(|(error, _)| error),
        },
    };
    world.runners.finish();
    report.findings.extend(world.runners.notes());
    if let Some(line) = missing.said() {
        (world.say)(&line);
    }
    result
}
