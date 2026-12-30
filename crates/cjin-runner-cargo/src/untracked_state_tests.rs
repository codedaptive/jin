// codechi:test zut
use super::*;
use cjin_rows::{ReadRows, Row, RowSource, LIST, STAT};
use std::{collections::BTreeMap, path::PathBuf, time::SystemTime};

struct Files;

impl RowSource for Files {
    fn top(&self) -> &Path { Path::new("/work") }
    fn now(&self, kind: &str, name: &str) -> Row {
        Row::new(kind, name, match (kind, name) {
            ("stat", "target/new") => "f",
            ("stat", "/outside/tool") => "-",
            ("stat", "target/denied") => "unreadable:",
            ("list", "target/folder" | "" | ".") => "unreadable:",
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
fn untracked_paths_answer_their_row_of_the_asked_kind_by_name() {
    let tracked = BTreeSet::from([String::from("target/kept")]);
    for (path, kind, expected) in [
        ("/work/target/kept", STAT, None),
        ("/work/target/new", STAT, Some(Row::new("stat", "target/new", "f"))),
        ("/outside/tool", STAT, Some(Row::new("stat", "/outside/tool", "-"))),
        ("/work/target/denied", STAT, Some(Row::new("stat", "target/denied", "unreadable:"))),
        ("/work/target/folder", LIST, Some(Row::new("list", "target/folder", "unreadable:"))),
        ("/work", LIST, Some(Row::new("list", ".", "unreadable:"))),
    ] {
        assert_eq!(untracked_state(&Files, &tracked, Path::new(path), kind), expected, "{path} {kind}");
    }
}
