use crate::prove::attempt;
use crate::restart_report::restart_report;
use crate::ting_not_ready::ting_not_ready;
use crate::wide_reason::TING;
use crate::{Ask, BoundedRows, Proved, World};
use cjin_discovery::MissingStore;
use cjin_report::Report;

pub(crate) fn ting_result(
    first: Result<Proved, String>, world: &World, missing: &MissingStore, bound: &BoundedRows,
    ask: &Ask, report: &mut Report, state: &mut crate::attempt_state::AttemptState,
) -> Result<Proved, String> {
    use crate::stop::Stop;
    match first {
        Err(error) if error.starts_with(TING) => {
            let reason = &error[TING.len()..];
            if *state.launched != 0 || !report.ran.is_empty() {
                let not_ready = ting_not_ready();
                report.add_fault(not_ready.clone());
                Err(not_ready.error(&format!("Ting not ready: {reason}")))
            } else if crate::stop_ending::stop_ending(Stop::of(reason), reason, report) {
                Ok(Proved::default())
            } else if ask.full && !ask.because.is_empty() {
                report.add_slower_path(cjin_report::SlowerReason::TingNotReady, bound.now());
                report.findings.push("Ting not ready".into());
                restart_report(report, |report| attempt(world, missing, bound, ask, true, report, state))
            } else {
                let not_ready = ting_not_ready();
                report.add_fault(not_ready.clone());
                Err(not_ready.error(&format!("Ting not ready, nothing run: {reason}")))
            }
        }
        other => other,
    }
}
