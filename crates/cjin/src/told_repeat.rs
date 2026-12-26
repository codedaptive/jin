use cjin_report::{is_told_line, repeat_said, Report};

pub(crate) fn told_repeat(report: &mut Report) {
    if report.exit != 5 {
        return;
    }
    if let Some(line) = report.stop_line.as_mut().filter(|line| is_told_line(line) && !line.ends_with(&repeat_said(""))) {
        *line = repeat_said(line);
    }
}
