use std::collections::BTreeMap;
use std::fs;

use tempfile::TempDir;

use super::keep_digests::keep_digests;

#[test]
fn keep_digests_writes_the_map_as_json_under_digests() {
    let rows = [
        ("two files", vec![("src/b.rs", "d2"), ("src/a.rs", "d1")], r#"{"src/a.rs":"d1","src/b.rs":"d2"}"#),
        ("no files", vec![], "{}"),
    ];
    for (case, entries, text) in rows {
        let base = TempDir::new().unwrap();
        let tmp = base.path().join("tmp");
        fs::create_dir_all(&tmp).unwrap();
        let files: BTreeMap<String, String> =
            entries.into_iter().map(|(path, digest)| (path.to_owned(), digest.to_owned())).collect();

        keep_digests(base.path(), "0123456789abcdef", &files, &tmp).unwrap();

        let kept = fs::read_to_string(base.path().join("digests/0123456789abcdef.json")).unwrap();
        assert_eq!(kept, text, "{case}");
        assert_eq!(fs::read_dir(&tmp).unwrap().count(), 0, "{case}");
    }
}
