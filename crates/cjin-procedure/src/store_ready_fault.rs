use cjin_discovery::MissingStore;
use cjin_report::Report;

pub(crate) fn store_ready_fault(missing: &MissingStore, report: &mut Report) -> Result<(), String> {
    let ready = crate::store_ready::store_ready(missing);
    if ready.is_err() {
        report.add_fault(cjin_cases::ToolFault::store_not_ready());
        report.exit = cjin_report::finish::exit_code(report);
    }
    ready
}
