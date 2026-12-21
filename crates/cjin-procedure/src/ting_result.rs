use crate::prove::attempt;
use crate::restart_report::restart_report;
use crate::wide_reason::TING;
use crate::{Ask, BoundedRows, Proved, World};
use cjin_discovery::MissingStore;
use cjin_report::Report;

pub(crate) fn ting_result(
    first: Result<Proved, String>, world: &World, missing: &MissingStore, bound: &BoundedRows,
    ask: &Ask, report: &mut Report, launched: &mut usize,
) -> Result<Proved, String> {
    use crate::stop::Stop;
    match first {
        Err(error) if error.starts_with(TING) => {
            let reason = &error[TING.len()..];
            if let Some(ending) = crate::stop_ending::stop_ending(Stop::of(reason), reason, report) {
                ending
            } else if *launched != 0 || !report.ran.is_empty() {
                Err(cjin_cases::ToolFault::new("ting-not-ready", "the same command once ready")
                    .error(&format!("Ting not ready: {reason}")))
            } else if ask.full && !ask.because.is_empty() {
                restart_report(report, |report| attempt(world, missing, bound, ask, true, report, launched))
            } else {
                Err(cjin_cases::ToolFault::new("ting-not-ready", "the same command once ready")
                    .error(&format!("Ting not ready, nothing run: {reason}")))
            }
        }
        other => other,
    }
}
