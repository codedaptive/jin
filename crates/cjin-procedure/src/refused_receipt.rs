use crate::level::Step;
use cjin_report::{Report, StopKind};

pub(crate) fn refused_receipt(report: &mut Report, id: &str, level: &str, why: &str) -> Step {
    let line = format!("{id} {level}: the store refused its receipt: {why}");
    let finding = match why {
        _ if why.contains(" is disputed: ") => {
            report.disputed_receipt = true;
            report.real_stop(StopKind::Disputed, line)
        }
        _ if why.ends_with(" no longer holds.") => {
            report.unkept_line.get_or_insert_with(|| line.clone());
            Some(line)
        }
        _ => {
            report.add_fault(cjin_cases::ToolFault::from_text(why).unwrap_or_else(cjin_cases::ToolFault::internal));
            Some(line)
        }
    };
    report.findings.extend(finding);
    Step::Blocked(format!("{level} did not hold in {id} (its receipt was refused: {why})"))
}
