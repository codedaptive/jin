use cjin_report::Report;

pub(crate) fn exit_one(report: &Report) -> bool {
    report.exit == 1 || cjin_report::finish::exit_code(report) == 1
}
