use crate::{legacy_watcher::LegacyWatcher, Execution};
use cjin_rows::{ReadRows, Row, RowSource, LIST, WT};
use cjin_runner::{ListingError, MetFault, StopKind, Unkept};
use cjin_cases::ToolFault;
use std::time::Instant;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::time::SystemTime;
use tracer_fake::Fake;

struct Source(PathBuf);

impl RowSource for Source {
    fn top(&self) -> &Path { &self.0 }
    fn private(&self, _: &Path) -> bool { false }
    fn declared_outside(&self, _: &Path) -> bool { false }
    fn forget(&self) {}
    fn now(&self, kind: &str, name: &str) -> Row { Row::new(kind, name, "hash") }
    fn current(&self, row: &Row) -> String { row.hash.clone() }
    fn list_rows(&self, root: &str) -> Vec<Row> { vec![Row::new(LIST, root, "hash")] }
    fn rows_from_reads(&self, _: &BTreeSet<PathBuf>, _: &BTreeMap<PathBuf, &'static str>, _: &BTreeSet<PathBuf>, _: &BTreeSet<String>, _: &BTreeSet<PathBuf>) -> ReadRows { unreachable!() }
    fn changed_since(&self, _: &[Row], _: SystemTime, _: Option<&cjin_rows::RunEvidence>) -> Option<String> { None }
}

#[test]
fn changed_first_judges_supplied_and_listing_rows() {
    let listing = ListingError::Fatal("1:cargo build failed".into());
    let bound = ListingError::Pending {
        message: "bound reached".into(), tracer_reason: None, tests: vec![],
        stop: Some(StopKind::Bound), faults: vec![], unkept: None,
    };
    let tool = ListingError::Pending {
        message: "cargo unavailable".into(), tracer_reason: Some("tracer lost input".into()), tests: vec!["r:carried".into()],
        stop: None, faults: vec![MetFault { fault: ToolFault::new("tool-missing", "run manually"),
            cause: "cargo unavailable".into(), met: Instant::now() }], unkept: None,
    };
    let timeout = ListingError::Pending {
        message: "deadline reached".into(), tracer_reason: None, tests: vec![], stop: None,
        faults: vec![MetFault { fault: ToolFault::new("listing-timeout", "extend the limit"),
            cause: "deadline reached".into(), met: Instant::now() }], unkept: None,
    };
    let mut failed = Vec::new();
    for (label, event, lost, error, expected) in [
        ("unchanged", None, Some(false), &listing, None),
        ("lost event", None, Some(true), &listing, Some("the worktree (a file event was lost)")),
        ("bound before change", None, None, &bound, None),
        ("own deadline", None, None, &timeout, None),
        ("tool fault unchanged", None, Some(false), &tool, None),
    ] {
        let result = std::panic::catch_unwind(|| {
        let source = Source(PathBuf::from("/missing-changed-first-test"));
        let tracer = Fake::new([]);
        let events = |_| cjin_rows::WatchedChanges {
            written: event.into_iter().map(str::to_owned).collect(),
            lost: lost.expect("ended listing queried the end look"), ..Default::default()
        };
        let watcher = LegacyWatcher(&events);
        let ctx = Execution { config: &Default::default(), tracked: &BTreeSet::new(), evaluator: &source,
            state: Path::new("/state"), tracer: &tracer, tools: None, events: Some(&watcher),
            permit: &cjin_runner::Allowance::new(&cjin_runner::Unbounded, &cjin_runner::ChecksPassed) };
        let rows = [Row::new(WT, "src/a.rs", "hash")];
        let tests = vec!["r:sample::test".to_string()];
        let actual = ctx.changed_first(SystemTime::UNIX_EPOCH, Instant::now(), "sample", &rows, &tests, error.clone(), None);
        match expected {
            None => assert_eq!(&actual, error, "{label}"),
            Some(file) => assert_eq!(actual, ListingError::Pending {
                message: format!("{file} changed while Listing sample ran; tests left: r:sample::test (1)."),
                tracer_reason: None, tests: vec!["r:sample::test".into()],
                stop: None, faults: vec![], unkept: Some(Unkept::Changed(file.into())),
            }, "{label}"),
        }
        });
        if result.is_err() { failed.push(label); }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}

mod integration {
    use super::*;

    #[test]
    fn changed_first_judges_supplied_and_listing_rows() {
        let since = Instant::now();
        let met = MetFault { fault: ToolFault::new("tool-missing", "run manually"),
            cause: "cargo unavailable".into(), met: Instant::now() };
        let tool = ListingError::Pending { message: "cargo unavailable".into(), tracer_reason: Some("tracer lost input".into()),
            tests: vec!["r:carried".into()], stop: None, faults: vec![met.clone()], unkept: None };
        let stop = ListingError::Pending { message: "bound reached".into(), tracer_reason: None,
            tests: vec!["r:carried".into()], stop: Some(StopKind::Bound), faults: vec![met.clone()], unkept: None };
        let mut failed = Vec::new();
        for (label, event, error, expected_file) in [
            ("source", "src/a.rs", ListingError::Fatal("1:cargo build failed".into()), Some("src/a.rs")),
            ("listing", "sample/new.rs", ListingError::Fatal("1:cargo build failed".into()), Some("sample")),
            ("own-end fault", "src/a.rs", ListingError::Pending { message: "cargo unavailable".into(), tracer_reason: None,
                tests: vec!["r:carried".into()], stop: None, faults: vec![met.clone()], unkept: None }, Some("src/a.rs")),
            ("fault at listing start", "src/a.rs", ListingError::Pending { message: "listing failed".into(), tracer_reason: None,
                tests: vec![], stop: None, faults: vec![MetFault { met: since, ..met.clone() }], unkept: None }, Some("src/a.rs")),
            ("listing fault", "src/a.rs", ListingError::Pending { message: "listing failed".into(), tracer_reason: None,
                tests: vec![], stop: None, faults: vec![], unkept: None }, Some("src/a.rs")),
            ("tool fault", "src/a.rs", tool.clone(), Some("src/a.rs")),
            ("stop", "src/a.rs", stop.clone(), None),
        ] {
            let result = std::panic::catch_unwind(|| {
            let tmp = tempfile::tempdir().unwrap();
            let source = Source(tmp.path().to_path_buf());
            let tracer = Fake::new([]);
            let events = |_| cjin_rows::WatchedChanges {
                written: [event.to_owned()].into(),
                named: if label == "listing" { [event.to_owned()].into() } else { Default::default() },
                lost: false, late: false, mark_error: None,
            };
            let watcher = LegacyWatcher(&events);
            let ctx = Execution { config: &Default::default(), tracked: &BTreeSet::new(), evaluator: &source,
                state: Path::new("/state"), tracer: &tracer, tools: None, events: Some(&watcher),
            permit: &cjin_runner::Allowance::new(&cjin_runner::Unbounded, &cjin_runner::ChecksPassed) };
            let rows = [Row::new(WT, "src/a.rs", "hash")];
            let tests = vec!["r:sample::test".to_string()];
            let actual = ctx.changed_first(SystemTime::UNIX_EPOCH, since, "sample", &rows, &tests, error.clone(), None);
            let expected = match expected_file {
                None => error,
                Some(file) if label == "tool fault" => ListingError::Pending {
                    message: "src/a.rs changed while Listing sample ran; tests left: r:sample::test (1).".into(),
                    tracer_reason: Some("tracer lost input".into()), tests: vec!["r:carried".into()], stop: None,
                    faults: vec![met.clone()], unkept: Some(Unkept::Changed(file.into())),
                },
                Some(file) => ListingError::Pending {
                    message: format!("{file} changed while Listing sample ran; tests left: r:sample::test (1)."),
                    tracer_reason: None, tests, stop: None, faults: vec![], unkept: Some(Unkept::Changed(file.into())),
                },
            };
            assert_eq!(actual, expected, "{label}");
            });
            if result.is_err() { failed.push(label); }
        }
        assert!(failed.is_empty(), "failed rows: {failed:?}");
    }
}
