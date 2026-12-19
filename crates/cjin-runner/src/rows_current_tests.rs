// codechi:test zut
use super::rows_current;
use cjin_rows::{ReadRows, Row, RowSource};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::time::SystemTime;

struct Source(Option<&'static str>);

impl RowSource for Source {
    fn top(&self) -> &Path { Path::new("/nonexistent-rows-current") }
    fn private(&self, _: &Path) -> bool { false }
    fn declared_outside(&self, _: &Path) -> bool { false }
    fn forget(&self) {}
    fn now(&self, kind: &str, name: &str) -> Row { Row::new(kind, name, "fixed") }
    fn current(&self, row: &Row) -> String {
        if self.0 == Some(row.name.as_str()) { "changed".into() } else { row.hash.clone() }
    }
    fn list_rows(&self, _: &str) -> Vec<Row> { vec![] }
    fn rows_from_reads(
        &self, _: &BTreeSet<PathBuf>, _: &BTreeMap<PathBuf, &'static str>, _: &BTreeSet<String>, _: &BTreeSet<PathBuf>,
    ) -> ReadRows {
        ReadRows { rows: vec![], untracked: vec![], outputs: BTreeSet::new() }
    }
    fn changed_since(&self, _: &[Row], _: SystemTime) -> Option<String> { None }
}

#[test]
fn rows_current_checks_every_row() {
    let mut failures = Vec::new();
    for (name, rows, changed, expected) in [
        ("all_current", vec![Row::new("wt", "a", "fixed"), Row::new("wt", "b", "fixed")], None, true),
        ("one_changed", vec![Row::new("wt", "a", "fixed"), Row::new("wt", "b", "fixed")], Some("b"), false),
        ("empty", vec![], None, true),
    ] {
        let result = std::panic::catch_unwind(|| {
            assert_eq!(rows_current(&Source(changed), &rows), expected, "{name}");
        });
        if result.is_err() { failures.push(name); }
    }
    assert!(failures.is_empty(), "failed rows: {failures:?}");
}
