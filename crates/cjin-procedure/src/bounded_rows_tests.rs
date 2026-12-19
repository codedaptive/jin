use crate::bounded_rows::{BoundedRows, CHECK_BUDGET, UNCHECKED};
use cjin_rows::{ReadRows, Row, RowSource};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};
use std::time::{Duration, SystemTime};

struct Rows {
    calls: AtomicUsize,
}

impl RowSource for Rows {
    fn top(&self) -> &Path {
        Path::new("/")
    }

    fn private(&self, _path: &Path) -> bool {
        false
    }

    fn declared_outside(&self, _path: &Path) -> bool {
        false
    }

    fn forget(&self) {}

    fn now(&self, kind: &str, name: &str) -> Row {
        Row::new(kind, name, "hash")
    }

    fn current(&self, row: &Row) -> String {
        self.calls.fetch_add(1, Ordering::SeqCst);
        row.hash.clone()
    }

    fn list_rows(&self, _root: &str) -> Vec<Row> {
        Vec::new()
    }

    fn rows_from_reads(
        &self,
        _reads: &BTreeSet<PathBuf>,
        _kinds: &BTreeMap<PathBuf, &'static str>,
        _tracked: &BTreeSet<String>,
        _created: &BTreeSet<PathBuf>,
    ) -> ReadRows {
        ReadRows { rows: Vec::new(), untracked: Vec::new(), outputs: BTreeSet::new() }
    }

    fn changed_since(&self, _rows: &[Row], _started: SystemTime) -> Option<String> {
        None
    }
}

#[test]
fn checked_now_respects_the_budget_and_keeps_confirmed_answers() {
    for (names, answers, checked, unchecked) in [
        (vec!["one"], vec!["hash"], 1, 0),
        (vec!["one", "two", "one", "three"], vec!["hash", "hash", "hash", UNCHECKED], 2, 1),
    ] {
        let rows = Rows { calls: AtomicUsize::new(0) };
        let ticks = AtomicU64::new(0);
        let clock = || Duration::from_secs(ticks.fetch_add(30, Ordering::SeqCst));
        let bounded = BoundedRows::new(&rows, &clock, CHECK_BUDGET);
        for (name, answer) in names.iter().zip(answers) {
            assert_eq!(bounded.checked_now("wt", name), answer, "{name}");
        }
        assert_eq!(bounded.checked(), checked);
        assert_eq!(bounded.unchecked(), unchecked);
    }
}

#[test]
fn deadline_counts_a_listing_once_across_both_reads() {
    let rows = Rows { calls: AtomicUsize::new(0) };
    let ticks = AtomicU64::new(0);
    let clock = || Duration::from_secs(ticks.fetch_add(20, Ordering::SeqCst));
    let bounded = BoundedRows::new(&rows, &clock, CHECK_BUDGET);
    let first = Row::new("list", "src", "first");
    let second = Row::new("list", "src", "second");
    assert_eq!(bounded.checked_now("list", "src"), "hash");
    assert_eq!(bounded.current(&first), "first");
    assert_eq!(bounded.current(&second), "second");
    assert_eq!(bounded.checked_now("list", "tests"), UNCHECKED);
    assert_eq!(bounded.current(&first), "first");
    assert_eq!(bounded.current(&second), "second");
    assert_eq!(bounded.checked_now("list", "src"), "hash");
    let deadline = bounded.deadline().unwrap();
    assert_eq!((deadline.rows_to_check, deadline.rows_checked), (2, 1));
}

#[test]
fn missed_listing_stays_unchecked_after_disarm() {
    let rows = Rows { calls: AtomicUsize::new(0) };
    let bounded = BoundedRows::new(&rows, &|| Duration::ZERO, Duration::ZERO);
    assert_eq!(bounded.checked_now("list", "src"), UNCHECKED);
    bounded.disarm();
    assert_eq!(bounded.current(&Row::new("list", "src", "stored")), UNCHECKED);
    assert_eq!(rows.calls.load(Ordering::SeqCst), 0);
}

#[test]
fn current_stops_checking_once_the_budget_is_spent() {
    assert_eq!(CHECK_BUDGET, Duration::from_secs(60));
    assert_ne!(UNCHECKED, cjin_rows::ABSENT);
    for (name, answers, checked, unchecked, repeat) in [
        ("partial check kept", vec!["h1", "h2", "h3", "h4", "h5", "h6", UNCHECKED, UNCHECKED, UNCHECKED, UNCHECKED], 6, 4, true),
        ("within budget", vec!["h1", "h2", "h3"], 3, 0, false),
    ] {
        let rows = Rows { calls: AtomicUsize::new(0) };
        let ticks = AtomicU64::new(0);
        let clock = || Duration::from_secs(ticks.fetch_add(10, Ordering::SeqCst));
        let bounded = BoundedRows::new(&rows, &clock, CHECK_BUDGET);
        bounded.at("zone:a", "zut");
        let inputs: Vec<Row> = (1..=answers.len()).map(|i| Row::new("wt", format!("src/f{i}.rs"), format!("h{i}"))).collect();
        for (row, expected) in inputs.iter().zip(&answers) {
            assert_eq!(bounded.current(row), *expected, "{name}: {}", row.name);
        }
        if repeat {
            for (row, expected) in inputs.iter().zip(&answers) {
                assert_eq!(bounded.current(row), *expected, "{name}: repeated {}", row.name);
            }
        }
        assert_eq!(rows.calls.load(Ordering::SeqCst), checked, "{name}: inner calls");
        assert_eq!(bounded.unchecked(), unchecked, "{name}: distinct unchecked");
        assert_eq!(bounded.checked(), checked, "{name}: distinct checked");
        if repeat {
            bounded.disarm();
            assert_eq!(bounded.current(&inputs[6]), UNCHECKED, "{name}: refused row after disarm");
            assert_eq!(rows.calls.load(Ordering::SeqCst), 6, "{name}: refused row made no inner call");
            assert_eq!(bounded.current(&Row::new("wt", "src/f11.rs", "h11")), "h11", "{name}: new row after disarm");
            assert_eq!(rows.calls.load(Ordering::SeqCst), 7, "{name}: new row delegated");
            assert_eq!(bounded.deadline(), Some(cjin_report::CheckDeadline {
                rows_to_check: 10, rows_checked: 6, node: "zone:a".into(), level: "zut".into(), seconds_in: 60.0,
            }), "{name}: deadline");
        } else {
            assert_eq!(bounded.deadline(), None, "{name}: deadline");
        }
    }
}
