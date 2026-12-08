use std::collections::BTreeMap;
use std::fs;

use tempfile::TempDir;

use super::{save_index, StoreIndex};

#[test]
fn the_saved_index_reads_back_from_index_json() {
    let base = TempDir::new().unwrap();
    let index = StoreIndex {
        version: StoreIndex::VERSION,
        fingerprint: "f1".into(),
        receipts: Vec::new(),
        refused: vec!["x: not JSON".into()],
        refused_copies: Vec::new(),
        replaces: BTreeMap::from([("1111111111111111".into(), vec!["0000000000000000".into()])]),
    };
    save_index(base.path(), &index).unwrap();
    let back: StoreIndex = serde_json::from_slice(&fs::read(base.path().join("index.json")).unwrap()).unwrap();
    assert_eq!(back, index);
}
