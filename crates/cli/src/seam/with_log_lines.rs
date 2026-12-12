use crate::report::{log_not_here, log_tail, log_unreadable, CheckReport, Verdict};

pub(super) fn with_log_lines(
    mut report: CheckReport,
    receipt: &receipts::Receipt,
    here: &str,
    log: &dyn Fn(&str) -> std::io::Result<Option<Vec<u8>>>,
) -> CheckReport {
    if report.verdict != Verdict::Receipt(receipts::Verdict::Failed) {
        return report;
    }
    report.log_tail = None;
    let bytes = if receipt.machine == here { log(&receipt.id) } else { Ok(None) };
    report.whole_output = Some(match bytes {
        Ok(Some(bytes)) => {
            if report.failures.is_empty() {
                report.log_tail = Some(log_tail(&bytes));
            }
            format!("ccjin show {} --log", receipt.id)
        }
        Ok(None) => log_not_here(&receipt.id),
        Err(error) => log_unreadable(&receipt.id, &error),
    });
    report
}
