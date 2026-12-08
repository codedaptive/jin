use std::collections::BTreeMap;
use std::path::PathBuf;

use serde_json::json;

use crate::receipt::ReceiptFileError;

use super::{FileStamp, IndexedFile, RefusedCopy, StoreIndex};

#[test]
fn the_index_file_holds_the_version_files_receipts_refusals_and_build_time() {
    let copy = RefusedCopy {
        check_folder: "unit".into(),
        id: "0000000000000000".into(),
        error: ReceiptFileError::NotJson { path: PathBuf::from(".jin/receipts/unit/0000000000000000.json") },
    };
    let file = IndexedFile {
        path: PathBuf::from("/repo/validation/jin/unit/a.json"),
        stamp: Some(FileStamp { size: 4, mtime_ns: 10, ctime_ns: 11, dev: 1, ino: 2 }),
        outcome: Err(ReceiptFileError::NotJson { path: PathBuf::from("/repo/validation/jin/unit/a.json") }),
    };
    let index = StoreIndex {
        version: StoreIndex::VERSION,
        files: vec![file],
        receipts: Vec::new(),
        refused_copies: vec![copy],
        replaces: BTreeMap::from([("1111111111111111".into(), vec!["0000000000000000".into()])]),
        built_at_ns: Some(1_700_000_000_123_456_789),
    };
    let text = serde_json::to_string(&index).unwrap();
    assert!(text.starts_with(r#"{"version":3,"#), "version is the first member: {text}");
    assert_eq!(
        serde_json::to_value(&index).unwrap(),
        json!({
            "version": 3,
            "files": [{
                "path": "/repo/validation/jin/unit/a.json",
                "stamp": {"size": 4, "mtime_ns": 10, "ctime_ns": 11, "dev": 1, "ino": 2},
                "outcome": {"Err": {"NotJson": {"path": "/repo/validation/jin/unit/a.json"}}},
            }],
            "receipts": [],
            "refused_copies": [{
                "check_folder": "unit",
                "id": "0000000000000000",
                "error": {"NotJson": {"path": ".jin/receipts/unit/0000000000000000.json"}},
            }],
            "replaces": {"1111111111111111": ["0000000000000000"]},
            "built_at_ns": 1_700_000_000_123_456_789_i64,
        })
    );
    assert_eq!(serde_json::from_str::<StoreIndex>(&text).unwrap(), index, "reads back");
}

#[test]
fn text_without_files_is_not_an_index_and_without_a_build_time_has_none() {
    let text = r#"{"version": 3, "receipts": [], "refused_copies": [], "replaces": {}}"#;
    assert!(serde_json::from_str::<StoreIndex>(text).is_err());
    let text = r#"{"version": 3, "files": [], "receipts": [], "refused_copies": [], "replaces": {}}"#;
    assert_eq!(serde_json::from_str::<StoreIndex>(text).unwrap().built_at_ns, None);
}
