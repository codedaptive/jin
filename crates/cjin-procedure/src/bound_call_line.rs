use crate::bound_line::bound_line;
use cjin_report::{Report, ENDING_STARTS};

pub(crate) fn bound_call_line(report: &mut Report, launched: usize, roots: &[String]) {
    let [_, bound] = ENDING_STARTS;
    let said = report.findings.iter().chain(report.refusal.as_ref()).flat_map(|text| text.lines()).any(|line| line.starts_with(bound));
    if said || report.stop_line.is_some() || (report.pending.is_empty() && roots.is_empty()) {
        return;
    }
    report.stop_line = Some(bound_line("", roots, launched, false, report).trim_end().to_owned());
}
