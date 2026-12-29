use crate::nothing_saved::NOTHING_SAVED;
use cjin_report::{Report, ENDING_STARTS};

pub(crate) fn name_wait_line(wait: &str, report: &mut Report) {
    if report.findings.iter().any(|finding| finding == wait) {
        return;
    }
    let held = report.held_endings.iter().rposition(|(_, line)| line.starts_with(ENDING_STARTS[1]));
    let at = match held {
        Some(index) => report.held_endings[index].0.min(report.findings.len()),
        None => report.findings.iter().rposition(|line| line.ends_with(NOTHING_SAVED)).unwrap_or(report.findings.len()),
    };
    report.findings.insert(at, wait.to_owned());
    for (index, (position, _)) in report.held_endings.iter_mut().enumerate() {
        if *position > at || (*position == at && held.is_some_and(|bound| index >= bound)) {
            *position += 1;
        }
    }
}
