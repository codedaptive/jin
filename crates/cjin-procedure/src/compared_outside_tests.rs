use crate::compared_outside::compared_outside;
use cjin_rows::{ReadRows, Row, RowSource, RunEvidence};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::time::SystemTime;

struct Rows;

impl RowSource for Rows {
    fn top(&self) -> &Path { Path::new("/") }
    fn private(&self, _: &Path) -> bool { false }
    fn declared_outside(&self, path: &Path) -> bool { path == Path::new("/declared") }
    fn forget(&self) {}
    fn now(&self, _: &str, _: &str) -> Row { unreachable!() }
    fn current(&self, _: &Row) -> String { unreachable!() }
    fn list_rows(&self, _: &str) -> Vec<Row> { unreachable!() }
    fn rows_from_reads(
        &self, _: &BTreeSet<PathBuf>, _: &BTreeMap<PathBuf, &'static str>,
        _: &BTreeSet<PathBuf>, _: &BTreeSet<String>, _: &BTreeSet<PathBuf>,
    ) -> ReadRows { unreachable!() }
    fn changed_since(&self, _: &[Row], _: SystemTime, _: Option<&RunEvidence>) -> Option<String> { unreachable!() }
}

#[test]
fn compares_declared_or_unreadable_names() {
    for (path, expected) in [
        ("/declared", true),
        ("/undeclared", false),
        ("/undeclared-\\xff", true),
        ("/undeclared\u{FFFD}", true),
        ("/a\\\\b", false),
    ] {
        assert_eq!(compared_outside(&Rows, path), expected, "{path:?}");
    }
}
