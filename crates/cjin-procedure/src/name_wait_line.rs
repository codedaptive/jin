use crate::nothing_saved::NOTHING_SAVED;
use cjin_report::{Report, ENDING_STARTS};

pub(crate) fn name_wait_line(wait: &str, report: &mut Report) {
    let [_, bound] = ENDING_STARTS;
    if let Some(refusal) = report.refusal.as_mut().filter(|text| text.starts_with(bound)) {
        refusal.insert_str(0, &format!("{wait}\n"));
    } else if !report.findings.iter().any(|finding| finding == wait) {
        let at = report.findings.iter().rposition(|line| line.starts_with(bound))
            .or_else(|| report.findings.iter().rposition(|line| line.ends_with(NOTHING_SAVED)))
            .unwrap_or(report.findings.len());
        report.findings.insert(at, wait.to_owned());
    }
}
