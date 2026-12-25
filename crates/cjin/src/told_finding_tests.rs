// codechi:test zut
use crate::told_finding::told_finding;
use cjin_report::{Report, StopKind};
use std::sync::atomic::{AtomicBool, Ordering};

#[test]
fn cli_writes_its_told_line_unless_core_gave_the_ending() {
    let core = "Jin was told to stop; 1 run ended. Run the same command again to do the work.";
    let told = "cjin was told to stop: it ended 1 run and launched nothing more.";
    for (kind, stop_line, kind_after) in [
        (Some(StopKind::NotProven), Some("not proven: py:t"), Some(StopKind::NotProven)),
        (None, None, Some(StopKind::Told)),
    ] {
        let mut report = Report { stop_kind: kind, stop_line: stop_line.map(str::to_owned), ..Report::default() };
        let row = format!("{kind:?} {stop_line:?}");
        assert!(told_finding(&mut report, Some(told.to_owned())), "{row}");
        assert_eq!(report.findings, [told], "{row}");
        assert_eq!((report.stop_kind, report.stop_kept), (kind_after, None), "{row}");
        assert_eq!(report.stop_line.as_deref(), stop_line, "{row}");
    }
    for core_kept in [None, Some(true), Some(false)] {
        let said = AtomicBool::new(false);
        let mut report = Report {
            stop_kind: Some(StopKind::Told), stop_line: Some(core.to_owned()), stop_kept: core_kept, ..Report::default()
        };
        assert!(!told_finding(&mut report, crate::stop_line::stop_line(&said, 1)), "{core_kept:?}");
        assert!(report.findings.is_empty(), "{core_kept:?}");
        assert_eq!((report.stop_kind, report.stop_kept), (Some(StopKind::Told), core_kept), "{core_kept:?}");
        assert_eq!(report.stop_line.as_deref(), Some(core), "{core_kept:?}");
        assert!(said.load(Ordering::Relaxed), "{core_kept:?}");
    }
}
