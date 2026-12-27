use cjin_report::{repeat_said, Report, ENDING_STARTS};

pub(crate) fn told_repeat(report: &mut Report) {
    if report.exit != 5 || (report.stop_line.is_none() && report.work_stopped().is_some()) {
        return;
    }
    for text in report.stop_line.iter_mut().chain(report.findings.iter_mut().rev()) {
        let mut end = text.len();
        for line in text.rsplit('\n') {
            if ENDING_STARTS.iter().any(|start| line.starts_with(start)) {
                if !line.ends_with(repeat_said("").trim_start()) {
                    text.replace_range(end - line.len()..end, &repeat_said(line));
                }
                return;
            }
            end = end.saturating_sub(line.len() + 1);
        }
    }
}
