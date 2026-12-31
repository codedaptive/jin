use crate::bounded_rows::{BoundedRows, CHECK_BUDGET};
use cjin_rows::UNCHECKED;
use cjin_rows::{ReadRows, Row, RowSource, RunEvidence};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};
use std::sync::Mutex;
use std::time::{Duration, SystemTime};

#[derive(Default)]
pub(super) struct Rows {
    calls: AtomicUsize,
    list_calls: AtomicUsize,
    walks: AtomicUsize,
    evidence: Mutex<Vec<Option<RunEvidence>>>,
    outside_fault: Option<String>,
    ticks: AtomicU64,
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

    fn passed_over(&self, rel: &str) -> bool {
        rel == "skip/me"
    }

    fn forget(&self) {}

    fn walk_outside_again(&self) {
        self.walks.fetch_add(1, Ordering::SeqCst);
    }

    fn outside_files(&self) -> Vec<String> {
        vec!["/outside/a".into(), "/outside/b".into()]
    }

    fn outside_fault(&self) -> Option<String> {
        self.outside_fault.clone()
    }

    fn now(&self, kind: &str, name: &str) -> Row {
        Row::new(kind, name, "hash")
    }

    fn current(&self, row: &Row) -> String {
        self.calls.fetch_add(1, Ordering::SeqCst);
        row.hash.clone()
    }

    fn list_rows(&self, root: &str) -> Vec<Row> {
        self.list_calls.fetch_add(1, Ordering::SeqCst);
        self.ticks.fetch_add(61, Ordering::SeqCst);
        vec![Row::new("list", root, "h-root"), Row::new("list", format!("{root}/a"), "h-a")]
    }

    fn rows_from_reads(
        &self,
        _reads: &BTreeSet<PathBuf>,
        _kinds: &BTreeMap<PathBuf, &'static str>,
        _failed_reads: &BTreeSet<PathBuf>,
        _tracked: &BTreeSet<String>,
        _created: &BTreeSet<PathBuf>,
    ) -> ReadRows {
        ReadRows { rows: Vec::new(), untracked: Vec::new(), outputs: BTreeSet::new() }
    }

    fn changed_since(&self, _: &[Row], _: SystemTime, evidence: Option<&RunEvidence>) -> Option<String> {
        self.evidence.lock().unwrap().push(evidence.cloned());
        None
    }
}

#[test]
fn changed_since_forwards_each_runs_evidence_unchanged() {
    let rows = Rows::default();
    let bounded = BoundedRows::new(&rows, &|| Duration::ZERO, CHECK_BUDGET);
    let traced = RunEvidence {
        created: BTreeSet::from(["/work/new".into()]),
        removed: BTreeSet::from(["/work/gone".into()]),
        renamed: BTreeMap::from([("/work/to".into(), "/work/from".into())]),
        unresolved: BTreeSet::from(["/work/new".into()]),
    };
    let runs = [Some(traced), None, Some(RunEvidence::default())];
    for evidence in &runs {
        let _ = bounded.changed_since(&[], SystemTime::UNIX_EPOCH, evidence.as_ref());
    }
    assert_eq!(rows.evidence.lock().unwrap().as_slice(), &runs);
}

#[test]
fn passed_over_is_forwarded_to_the_source() {
    let rows = Rows::default();
    let clock = || Duration::ZERO;
    let bounded = BoundedRows::new(&rows, &clock, CHECK_BUDGET);
    let mut failures = Vec::new();
    for (rel, expected) in [("skip/me", true), ("src/a.rs", false)] {
        let actual = bounded.passed_over(rel);
        if actual != expected {
            failures.push((rel, expected, actual));
        }
    }
    assert!(failures.is_empty(), "failed rows (path, expected, actual): {failures:?}");
}

#[test]
fn walk_outside_again_is_forwarded_to_the_source() {
    let rows = Rows::default();
    let clock = || Duration::from_secs(rows.ticks.load(Ordering::SeqCst));
    let bounded = BoundedRows::new(&rows, &clock, CHECK_BUDGET);
    bounded.walk_outside_again();
    assert_eq!(rows.walks.load(Ordering::SeqCst), 1);
}

#[test]
fn outside_files_is_forwarded_to_the_source() {
    let rows = Rows::default();
    let clock = || Duration::ZERO;
    let bounded = BoundedRows::new(&rows, &clock, CHECK_BUDGET);
    assert_eq!(bounded.outside_files(), vec!["/outside/a".to_string(), "/outside/b".to_string()]);
}

#[test]
fn outside_fault_preserves_the_source_error_without_spending_the_budget() {
    let text = "4:~/x\ntool fault: no-home";
    let rows = Rows { outside_fault: Some(text.into()), ..Rows::default() };
    let bounded = BoundedRows::new(&rows, &|| Duration::ZERO, Duration::ZERO);
    assert_eq!(bounded.outside_fault().as_deref(), Some(text));
    assert_eq!(bounded.deadline(), None);
}

