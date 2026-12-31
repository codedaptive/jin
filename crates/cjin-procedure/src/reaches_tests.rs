use crate::reaches::reaches;
use cjin_repo::FileStates;
use cjin_rows::{ReadRows, Row, RowSource, RunEvidence, OUT, STAT, WT};
use cjin_store::Receipt;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::time::SystemTime;

struct Rows;

impl RowSource for Rows {
    fn top(&self) -> &Path { Path::new("/") }
    fn private(&self, _: &Path) -> bool { false }
    fn declared_outside(&self, path: &Path) -> bool { path == Path::new("/moved.toml") || path == Path::new("/still.toml") }
    fn forget(&self) {}
    fn now(&self, kind: &str, name: &str) -> Row { Row::new(kind, name, "now") }
    fn current(&self, _: &Row) -> String { "now".into() }
    fn list_rows(&self, _: &str) -> Vec<Row> { Vec::new() }
    fn rows_from_reads(
        &self, _: &BTreeSet<PathBuf>, _: &BTreeMap<PathBuf, &'static str>,
        _: &BTreeSet<PathBuf>, _: &BTreeSet<String>, _: &BTreeSet<PathBuf>,
    ) -> ReadRows {
        ReadRows { rows: Vec::new(), untracked: Vec::new(), outputs: BTreeSet::new() }
    }
    fn changed_since(&self, _: &[Row], _: SystemTime, _: Option<&RunEvidence>) -> Option<String> { None }
}

fn states(files: &[(&str, &str)]) -> BTreeMap<String, String> {
    files.iter().map(|(name, state)| (name.to_string(), state.to_string())).collect()
}

#[test]
fn reaches_by_recorded_state() {
    let receipt = Receipt::new(
        "zone:a".into(), "zut".into(), "code".into(),
        states(&[("a/still.toml", "now"), ("a/edited.toml", "old"),
            ("a/unreadable", "unreadable:3:x"), ("a/to_unreadable", "1"), ("a/to_readable", "unreadable:3:x")]),
        states(&[("/still.toml", "now"), ("/moved.toml", "old"),
            ("/undeclared.toml", "old"), ("/undeclared-unreadable.toml", "unreadable:3:x")]),
        vec![], vec![],
    ).unwrap();
    let now = FileStates(states(&[("a/still.toml", "now"), ("a/edited.toml", "now"), ("Cargo.toml", "now"),
        ("a/unreadable", "unreadable:3:x"), ("a/to_unreadable", "unreadable:3:x"), ("a/to_readable", "1")]));
    let mut failures = Vec::new();
    for (label, receipt, kind, name, expected) in [
        ("recorded, unchanged", Some(&receipt), WT, "a/still.toml", false),
        ("recorded, changed", Some(&receipt), WT, "a/edited.toml", true),
        ("same unreadable", Some(&receipt), WT, "a/unreadable", true),
        ("readable to unreadable", Some(&receipt), WT, "a/to_unreadable", true),
        ("unreadable to readable", Some(&receipt), WT, "a/to_readable", true),
        ("not in the receipt", Some(&receipt), WT, "Cargo.toml", true),
        ("no receipt", None, WT, "a/still.toml", true),
        ("outside recorded, unmoved", Some(&receipt), OUT, "/still.toml", false),
        ("outside recorded, moved", Some(&receipt), OUT, "/moved.toml", true),
        ("outside undeclared, changed", Some(&receipt), OUT, "/undeclared.toml", false),
        ("outside undeclared, unreadable hash", Some(&receipt), OUT, "/undeclared-unreadable.toml", false),
        ("outside not in the receipt", Some(&receipt), OUT, "/unknown.toml", true),
        ("another kind", Some(&receipt), STAT, "a/edited.toml", false),
    ] {
        let actual = reaches(&Row::new(kind, name, "now"), receipt, &now, &Rows);
        if actual != expected {
            failures.push((label, actual, expected));
        }
    }
    assert!(failures.is_empty(), "{failures:?}");
}
