use cjin_cases::ToolFault;
use cjin_report::Report;

pub(crate) fn listing_fatal(fatal: Option<String>, report: &mut Report) -> Option<String> {
    let fatal = fatal?;
    if fatal.starts_with("1:") {
        return Some(fatal);
    }
    let fault = fatal.trim_start_matches("4:");
    report.add_fault(ToolFault::from_text(fault).unwrap_or_else(ToolFault::internal));
    report.refusal = Some(report.refusal.take().into_iter().chain([fault.to_owned()]).collect::<Vec<_>>().join("\n"));
    None
}
