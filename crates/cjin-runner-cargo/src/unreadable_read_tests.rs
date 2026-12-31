// codechi:test zut
use super::*;
use cjin_rows::{ReadRows, Row, RowSource, LIST, STAT, WT};
use std::{collections::BTreeMap, path::PathBuf, time::SystemTime};

struct Files;

impl RowSource for Files {
    fn top(&self) -> &Path { Path::new("/work") }
    fn now(&self, kind: &str, name: &str) -> Row {
        Row::new(kind, name, match (kind, name) {
            ("stat", "target/denied") => "unreadable:",
            ("wt", "target/locked") => "unreadable:3:1.000000000",
            ("wt", "target/folder") => "d",
            ("list", "target/folder") => "unreadable:",
            ("stat", "target/gone") => "-",
            ("wt", "target/tool") => "f",
            _ => panic!("unexpected read: {kind} {name}"),
        })
    }
    fn private(&self, _: &Path) -> bool { unreachable!() }
    fn declared_outside(&self, _: &Path) -> bool { unreachable!() }
    fn forget(&self) { unreachable!() }
    fn current(&self, _: &Row) -> String { unreachable!() }
    fn list_rows(&self, _: &str) -> Vec<Row> { unreachable!() }
    fn rows_from_reads(&self, _: &BTreeSet<PathBuf>, _: &BTreeMap<PathBuf, &'static str>,
        _: &BTreeSet<PathBuf>, _: &BTreeSet<String>, _: &BTreeSet<PathBuf>) -> ReadRows { unreachable!() }
    fn changed_since(&self, _: &[Row], _: SystemTime, _: Option<&cjin_rows::RunEvidence>) -> Option<String> { unreachable!() }
}

#[test]
fn only_unreadable_untracked_reads_push_a_row_of_their_kind() {
    let tracked = BTreeSet::from([String::from("target/kept")]);
    for (path, kind, expected, rows) in [
        ("/work/target/denied", STAT, true, vec![Row::new("stat", "target/denied", "unreadable:")]),
        ("/work/target/locked", WT, true, vec![Row::new("wt", "target/locked", "unreadable:3:1.000000000")]),
        ("/work/target/folder", LIST, true, vec![Row::new("list", "target/folder", "unreadable:")]),
        ("/work/target/folder", WT, false, vec![]),
        ("/work/target/gone", STAT, false, vec![]),
        ("/work/target/tool", WT, false, vec![]),
        ("/work/target/kept", STAT, false, vec![]),
    ] {
        let mut built = Vec::new();
        assert_eq!(unreadable_read(&Files, &tracked, Path::new(path), kind, &mut built), expected, "{path} {kind}");
        assert_eq!(built, rows, "{path} {kind}");
    }
}
