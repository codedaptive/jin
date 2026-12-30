// codechi:test zut
use super::{dep_rows, DepRows};
use cjin_rows::{ReadRows, Row, RowSource, WT};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::time::SystemTime;

struct Source(PathBuf);

impl RowSource for Source {
    fn top(&self) -> &Path { &self.0 }
    fn private(&self, _: &Path) -> bool { false }
    fn declared_outside(&self, _: &Path) -> bool { false }
    fn forget(&self) {}
    fn now(&self, kind: &str, name: &str) -> Row { Row::new(kind, name, "fixed-hash") }
    fn current(&self, row: &Row) -> String { row.hash.clone() }
    fn list_rows(&self, _: &str) -> Vec<Row> { vec![] }
    fn rows_from_reads(&self, _: &BTreeSet<PathBuf>, _: &BTreeMap<PathBuf, &'static str>, _: &BTreeSet<PathBuf>, _: &BTreeSet<String>, _: &BTreeSet<PathBuf>) -> ReadRows {
        ReadRows { rows: vec![], untracked: vec![], outputs: BTreeSet::new() }
    }
    fn changed_since(&self, _: &[Row], _: SystemTime, _: Option<&cjin_rows::RunEvidence>) -> Option<String> { None }
}

macro_rules! dep_rows_cases {
    ($($name:ident => $case:literal),* $(,)?) => {$(
        #[test]
        fn $name() { check($case); }
    )*};
}

dep_rows_cases! {
    readable_first => 0,
    missing_first_readable_second => 1,
    unreadable_first_stops_search => 2,
    all_absent_names_first => 3,
}

fn check(case: u8) {
    let dir = tempfile::tempdir().unwrap();
    let first = dir.path().join("first.d");
    let second = dir.path().join("second.d");
    if case == 0 { std::fs::write(&first, "target: folder/one\n").unwrap(); }
    if case == 2 { std::fs::create_dir(&first).unwrap(); }
    if case != 3 { std::fs::write(&second, "target: folder/two\n").unwrap(); }
    let tracked = BTreeSet::from(["folder/one".to_string(), "folder/two".to_string()]);
    let source = Source(dir.path().to_owned());
    let result = dep_rows(&[first.clone(), second.clone()], dir.path(), &dir.path().join("target"), &source, &tracked);
    match case {
        0 => assert_eq!(result, DepRows::Read(vec![Row::new(WT, "folder/one", "fixed-hash")])),
        1 => assert_eq!(result, DepRows::Read(vec![Row::new(WT, "folder/two", "fixed-hash")])),
        2 | 3 => assert!(matches!(result, DepRows::Unknown(gap) if gap.reason().contains(&first.display().to_string()))),
        _ => unreachable!(),
    }
}
