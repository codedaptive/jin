use super::{repeat_line::repeat_line, ProveArgs};
use cjin_report::Report;

pub(super) fn count_line(args: &ProveArgs, report: &mut Report) {
    if report.exit != 5 {
        return;
    }
    if let Some(line) = repeat_line(args, report) {
        report.findings.push(line);
    }
}
