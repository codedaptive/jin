use crate::moved_since::moved_since;
use cjin_repo::FileStates;
use cjin_rows::{ReadRows, Row, RowSource, OUT};
use cjin_store::Receipt;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::time::SystemTime;

struct Rows;

impl RowSource for Rows {
    fn top(&self) -> &Path { Path::new("/") }
    fn private(&self, _: &Path) -> bool { false }
    fn declared_outside(&self, _: &Path) -> bool { false }
    fn forget(&self) {}
    fn now(&self, kind: &str, name: &str) -> Row {
        Row::new(kind, name, if name == "/moved" { "new" } else { "same" })
    }
    fn current(&self, row: &Row) -> String {
        assert_eq!(row.kind, OUT);
        self.now(&row.kind, &row.name).hash
    }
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
fn changes_from_receipt_or_base() {
    let now = BTreeMap::from([
        ("a/edited".into(), "new".into()), ("a/skip".into(), "new".into()), ("a/still".into(), "same".into()),
    ]);
    let base = FileStates(BTreeMap::from([
        ("a/edited".into(), "old".into()), ("a/skip".into(), "old".into()), ("a/still".into(), "same".into()),
        ("a/gone".into(), "old".into()), ("b/gone".into(), "old".into()),
    ]));
    let receipt = Receipt::new(
        "zone:a".into(), "zut".into(), "code".into(),
        BTreeMap::from([
            ("a/edited".into(), "old".into()), ("a/skip".into(), "old".into()), ("a/still".into(), "same".into()),
            ("a/deleted".into(), "old".into()),
        ]),
        BTreeMap::from([("/moved".into(), "old".into()), ("/still".into(), "same".into())]),
        vec![], vec![],
    ).unwrap();
    for (label, prior, files, outside) in [
        ("receipt", Some(&receipt), vec!["a/deleted", "a/edited", "a/skip"], vec!["/moved"]),
        ("base", None, vec!["a/edited", "a/gone"], vec![]),
    ] {
        let (changed, moved) = moved_since(prior, &now, &base, &|f| f.starts_with("a/"), &|f| f != "a/skip", &Rows);
        assert_eq!(changed, files, "{label}");
        assert_eq!(moved, outside, "{label}");
    }
}
