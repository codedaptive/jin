// codechi:test zut
use crate::late_store::late_store;
use cjin_discovery::MissingStore;
use cjin_report::{BoundLeft, Report, StopKind};
use cjin_store::{Deadline, History};
use std::time::{Duration, Instant};
use store_memory::Memory;

#[test]
fn a_store_met_at_or_after_the_end_is_named_once_as_a_late_fault() {
    let start = Instant::now();
    let hour = Duration::from_secs(3600);
    for (case, latched, end, late) in [
        ("met after the end", true, Some(start), true),
        ("met before the end", true, Some(start + hour), false),
        ("no end", true, None, false),
        ("usable store", false, Some(start), false),
    ] {
        let memory = Memory::default().with_deadline(Deadline::new(Duration::ZERO));
        let clock = || Duration::from_secs(7);
        let missing = MissingStore::on_clock(&memory, &clock);
        if latched {
            missing.findings().unwrap();
        }
        let mut report = Report::default();
        for _ in 0..2 {
            assert_eq!(late_store(&missing, clock(), end, None, &mut report), late, "{case}");
        }
        let late_reasons: Vec<_> = report.late_faults.iter().map(|late| late.fault.reason.as_str()).collect();
        assert_eq!(late_reasons, if late { vec!["store-not-ready"] } else { vec![] }, "{case}");
        assert_eq!(report.faults.len(), late_reasons.len(), "{case}");
        let line = "store not ready, nothing run: findings: the store's reads passed their 0 s budget";
        assert_eq!(report.findings, if late { vec![line] } else { vec![] }, "{case}");
        assert_eq!(report.stop_line, None, "{case}");
    }
}

macro_rules! saved_without_work_left_rows {
    ($($name:ident: $bound_first:expr, $stop:expr, $line:expr),+ $(,)?) => {
        $(#[test]
        fn $name() {
            let start = Instant::now();
            let memory = Memory::default().with_deadline(Deadline::new(Duration::ZERO));
            let clock = || Duration::from_secs(7);
            let missing = MissingStore::on_clock(&memory, &clock);
            missing.findings().unwrap();
            let mut report = Report::default();
            assert!(late_store(&missing, clock(), Some(start), Some(($bound_first, true, &[], 0)), &mut report));
            assert_eq!(report.bound_left, BoundLeft::default());
            assert!(!report.bound_left_unknown);
            let text = report.text();
            assert!(!text.lines().any(|line| line.starts_with("the bound passed")), "{text}");
            assert!(!report.stop_kind.contains(&StopKind::Bound), "{text}");
            assert_eq!(report.stop_kind.contains(&StopKind::Told), $stop, "{text}");
            assert_eq!(report.stop_line.as_deref(), $line, "{text}");
        })+
    };
}

saved_without_work_left_rows! {
    saved_at_bound_without_work_left_has_no_bound_ending: true, false, None,
    saved_at_told_without_work_left_keeps_told_ending: false, true, Some("Jin was told to stop; it ended 0 runs and launched nothing more."),
}
