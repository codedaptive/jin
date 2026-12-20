use cjin_cases::ToolFault;
use cjin_report::Report;

pub(crate) fn named_fault(report: &mut Report) {
    if report.exit != 4 || !report.faults.is_empty() {
        return;
    }
    report.add_fault(
        report.refusal.as_deref()
            .and_then(last_fault)
            .unwrap_or_else(ToolFault::internal),
    );
}

fn last_fault(refusal: &str) -> Option<ToolFault> {
    let mut lines = refusal.lines().rev();
    let fault = lines.find(|line| ToolFault::from_text(line).is_some())?;
    let mut block = vec![fault];
    block.extend(lines.take_while(|line| line.starts_with("command: ") || line.starts_with("path: ")));
    block.reverse();
    ToolFault::from_text(&block.join("\n"))
}
