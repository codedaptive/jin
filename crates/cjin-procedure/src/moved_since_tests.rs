use crate::moved_since::moved_since;
use cjin_repo::FileStates;
use cjin_rows::{ReadRows, Row, RowSource, RunEvidence, OUT};
use cjin_store::Receipt;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::time::SystemTime;

struct Rows;

impl RowSource for Rows {
    fn top(&self) -> &Path { Path::new("/") }
    fn private(&self, _: &Path) -> bool { false }
    fn declared_outside(&self, path: &Path) -> bool { path == Path::new("/moved") || path == Path::new("/still") }
    fn forget(&self) {}
    fn now(&self, kind: &str, name: &str) -> Row {
        Row::new(kind, name, if matches!(name, "/moved" | "/undeclared" | "/undeclared-\\xff") { "new" } else { "same" })
    }
    fn current(&self, row: &Row) -> String {
        assert_eq!(row.kind, OUT);
        self.now(&row.kind, &row.name).hash
    }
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
fn changes_from_receipt_or_base() {
    let now = BTreeMap::from([
        ("a/edited".into(), "new".into()), ("a/skip".into(), "new".into()), ("a/still".into(), "same".into()),
        ("a/unreadable".into(), "unreadable:3:x".into()),
        ("a/to_unreadable".into(), "unreadable:3:x".into()), ("a/to_readable".into(), "1".into()),
    ]);
    let base = FileStates(BTreeMap::from([
        ("a/edited".into(), "old".into()), ("a/skip".into(), "old".into()), ("a/still".into(), "same".into()),
        ("a/gone".into(), "old".into()), ("b/gone".into(), "old".into()),
        ("a/unreadable".into(), "unreadable:3:x".into()),
        ("a/to_unreadable".into(), "1".into()), ("a/to_readable".into(), "unreadable:3:x".into()),
    ]));
    let receipt = Receipt::new(
        "zone:a".into(), "zut".into(), "code".into(),
        BTreeMap::from([
            ("a/edited".into(), "old".into()), ("a/skip".into(), "old".into()), ("a/still".into(), "same".into()),
            ("a/deleted".into(), "old".into()), ("a/unreadable".into(), "unreadable:3:x".into()),
            ("a/to_unreadable".into(), "1".into()), ("a/to_readable".into(), "unreadable:3:x".into()),
        ]),
        BTreeMap::from([
            ("/moved".into(), "old".into()), ("/still".into(), "same".into()),
            ("/undeclared".into(), "old".into()), ("/undeclared-unreadable".into(), "unreadable:3:x".into()),
            ("/undeclared-\\xff".into(), "old".into()),
        ]),
        vec![], vec![],
    ).unwrap();
    let mut failures = Vec::new();
    for (label, prior, files, outside) in [
        ("receipt", Some(&receipt), vec!["a/deleted", "a/edited", "a/skip", "a/to_readable", "a/to_unreadable", "a/unreadable"], vec!["/moved", "/undeclared-\\xff"]),
        ("base", None, vec!["a/edited", "a/gone", "a/to_readable", "a/to_unreadable", "a/unreadable"], vec![]),
    ] {
        let (changed, moved) = moved_since(prior, &now, &base, &|f| f.starts_with("a/"), &|f| f != "a/skip", &Rows);
        if changed != files || moved != outside {
            failures.push((label, changed, moved, files, outside));
        }
    }
    assert!(failures.is_empty(), "{failures:?}");
}
