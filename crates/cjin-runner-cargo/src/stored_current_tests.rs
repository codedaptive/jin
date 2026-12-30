// codechi:test zut
use cjin_rows::{ReadRows, Row, RowSource, UNCHECKED, UNREADABLE, WT};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::time::SystemTime;

struct Files<'a> { changed: &'a [&'a str] }

impl RowSource for Files<'_> {
    fn top(&self) -> &Path { unreachable!() }
    fn now(&self, _: &str, _: &str) -> Row { unreachable!() }
    fn private(&self, _: &Path) -> bool { unreachable!() }
    fn declared_outside(&self, _: &Path) -> bool { unreachable!() }
    fn forget(&self) { unreachable!() }
    fn current(&self, row: &Row) -> String {
        if self.changed.contains(&row.name.as_str()) { "now".into() } else { row.hash.clone() }
    }
    fn list_rows(&self, _: &str) -> Vec<Row> { unreachable!() }
    fn rows_from_reads(&self, _: &BTreeSet<PathBuf>, _: &BTreeMap<PathBuf, &'static str>,
        _: &BTreeSet<PathBuf>, _: &BTreeSet<String>, _: &BTreeSet<PathBuf>) -> ReadRows { unreachable!() }
    fn changed_since(&self, _: &[Row], _: SystemTime, _: Option<&cjin_rows::RunEvidence>) -> Option<String> { unreachable!() }
}

#[test]
fn stored_current() {
    let cases = [
        ("tracked changed lock", WT, "Cargo.lock", "an older lock", true, true, true),
        ("untracked changed lock", WT, "Cargo.lock", "an older lock", false, true, false),
        ("untracked unchanged source", WT, "src/a.rs", "h", false, false, true),
        ("changed source", WT, "src/a.rs", "h", false, true, false),
        ("unreadable source", WT, "src/a.rs", UNREADABLE, false, false, false),
        ("unchecked source", WT, "src/a.rs", UNCHECKED, false, false, false),
        ("tracked unreadable lock", WT, "Cargo.lock", UNREADABLE, true, false, false),
    ];
    let mut failures = Vec::new();
    for (case, kind, name, hash, is_tracked, is_changed, expected) in cases {
        let row = Row::new(kind, name, hash);
        let tracked: BTreeSet<String> = if is_tracked { [name.to_owned()].into() } else { BTreeSet::new() };
        let changed = if is_changed { vec![name] } else { vec![] };
        let actual = super::stored_current(&Files { changed: &changed }, &tracked, &row);
        if actual != expected { failures.push(format!("{case}: got {actual}, expected {expected}")); }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