#[test]
fn list_rows_walk_counts_against_the_budget() {
    for (armed, answer, calls, deadline) in [
        (false, "h-new", 1, None),
        (true, UNCHECKED, 0, Some(cjin_report::CheckDeadline {
            rows_to_check: 1, rows_checked: 0, node: "zone:a".into(), level: "zut".into(), seconds_in: 61.0,
        })),
    ] {
        let rows = Rows::default();
        let clock = || Duration::from_secs(rows.ticks.load(Ordering::SeqCst));
        let bounded = BoundedRows::new(&rows, &clock, CHECK_BUDGET);
        bounded.at("zone:a", "zut");
        if !armed {
            bounded.disarm();
        }
        assert_eq!(bounded.list_rows("root"), vec![
            Row::new("list", "root", "h-root"), Row::new("list", "root/a", "h-a"),
        ], "armed={armed}");
        assert_eq!(bounded.current(&Row::new("wt", "new", "h-new")), answer, "armed={armed}");
        assert_eq!(rows.calls.load(Ordering::SeqCst), calls, "armed={armed}");
        assert_eq!(bounded.deadline(), deadline, "armed={armed}");
    }
}

#[test]
fn a_fresh_listing_walk_runs_past_the_deadline() {
    let rows = Rows::default();
    let ticks = AtomicU64::new(0);
    let clock = || Duration::from_secs(ticks.fetch_add(61, Ordering::SeqCst));
    let bounded = BoundedRows::new(&rows, &clock, CHECK_BUDGET);
    assert_eq!(bounded.current(&Row::new("wt", "first", "h-first")), "h-first");
    assert_eq!(bounded.current(&Row::new("wt", "second", "h-second")), UNCHECKED);
    let listed = bounded.list_rows("root");
    assert_eq!(listed, vec![Row::new("list", "root", "h-root"), Row::new("list", "root/a", "h-a")]);
    assert_eq!(rows.list_calls.load(Ordering::SeqCst), 1);
    assert!(listed.iter().all(|row| row.hash != UNCHECKED));
}

#[test]
fn checked_now_respects_the_budget_and_keeps_confirmed_answers() {
    for (names, answers, checked, unchecked) in [
        (vec!["one"], vec!["hash"], 1, 0),
        (vec!["one", "two", "one", "three"], vec!["hash", "hash", "hash", UNCHECKED], 2, 1),
    ] {
        let rows = Rows::default();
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
fn current_stops_checking_once_the_budget_is_spent() {
    assert_eq!(CHECK_BUDGET, Duration::from_secs(60));
    assert_ne!(UNCHECKED, cjin_rows::ABSENT);
    for (name, answers, checked, unchecked, repeat) in [
        ("partial check kept", vec!["h1", "h2", "h3", "h4", "h5", "h6", UNCHECKED, UNCHECKED, UNCHECKED, UNCHECKED], 6, 4, true),
        ("within budget", vec!["h1", "h2", "h3"], 3, 0, false),
    ] {
        let rows = Rows::default();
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

#[test]
fn check_reads_unbudgeted_inside_the_gone_file_look() {
    let mut failures = Vec::new();
    for (case, spent, disarmed) in [("fresh", false, false), ("armed", true, false), ("disarmed", true, true)] {
        let rows = Rows::default();
        let ticks = AtomicU64::new(0);
        let clock = || Duration::from_secs(ticks.fetch_add(61, Ordering::SeqCst));
        let bounded = BoundedRows::new(&rows, &clock, CHECK_BUDGET);
        let look = |row: &Row| cjin_discovery::during_look(|| bounded.current(row));
        let mut check = |property: &str, passes: bool| {
            if !passes {
                failures.push(format!("{case}: {property}"));
            }
        };
        if !spent {
            let late = Row::new("wt", "late", "late-hash");
            let other = Row::new("wt", "other", "other-hash");
            check("late read", look(&late) == "late-hash");
            check("no deadline", bounded.deadline().is_none());
            check("no memo", bounded.checked() == 0);
            check("no misses", bounded.unchecked() == 0);
            check("budget intact", bounded.current(&other) == "other-hash");
            continue;
        }
        let first = Row::new("wt", "first", "first-hash");
        let gone = Row::new("wt", "gone", "gone-hash");
        let never = Row::new("wt", "never", "never-hash");
        check("first read", bounded.current(&first) == "first-hash");
        check("first memoized", bounded.checked() == 1);
        check("look before the deadline", look(&gone) == "gone-hash");
        check("look fires no deadline", bounded.deadline().is_none());
        check("look marks nothing missed", bounded.unchecked() == 0);
        check("look memoizes nothing", bounded.checked() == 1);
        check("gone skipped", bounded.current(&gone) == UNCHECKED);
        if disarmed {
            bounded.disarm();
        }
        let deadline = bounded.deadline();
        check("deadline fired", deadline.is_some());
        check("gone missed", bounded.unchecked() == 1);
        for row in [&first, &never, &gone] {
            let calls = rows.calls.load(Ordering::SeqCst);
            for (property, passes) in [
                ("answer", look(row) == row.hash),
                ("source read", rows.calls.load(Ordering::SeqCst) == calls + 1),
                ("deadline", bounded.deadline() == deadline),
                ("checked", bounded.checked() == 1),
                ("unchecked", bounded.unchecked() == 1),
            ] {
                check(&format!("{} {property}", row.hash), passes);
            }
        }
        check("gone still skipped", bounded.current(&gone) == UNCHECKED);
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
