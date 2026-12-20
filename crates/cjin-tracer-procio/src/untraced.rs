use super::ended::ended;
use cjin_tracer::Traced;
use std::time::Duration;

pub(crate) fn untraced(
    program: &str,
    reason: &str,
    report: &procio::RunReport,
    output: String,
    limit: Duration,
    quiet: Option<Duration>,
) -> Traced {
    Traced {
        output,
        wall: report.wall,
        unseen: vec![cjin_tracer::cannot_start_entry(program, reason)],
        ..ended(&report.outcome, program, limit, quiet)
    }
}
