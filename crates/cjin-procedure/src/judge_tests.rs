use super::*;
use cjin_rows::{build_group, group_row, ReadRows, RunEvidence, OUT};
use cjin_runner::Chain;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::time::SystemTime;

struct Rows<'a>(&'a str);

impl RowSource for Rows<'_> {
    fn top(&self) -> &Path { Path::new("/") }
    fn private(&self, _: &Path) -> bool { false }
    fn declared_outside(&self, _: &Path) -> bool { false }
    fn forget(&self) {}
    fn now(&self, kind: &str, name: &str) -> Row { Row::new(kind, name, self.0) }
    fn current(&self, _: &Row) -> String { self.0.into() }
    fn list_rows(&self, _: &str) -> Vec<Row> { Vec::new() }
    fn rows_from_reads(
        &self, _: &BTreeSet<PathBuf>, _: &BTreeMap<PathBuf, &'static str>,
        _: &BTreeSet<PathBuf>, _: &BTreeSet<String>, _: &BTreeSet<PathBuf>,
    ) -> ReadRows {
        ReadRows { rows: Vec::new(), untracked: Vec::new(), outputs: BTreeSet::new() }
    }
    fn changed_since(&self, _: &[Row], _: SystemTime, _: Option<&RunEvidence>) -> Option<String> { None }
}

#[test]
fn holds() {
    let read = Row::new(WT, "b/src.py", "old");
    let group = group_row(&build_group("test"), std::slice::from_ref(&read));
    let groups = HashMap::from([((group.name.clone(), group.hash.clone()), vec![read.clone()])]);
    let mut failures = Vec::new();
    for (label, stored, inside, claims, current, expected) in [
        ("built outside", vec![group], false, vec![], "new", false),
        ("read outside", vec![read.clone()], false, vec![], "new", true),
        ("read inside", vec![read], true, vec![], "new", false),
        ("missing claim", vec![], true, vec![Row::new(CLAIM, "a/src.py", "new")], "new", false),
        ("unreadable WT", vec![Row::new(WT, "a/src.py", "unreadable:3:1700000000.000000000")], true, vec![], "unreadable:3:1700000000.000000000", false),
        ("unreadable folder WT", vec![Row::new(WT, "a/src", "unreadable:names:")], true, vec![], "unreadable:names:", false),
        ("unreadable OUT", vec![Row::new(OUT, "/outside/file", "unreadable:3:1700000000.000000000")], true, vec![], "unreadable:3:1700000000.000000000", false),
        ("unchecked WT", vec![Row::new(WT, "a/src.py", "unchecked")], true, vec![], "unchecked", false),
        ("unchecked OUT", vec![Row::new(OUT, "/outside/file", "unchecked")], true, vec![], "unchecked", false),
        ("unreadable claim read outside", vec![Row::new(WT, "b/src.py", "unreadable:3:1700000000.000000000")], false, vec![Row::new(CLAIM, "b/src.py", "unreadable:3:1700000000.000000000")], "unreadable:3:1700000000.000000000", false),
    ] {
        let judge = Judge {
            caller_env: &[], states: &FileStates::default(), rows: &Rows(current),
            zone: &|_| "new".into(), inside: &|_| inside,
        };
        let older = Older { chain: &Chain::NoChain, passed: &|| Ok(false), reaches: &|_| false };
        let actual = judge.holds(&stored, &groups, &claims, &|_, _| false, &older).unwrap();
        if actual != expected {
            failures.push((label, actual, expected));
        }
    }
    assert!(failures.is_empty(), "{failures:?}");
}

#[test]
fn missing_claim_rejects_before_reading_the_outcome() {
    let judge = Judge {
        caller_env: &[], states: &FileStates::default(), rows: &Rows("new"),
        zone: &|_| "new".into(), inside: &|_| true,
    };
    let older = Older {
        chain: &Chain::Rows(vec![Row::new(WT, "a/Cargo.toml", "new")]),
        passed: &|| Err("x".into()), reaches: &|_| false,
    };
    let claims = [Row::new(CLAIM, "a/src.rs", "new")];
    assert_eq!(judge.holds(&[], &HashMap::new(), &claims, &|_, _| false, &older), Ok(false));
}
