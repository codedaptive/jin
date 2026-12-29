use std::sync::atomic::AtomicBool;

pub(crate) fn stopped_line(said: &AtomicBool, exit: i32, ended: usize, kept: Option<bool>) -> Option<String> {
    let mut report = cjin_report::Report {
        exit,
        stop_line: Some(crate::stop_line::stop_line(said, ended)?),
        stop_kind: [cjin_report::StopKind::Told].into(),
        ..Default::default()
    };
    report.complete_ending(kept);
    crate::told_repeat::told_repeat(&mut report);
    report.stop_line
}
