use cjin_report::Report;

pub(super) fn stop_ending(line: String) -> Option<String> {
    let line = crate::repeat_once::repeat_once(&line).unwrap_or(line);
    Report { exit: 5, stop_line: Some(line), ..Report::default() }.work_stopped()
}
