// codechi:test zut
use super::{Report, RunFault, WatchWork};

#[test]
fn deferred_placement_is_consumed_once_and_counts_only_saved_work_unless_told() {
    for (told, saved, no_progress) in [(false, 0, true), (false, 1, false), (true, 0, false)] {
        let mut work = WatchWork {
            placement: Some(RunFault::Stopped(cjin_runner::StopKind::Bound, "ting:cut".into())),
            told, ..Default::default()
        };
        let proved = crate::Proved { listings_saved: saved, ..Default::default() };
        let mut report = Report { refusal: Some("py:a".into()), ..Default::default() };
        work.finish_placement(&proved, &mut report).unwrap();
        assert!(work.placement.is_none());
        assert_eq!(report.faults.iter().any(|fault| fault.reason == "no-progress"), no_progress);
        assert_eq!(report.shown_findings().any(|line| line.contains("cut")), !told);
        let mut retry = Report { refusal: Some("py:b".into()), ..Default::default() };
        work.finish_placement(&crate::Proved::default(), &mut retry).unwrap();
        assert!(retry.faults.is_empty() && retry.shown_findings().next().is_none());
    }
}
