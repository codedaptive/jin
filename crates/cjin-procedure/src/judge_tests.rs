use super::*;
use cjin_rows::{build_group, group_row, ReadRows};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::time::SystemTime;

struct Rows;

impl RowSource for Rows {
    fn top(&self) -> &Path { Path::new("/") }
    fn private(&self, _: &Path) -> bool { false }
    fn declared_outside(&self, _: &Path) -> bool { false }
    fn forget(&self) {}
    fn now(&self, kind: &str, name: &str) -> Row { Row::new(kind, name, "new") }
    fn current(&self, _: &Row) -> String { "new".into() }
    fn list_rows(&self, _: &str) -> Vec<Row> { Vec::new() }
    fn rows_from_reads(
        &self, _: &BTreeSet<PathBuf>, _: &BTreeMap<PathBuf, &'static str>,
        _: &BTreeSet<String>, _: &BTreeSet<PathBuf>,
    ) -> ReadRows {
        ReadRows { rows: Vec::new(), untracked: Vec::new(), outputs: BTreeSet::new() }
    }
    fn changed_since(&self, _: &[Row], _: SystemTime) -> Option<String> { None }
}

#[test]
fn holds() {
    let read = Row::new(WT, "b/src.py", "old");
    let group = group_row(&build_group("test"), std::slice::from_ref(&read));
    let groups = HashMap::from([((group.name.clone(), group.hash.clone()), vec![read.clone()])]);
    for (label, stored, inside, claims, expected) in [
        ("built outside", vec![group], false, vec![], false),
        ("read outside", vec![read.clone()], false, vec![], true),
        ("read inside", vec![read], true, vec![], false),
        ("missing claim", vec![], true, vec![Row::new(CLAIM, "a/src.py", "new")], false),
    ] {
        let judge = Judge {
            caller_env: &[], states: &FileStates::default(), rows: &Rows,
            zone: &|_| "new".into(), inside: &|_| inside,
        };
        assert_eq!(judge.holds(&stored, &groups, &claims, &|_, _| false), expected, "{label}");
    }
}
