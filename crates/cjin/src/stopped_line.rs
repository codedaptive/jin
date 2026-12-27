use std::sync::atomic::AtomicBool;

pub(crate) fn stopped_line(said: &AtomicBool, exit: i32) -> Option<String> {
    let mut report = cjin_report::Report {
        exit, stop_line: Some(crate::stop_line::stop_line(said, 0)?), ..Default::default()
    };
    crate::told_repeat::told_repeat(&mut report);
    report.stop_line
}
