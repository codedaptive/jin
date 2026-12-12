use super::store_stands;
use checks::{CheckFile, CheckIndex};

#[test]
fn only_local_receipts_make_the_store_stand() {
    for (text, expected) in [("", false), ("receipts = \"shared\"", false), ("receipts = \"local\"", true)] {
        let files = [CheckFile { path: "jin.toml".into(), text: text.into() }];
        assert_eq!(store_stands(&CheckIndex::new(&files)), expected, "{text}");
    }
}
