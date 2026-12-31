use cjin_report::repeat_said;

pub(crate) fn repeat_once(line: &str) -> Option<String> {
    (!line.ends_with(repeat_said("").trim_start())).then(|| repeat_said(line))
}
