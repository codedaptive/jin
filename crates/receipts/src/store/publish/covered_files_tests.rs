use std::collections::BTreeMap;
use std::fs;

use tempfile::TempDir;

use super::open_store;
use crate::cover::CoverRules;
use crate::receipt::Receipt;

#[test]
fn covered_files_returns_the_first_nonempty_record() {
    let id = "0123456789abcdef";
    let kept = Some(BTreeMap::from([("src/x.rs".into(), "d9".into())]));
    let own = Some(BTreeMap::from([("src/a.rs".into(), "d1".into())]));
    let rows = [
        ("kept over own", Some(r#"{"src/x.rs":"d9"}"#), true, kept),
        ("own alone", None, true, own.clone()),
        ("empty sidecar", Some("{}"), true, own),
        ("no record, clean not known", None, false, None),
    ];
    for (case, sidecar, has_files, expected) in rows {
        let repo = TempDir::new().unwrap();
        let store = open_store(repo.path()).unwrap();
        if let Some(text) = sidecar {
            fs::write(repo.path().join(format!(".jin/digests/{id}.json")), text).unwrap();
        }
        let mut receipt = Receipt { id: id.into(), ..Default::default() };
        if has_files {
            receipt.code.files.insert("src/a.rs".into(), "d1".into());
        }
        assert_eq!(store.covered_files(&receipt, None, &CoverRules::default()), expected, "{case}");
    }
}
