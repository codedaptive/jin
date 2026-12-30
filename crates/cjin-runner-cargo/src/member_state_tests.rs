// codechi:test zut
use super::*;
use cjin_rows::{ReadRows, Row, RowSource};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

struct Files;

impl RowSource for Files {
    fn top(&self) -> &Path { Path::new("/work") }
    fn private(&self, _: &Path) -> bool { unreachable!() }
    fn declared_outside(&self, path: &Path) -> bool { path == Path::new("/work/outside/x") }
    fn forget(&self) { unreachable!() }
    fn now(&self, kind: &str, name: &str) -> Row {
        Row::new(kind, name, match (kind, name) {
            ("wt", "target/denied") => "unreadable:",
            ("wt", "target/locked") => "unreadable:3:1.000000000",
            ("wt", "src/new.rs") => "f",
            ("wt", "gone.rs") => "-",
            _ => panic!("unexpected read: {kind} {name}"),
        })
    }
    fn current(&self, _: &Row) -> String { unreachable!() }
    fn list_rows(&self, _: &str) -> Vec<Row> { unreachable!() }
    fn rows_from_reads(&self, _: &BTreeSet<PathBuf>, _: &BTreeMap<PathBuf, &'static str>,
        _: &BTreeSet<PathBuf>, _: &BTreeSet<String>, _: &BTreeSet<PathBuf>) -> ReadRows { unreachable!() }
    fn changed_since(&self, _: &[Row], _: SystemTime, _: Option<&cjin_rows::RunEvidence>) -> Option<String> { unreachable!() }
}

#[test]
fn members_answer_their_worktree_state_unless_tracked_or_declared_outside() {
    let tracked = BTreeSet::from(["src/kept.rs".to_string()]);
    let rows: [(&str, Option<&str>); 6] = [
        ("target/denied", Some("unreadable:")),
        ("target/locked", Some("unreadable:3:1.000000000")),
        ("src/new.rs", Some("f")),
        ("gone.rs", Some("-")),
        ("src/kept.rs", None),
        ("outside/x", None),
    ];
    let failures: Vec<String> = rows.iter()
        .filter_map(|&(name, want)| {
            let got = member_state(&Files, &tracked, name);
            (got.as_deref() != want).then(|| format!("{name}: got {got:?}, expected {want:?}"))
        })
        .collect();
    assert!(failures.is_empty(), "{failures:#?}");
}
