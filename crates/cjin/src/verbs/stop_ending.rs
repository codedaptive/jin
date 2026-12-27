use cjin_report::{repeat_said, Report};

pub(super) fn stop_ending(line: String) -> Option<String> {
    let said = repeat_said("");
    let line = if line.ends_with(said.trim_start()) { line } else { repeat_said(&line) };
    Report { exit: 5, stop_line: Some(line), ..Report::default() }.work_stopped()
}
