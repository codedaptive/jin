use crate::outcome_traced;
use cjin_tracer::Traced;
use std::ffi::OsStr;
use std::time::Duration;

pub(crate) fn untraced(
    program: &OsStr,
    reason: &str,
    report: &procio::RunReport,
    output: String,
    limit: Duration,
    quiet: Option<Duration>,
) -> Traced {
    Traced {
        output,
        wall: report.wall,
        seen: report.seen,
        ended_by_jin: report.ended_by_jin,
        unseen: vec![cjin_tracer::cannot_start_entry(&program.to_string_lossy(), reason)],
        ..outcome_traced::outcome_traced(&report.outcome, report.start_failed, program, quiet, limit)
    }
}
