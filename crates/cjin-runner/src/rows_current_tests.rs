// codechi:test zut
use crate::rows_current;
use cjin_rows::{ReadRows, Row, RowSource, STAT, WT};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::time::SystemTime;

struct Source;

impl RowSource for Source {
    fn top(&self) -> &Path { unreachable!() }
    fn private(&self, _: &Path) -> bool { unreachable!() }
    fn declared_outside(&self, _: &Path) -> bool { unreachable!() }
    fn forget(&self) { unreachable!() }
    fn now(&self, _: &str, _: &str) -> Row { unreachable!() }
    fn current(&self, row: &Row) -> String {
        if row.name == "moved" { "changed".into() } else { row.hash.clone() }
    }
    fn list_rows(&self, _: &str) -> Vec<Row> { unreachable!() }
    fn rows_from_reads(
        &self, _: &BTreeSet<PathBuf>, _: &BTreeMap<PathBuf, &'static str>, _: &BTreeSet<PathBuf>, _: &BTreeSet<String>, _: &BTreeSet<PathBuf>,
    ) -> ReadRows {
        unreachable!()
    }
    fn changed_since(&self, _: &[Row], _: SystemTime, _: Option<&cjin_rows::RunEvidence>) -> Option<String> { unreachable!() }
}

#[test]
fn rows_current_never_counts_an_unchecked_or_unreadable_row() {
    let cases = [
        ("none", vec![], true),
        ("readable", vec![Row::new(WT, "a", "abc")], true),
        ("unreadable", vec![Row::new(WT, "a", "unreadable:")], false),
        ("unreadable_dated", vec![Row::new(WT, "a", "unreadable:3:1.000000000")], false),
        ("unchecked", vec![Row::new(STAT, "a", "unchecked")], false),
        ("mixed", vec![Row::new(WT, "a", "abc"), Row::new(WT, "b", "unreadable:")], false),
        ("moved", vec![Row::new(WT, "moved", "abc")], false),
    ];
    let failures: Vec<_> = cases.iter()
        .filter(|(_, rows, want)| rows_current(&Source, rows) != *want)
        .map(|(name, _, _)| *name).collect();
    assert!(failures.is_empty(), "failed: {failures:?}");
}
