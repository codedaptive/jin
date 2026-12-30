use crate::{settled_events::settled_events, Execution};
use cjin_rows::{ReadRows, Row, RowSource, DIRECTORY, STAT};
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
    fn now(&self, kind: &str, name: &str) -> Row {
        Row::new(kind, name, if kind == STAT && name == "a/newpkg" { DIRECTORY } else { "hash" })
    }
    fn current(&self, row: &Row) -> String { row.hash.clone() }
    fn list_rows(&self, _: &str) -> Vec<Row> { vec![] }
    fn rows_from_reads(&self, _: &BTreeSet<PathBuf>, _: &BTreeMap<PathBuf, &'static str>, _: &BTreeSet<PathBuf>, _: &BTreeSet<String>, _: &BTreeSet<PathBuf>) -> ReadRows { unreachable!() }
    fn changed_since(&self, _: &[Row], _: SystemTime, _: Option<&cjin_rows::RunEvidence>) -> Option<String> { None }
}

#[test]
fn settled_events_prunes_written_and_named_independently() {
    let top = tempfile::tempdir().unwrap();
    std::fs::create_dir_all(top.path().join("a/newpkg")).unwrap();
    std::fs::write(top.path().join("stale.txt"), "stale").unwrap();
    tracer_fake::settle(top.path(), None);
    let stale_started = SystemTime::now();
    let source = Source(top.path().to_path_buf());
    let tracer = Fake::new([]);
    let ctx = Execution {
        config: &Default::default(), tracked: &BTreeSet::new(), evaluator: &source,
        state: top.path(), tracer: &tracer, tools: None, events: None,
        permit: &cjin_runner::Allowance::new(&cjin_runner::Unbounded, &cjin_runner::ChecksPassed),
    };
    let mut failed = Vec::new();
    for (label, written, named, outputs, expected_written, expected_named, started) in [
        ("new folder holding only a cache", &["a/newpkg", "a/newpkg/__pycache__/m.pyc"][..],
            &["a/newpkg", "a/newpkg/__pycache__/m.pyc"][..], &[][..], &[][..], &["a/newpkg"][..], SystemTime::UNIX_EPOCH),
        ("build output", &[][..], &["out.txt"][..], &["out.txt"][..], &[][..], &[][..], SystemTime::UNIX_EPOCH),
        ("stale", &[][..], &["stale.txt"][..], &[][..], &[][..], &[][..], stale_started),
        ("gone", &[][..], &["missing"][..], &[][..], &[][..], &["missing"][..], SystemTime::UNIX_EPOCH),
    ] {
        if label == "stale" && !cfg!(unix) { continue; }
        let set = |names: &[&str]| names.iter().map(|name| (*name).to_owned()).collect::<BTreeSet<_>>();
        let mut changes = cjin_rows::WatchedChanges { written: set(written), named: set(named), lost: false, late: false, mark_error: None };
        settled_events(&ctx, &mut changes, &set(outputs), &mut BTreeSet::new(), started);
        if changes.written != set(expected_written) || changes.named != set(expected_named) {
            failed.push((label, changes.written, changes.named));
        }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}
