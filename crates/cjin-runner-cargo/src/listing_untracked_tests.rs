// codechi:test zut
use super::*;
use cjin_rows::{ReadRows, ABSENT};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

struct Source;

impl RowSource for Source {
    fn top(&self) -> &Path { Path::new("/repo") }
    fn declared_outside(&self, _: &Path) -> bool { false }
    fn private(&self, _: &Path) -> bool { unreachable!() }
    fn forget(&self) { unreachable!() }
    fn now(&self, kind: &str, name: &str) -> Row {
        assert_ne!(name, "Package.resolved");
        Row::new(kind, name, if name == "gone" { ABSENT } else { "fixed" })
    }
    fn current(&self, _: &Row) -> String { unreachable!() }
    fn list_rows(&self, _: &str) -> Vec<Row> { unreachable!() }
    fn rows_from_reads(&self, _: &BTreeSet<PathBuf>, _: &BTreeMap<PathBuf, &'static str>,
        _: &BTreeSet<PathBuf>, _: &BTreeSet<String>, _: &BTreeSet<PathBuf>) -> ReadRows { unreachable!() }
    fn changed_since(&self, _: &[Row], _: SystemTime, _: Option<&cjin_rows::RunEvidence>) -> Option<String> { unreachable!() }
}

#[test]
fn listing_untracked_checks_all_rows_without_repeating_build_inputs() {
    let tracked = BTreeSet::from([String::from("lib.rs")]);
    let built = BTreeSet::from([String::from("local")]);
    let gone = BTreeSet::from([String::from("gone")]);
    let lib = Row::new(WT, "lib.rs", "hash");
    let local = Row::new(WT, "local", "hash");
    let absent = Row::new(WT, "local", ABSENT);
    let empty = BTreeSet::new();
    for (case, row, files, keep, expected) in [
        ("tracked", lib.clone(), &empty, true, vec![lib.clone()]),
        ("gone after build", lib.clone(), &gone, false, vec![lib.clone(), Row::new(WT, "gone", ABSENT)]),
        ("build", lib.clone(), &built, false, vec![lib, Row::new(WT, "local", "fixed")]),
        ("already listed", local.clone(), &built, false, vec![local.clone()]),
        ("dep-info", local.clone(), &empty, false, vec![local]),
        ("settled", Row::new(WT, "Package.resolved", "pin"), &empty, false, vec![Row::new(WT, "Package.resolved", "pin")]),
        ("absent", absent.clone(), &empty, true, vec![absent]),
    ] {
        let mut rows = vec![row];
        assert_eq!(listing_untracked(&mut rows, files, &tracked, &Source), keep, "{case}");
        assert_eq!(rows, expected, "{case}");
    }
}
