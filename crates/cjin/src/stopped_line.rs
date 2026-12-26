use std::sync::atomic::AtomicBool;

pub(crate) fn stopped_line(said: &AtomicBool, exit: i32) -> Option<String> {
    crate::stop_line::stop_line(said, 0)
        .map(|line| if exit == 5 { cjin_report::repeat_said(&line) } else { line })
}
