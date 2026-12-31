// codechi:test zut
use super::*;
use cjin_rows::{ReadRows, Row, RowSource, ABSENT, STAT, UNREADABLE};
use std::{collections::BTreeMap, path::PathBuf, time::SystemTime};

struct Files;

impl RowSource for Files {
    fn top(&self) -> &Path { Path::new("/work") }
    fn now(&self, kind: &str, name: &str) -> Row {
        assert_eq!(kind, STAT);
        Row::new(kind, name, match name {
            "target/git" | "target/sparse" | "/outside/git" => ABSENT,
            "target/tool" => "f",
            "target/denied" => UNREADABLE,
            _ => panic!("unexpected name: {name}"),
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
fn only_missing_untracked_paths_are_absent() {
    let tracked = BTreeSet::from([String::from("target/sparse")]);
    for (path, expected) in [
        ("/work/target/git", true),
        ("/work/target/sparse", false),
        ("/work/target/tool", false),
        ("/outside/git", true),
        ("/work/target/denied", false),
    ] {
        assert_eq!(absent_untracked(&Files, &tracked, Path::new(path)), expected, "{path}");
    }
}
