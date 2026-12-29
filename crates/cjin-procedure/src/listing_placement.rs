use crate::bound_line::bound_line;
use crate::is_ting_wait_line::is_ting_wait_line;
use crate::no_progress::no_progress;
use crate::ting_fallback::ting_fallback;
use crate::wide_reason::TING;
use cjin_report::{Report, ENDING_STARTS};
use cjin_runner::{RunFault, StopKind};

pub(crate) fn listing_placement(
    build: Option<String>, placement: Result<Option<RunFault>, RunFault>, told: bool, saved: bool, report: &mut Report,
) -> Result<Option<String>, RunFault> {
    let error = match placement {
        Ok(Some(RunFault::Stopped(StopKind::Bound, text))) if !told && report.refusal.is_some() => {
            let reason = text.strip_prefix(TING).unwrap_or(&text);
            if is_ting_wait_line(reason) {
                report.add_finding(reason.to_owned());
            }
            if saved || build.is_some() {
                report.add_finding(bound_line(ENDING_STARTS[1], reason, 0, false, report));
            } else {
                no_progress(cjin_report::StopKind::Bound, Some(ENDING_STARTS[1]), reason, 0, report);
            }
            return Ok(build);
        }
        Ok(_) => return Ok(build),
        Err(error) => error,
    };
    let (exit, line) = match (build.as_deref(), report.refusal.as_deref()) {
        (Some(failure), _) => (1, failure.strip_prefix("1:").unwrap_or(failure)),
        (None, Some(refusal)) => (4, refusal),
        _ => return Err(error),
    };
    report.exit = exit;
    let RunFault::Failed(text) = error else {
        return Err(build.map_or(error, RunFault::Failed));
    };
    let (fault, cause) = ting_fallback(text.strip_prefix(TING).unwrap_or(&text));
    let ending = format!("{exit}:{}\n{line}", cause.unwrap_or_default());
    report.add_fault(fault);
    Err(RunFault::Failed(ending))
}
