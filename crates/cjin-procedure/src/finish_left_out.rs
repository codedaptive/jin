use cjin_report::Report;
use std::collections::BTreeSet;

pub(crate) fn finish_left_out(report: &mut Report, names: BTreeSet<String>) {
    if let Some(fault) = crate::left_out_fault::left_out_fault(names) {
        report.add_fault(fault);
    }
    if report.exit != 1 {
        report.exit = cjin_report::finish::exit_code(report);
    }
}
