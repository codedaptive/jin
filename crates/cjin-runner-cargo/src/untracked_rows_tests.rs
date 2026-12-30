// codechi:test zut
use super::*;
use cjin_rows::{ReadRows, STAT};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

struct Source;

impl RowSource for Source {
    fn top(&self) -> &Path { Path::new("/repo") }
    fn declared_outside(&self, path: &Path) -> bool { path == Path::new("/repo/external") }
    fn private(&self, _: &Path) -> bool { unreachable!() }
    fn forget(&self) { unreachable!() }
    fn now(&self, _: &str, _: &str) -> Row { unreachable!() }
    fn current(&self, _: &Row) -> String { unreachable!() }
    fn list_rows(&self, _: &str) -> Vec<Row> { unreachable!() }
    fn rows_from_reads(&self, _: &BTreeSet<PathBuf>, _: &BTreeMap<PathBuf, &'static str>,
        _: &BTreeSet<PathBuf>, _: &BTreeSet<String>, _: &BTreeSet<PathBuf>) -> ReadRows { unreachable!() }
    fn changed_since(&self, _: &[Row], _: SystemTime, _: Option<&cjin_rows::RunEvidence>) -> Option<String> { unreachable!() }
}

#[test]
fn only_untracked_worktree_files_are_named() {
    let known = [String::from("tracked")].into();
    for (case, row, expected) in [
        ("tracked", Row::new(WT, "tracked", "hash"), vec![]),
        ("untracked", Row::new(WT, "local", "hash"), vec!["local"]),
        ("absent", Row::new(WT, "local", ABSENT), vec![]),
        ("directory", Row::new(WT, "local", DIRECTORY), vec![]),
        ("unreadable", Row::new(WT, "local", "unreadable:3:1.000000000"), vec![]),
        ("stat", Row::new(STAT, "local", "hash"), vec![]),
        ("declared outside", Row::new(WT, "external", "hash"), vec![]),
    ] {
        assert_eq!(untracked_rows(&[row], &known, &Source), expected, "{case}");
    }
}
