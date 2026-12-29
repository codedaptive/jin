use crate::Execution;
use cjin_rows::{ReadRows, Row, RowSource, ENV, LIST, WT};
use cjin_runner::{Discovery, ListingError};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::SystemTime;
use tracer_fake::Fake;

struct Source {
    changed: Option<String>,
    seen: Mutex<Vec<Vec<Row>>>,
    top: PathBuf,
}

impl RowSource for Source {
    fn top(&self) -> &Path { &self.top }
    fn private(&self, _: &Path) -> bool { false }
    fn declared_outside(&self, _: &Path) -> bool { false }
    fn forget(&self) {}
    fn now(&self, kind: &str, name: &str) -> Row { Row::new(kind, name, "hash") }
    fn current(&self, row: &Row) -> String { row.hash.clone() }
    fn list_rows(&self, _: &str) -> Vec<Row> { vec![] }
    fn rows_from_reads(&self, _: &BTreeSet<PathBuf>, _: &BTreeMap<PathBuf, &'static str>, _: &BTreeSet<PathBuf>, _: &BTreeSet<String>, _: &BTreeSet<PathBuf>) -> ReadRows { unreachable!() }
    fn changed_since(&self, rows: &[Row], _: SystemTime) -> Option<String> {
        self.seen.lock().unwrap().push(rows.to_vec());
        self.changed.clone()
    }
}

fn check(label: &str, changed: Option<&str>, events: Option<&str>, lost: bool, has_events: bool,
    expected: Option<&str>, top: &Path, started: SystemTime) {
    let rows = vec![Row::new(WT, "src/a.rs", "a"), Row::new(LIST, "src", "b"), Row::new(ENV, "CI", "c")];
    let tests = vec!["r:sample::test".to_string()];
    let ignored = vec!["r:ignored".to_string()];
    let roles = cjin_cases::FileRoles([("src/a.rs".to_string(), cjin_cases::FileRole::ProductWithTests)].into());
    let discovery = Discovery { rows: rows.clone(), tests: tests.clone(), ignored: ignored.clone(), uncollected: vec![], roles: roles.clone() };
    let source = Source { changed: changed.map(str::to_owned), seen: Mutex::new(Vec::new()), top: top.to_path_buf() };
    let tracer = Fake::new([]);
    let event_fn = |_| cjin_rows::WatchedChanges {
        written: events.into_iter().map(str::to_owned).collect(),
        named: if label == "named child" { events.into_iter().map(str::to_owned).collect() } else { Default::default() },
        lost,
    };
    let ctx = Execution { config: &Default::default(), tracked: &BTreeSet::new(), evaluator: &source,
        state: Path::new("/state"), tracer: &tracer, tools: None,
        events: if has_events { Some(&event_fn) } else { None },
        permit: &cjin_runner::Allowance::new(&cjin_runner::Unbounded, &cjin_runner::ChecksPassed) };
    match (ctx.kept_listing(started, "sample", discovery), expected) {
        (Ok(found), None) => {
            assert_eq!(found.rows, rows, "{label}");
            assert_eq!(found.tests, tests, "{label}");
            assert_eq!(found.ignored, ignored, "{label}");
            assert_eq!(found.roles, roles, "{label}");
        }
        (Err(ListingError::Pending { message, tracer_reason: None, changed: Some(changed), tests: found, stop: None, fault: None }), Some(file)) => {
            assert_eq!(changed, file, "{label}");
            assert_eq!(message, format!("{file} changed while Listing sample ran; tests left: r:sample::test (1)."), "{label}");
            assert_eq!(found, tests, "{label}");
        }
        (Ok(_), Some(file)) => panic!("{label}: expected changed {file}"),
        (Err(error), _) => panic!("{label}: unexpected {error:?}"),
    }
    if !lost && events.is_none() {
        assert_eq!(*source.seen.lock().unwrap(), vec![rows], "{label}");
    }
}

#[test]
fn kept_listing_judges_the_returned_rows() {
    let mut failed = Vec::new();
    for (label, changed, lost, has_events, expected) in [
        ("changed", Some("src/a.rs"), false, true, Some("src/a.rs")),
        ("unchanged", None, false, true, None),
        ("lost", None, true, true, Some("the worktree (a file event was lost)")),
        ("no events unchanged", None, false, false, None),
        ("no events changed", Some("src/a.rs"), false, false, Some("src/a.rs")),
    ] {
        if std::panic::catch_unwind(|| check(label, changed, None, lost, has_events, expected,
            Path::new("/missing-kept-listing-test"), SystemTime::UNIX_EPOCH)).is_err() {
            failed.push(label);
        }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}

mod integration {
    use super::*;

    #[test]
    fn kept_listing_judges_the_returned_rows() {
        let mut failed = Vec::new();
        for (label, event, expected) in [
            ("named file", "src/a.rs", Some("src/a.rs")),
            ("named child", "src/new.rs", Some("src")),
            ("named environment", "CI", None),
            ("bytecode cache", "src/__pycache__", None),
            #[cfg(unix)]
            ("pre-start file", "src/a.rs", None),
        ] {
            let result = std::panic::catch_unwind(|| {
                let tmp = tempfile::tempdir().unwrap();
                std::fs::create_dir_all(tmp.path().join("src")).unwrap();
                std::fs::write(tmp.path().join("src/a.rs"), "source").unwrap();
                let started = if label == "pre-start file" { SystemTime::now() + std::time::Duration::from_secs(3600) } else { SystemTime::UNIX_EPOCH };
                check(label, None, Some(event), false, true, expected, tmp.path(), started);
            });
            if result.is_err() { failed.push(label); }
        }
        assert!(failed.is_empty(), "failed rows: {failed:?}");
    }
}
