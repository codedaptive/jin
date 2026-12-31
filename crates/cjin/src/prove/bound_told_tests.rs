// codechi:test zut
use super::super::bound::Bound;
use cjin_report::{BoundLeft, Report};
use std::sync::atomic::Ordering;
use std::sync::LazyLock;
use std::time::{Duration, Instant};

static SIGNALLED: LazyLock<Instant> = LazyLock::new(Instant::now);

#[test]
fn only_a_stop_before_the_bound_is_told() {
    let line = "Jin was told to stop; it ended 1 run and launched nothing more.";
    for (row, within, remaining, wins) in [
        ("before the bound with work left", 11, 1, true),
        ("at the bound with work left", 10, 1, false),
        ("after the bound with work left", 9, 1, false),
        ("at the bound with no work left", 10, 0, true),
        ("after the bound with no work left", 9, 0, true),
    ] {
        let mut bound = Bound::new(Some(Duration::from_secs(within)), *SIGNALLED - Duration::from_secs(10)).with_stop(|| true);
        bound.stop_requested_at = || Some(*SIGNALLED);
        let mut report = Report {
            exit: 5, remaining,
            bound_left: BoundLeft { roots: vec![], tests: (0..remaining).map(|_| "py:z/test_a.py::test_a".into()).collect() },
            ..Report::default()
        };
        assert_eq!(bound.told(1, &mut report), wins, "{row}");
        assert!(bound.said.load(Ordering::Relaxed), "{row}");
        assert_eq!(report.exit, 5, "{row}");
        if wins {
            assert_eq!(report.stop_line.as_deref(), Some(line), "{row}");
            assert!(report.shown_findings().next().is_none(), "{row}");
        } else {
            assert_eq!(report.shown_findings().map(String::as_str).collect::<Vec<_>>(), [line], "{row}");
            assert_eq!(report.stop_line, None, "{row}");
        }
    }
}
