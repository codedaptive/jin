use std::collections::BTreeMap;

use serde_json::json;

use super::fixture_receipt::{fixture_receipt, FIXTURE_ID};
use super::{seal_receipt, CodePart, CodeSize, OutsideEntry, OutsideState};

#[test]
fn its_json_keys_are_the_contract_names_with_size_only_when_known() {
    let part = |files, size| CodePart {
        before: "c0de".into(),
        after: "beef".into(),
        cover: "declared".into(),
        paths: vec!["src".into()],
        files,
        size,
        commit: Some("abc".into()),
        clean: Some(false),
        sealed: true,
        outside: Vec::new(),
        ..Default::default()
    };
    let rows = [
        (
            "files, no size",
            part(BTreeMap::from([("src/a".to_owned(), "d1".to_owned())]), None),
            json!({
                "before": "c0de", "after": "beef", "cover": "declared", "paths": ["src"],
                "commit": "abc", "clean": false, "sealed": true
            }),
        ),
        (
            "no files, size",
            part(BTreeMap::new(), Some(CodeSize { files: 1, bytes: 42 })),
            json!({
                "before": "c0de", "after": "beef", "cover": "declared", "paths": ["src"],
                "size": {"files": 1, "bytes": 42}, "commit": "abc", "clean": false, "sealed": true
            }),
        ),
    ];
    for (case, part, expected) in rows {
        assert_eq!(serde_json::to_value(&part).unwrap(), expected, "{case}");
        assert!(serde_json::from_value::<CodePart>(expected).unwrap().files.is_empty(), "{case}");
    }
}

#[test]
fn an_older_code_part_reads_its_files() {
    let words = json!({
        "before": "c0de", "after": "beef", "cover": "whole", "paths": ["src"],
        "files": {"src/a": "d1"}, "commit": null, "clean": null, "sealed": false
    });
    assert_eq!(serde_json::from_value::<CodePart>(words).unwrap().files, BTreeMap::from([("src/a".into(), "d1".into())]));
}

fn lab_entry() -> OutsideEntry {
    OutsideEntry { entry: "../lab".into(), state: OutsideState::File { digest: "d9".into() } }
}

#[test]
fn outside_entries_are_written_under_outside() {
    let part = CodePart { outside: vec![lab_entry()], ..CodePart::default() };
    let value = serde_json::to_value(&part).unwrap();
    assert_eq!(value["outside"], json!([{"entry": "../lab", "state": {"kind": "file", "digest": "d9"}}]));
}

#[test]
fn a_code_part_without_outside_reads_back_with_it_empty() {
    let words = json!({
        "before": "c0de", "after": "beef", "cover": "whole", "paths": [], "files": {},
        "commit": null, "clean": null, "sealed": false
    });
    assert_eq!(serde_json::from_value::<CodePart>(words).unwrap().outside, Vec::new());
}

#[test]
fn an_outside_entry_is_part_of_the_text_and_the_id() {
    let mut receipt = fixture_receipt();
    receipt.code.outside = vec![lab_entry()];
    let sealed = seal_receipt(receipt);
    assert_ne!(sealed.receipt.id, FIXTURE_ID);
    assert!(sealed.text.contains("\"outside\""), "{}", sealed.text);
}

#[test]
fn caller_env_is_written_by_name_and_left_out_when_empty() {
    let named = BTreeMap::from([("MODEL_DIR".to_owned(), Some("ba7816bf8f01cfea".to_owned())), ("X".to_owned(), None)]);
    // Each row: case, the part's `caller_env`, what the JSON holds under `caller_env` (`None`: the key is absent).
    let rows = [
        ("none named", BTreeMap::new(), None),
        ("hash where set, null where unset", named, Some(json!({"MODEL_DIR": "ba7816bf8f01cfea", "X": null}))),
    ];
    for (case, caller_env, want) in rows {
        let value = serde_json::to_value(CodePart { caller_env, ..CodePart::default() }).unwrap();
        assert_eq!(value.get("caller_env"), want.as_ref(), "{case}");
    }
}

#[test]
fn a_code_part_without_caller_env_reads_back_with_it_empty() {
    let words = json!({
        "before": "c0de", "after": "beef", "cover": "whole", "paths": [], "files": {},
        "commit": null, "clean": null, "sealed": false
    });
    assert_eq!(serde_json::from_value::<CodePart>(words).unwrap().caller_env, BTreeMap::new());
}

#[test]
fn a_caller_env_entry_is_part_of_the_text_and_the_id() {
    let mut receipt = fixture_receipt();
    receipt.code.caller_env = BTreeMap::from([("MODEL_DIR".to_owned(), Some("ba7816bf8f01cfea".to_owned()))]);
    let sealed = seal_receipt(receipt);
    assert_ne!(sealed.receipt.id, FIXTURE_ID);
    assert!(sealed.text.contains("\"caller_env\""), "{}", sealed.text);
}
