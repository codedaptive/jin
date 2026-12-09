use std::collections::BTreeMap;
use std::fs;

use receipts::{seal_receipt, CheckPart, CodePart, LogPart, Outcome, Receipt, TestsPart, TimePart, Verdict};

use super::{other_platform_receipt, receipt_files, receipt_id, write_file, Json, World};

/// A proven receipt of check `demo` made on macos-arm64.
// Every field is set today; the base keeps this literal building when receipts adds a field.
#[allow(clippy::needless_update)]
fn receipt() -> Receipt {
    Receipt {
        id: String::new(),
        check: CheckPart {
            id: "demo".into(),
            kind: "test".into(),
            level: None,
            definition: Default::default(),
            definition_hash: "ab12".into(),
        },
        code: CodePart {
            before: "c0de".into(),
            after: "c0de".into(),
            cover: "whole".into(),
            paths: vec![".".into()],
            files: BTreeMap::new(),
            commit: None,
            clean: Some(true),
            sealed: false,
            ..Default::default()
        },
        platform: "macos-arm64".into(),
        tools: BTreeMap::new(),
        machine: "m1".into(),
        outcome: Outcome { verdict: Verdict::Proven, reason: String::new(), exit_code: Some(0) },
        tests: TestsPart {
            passed: 1,
            failed: 0,
            skipped: 0,
            failures: Vec::new(),
            list: "aa".into(),
            earlier_list: None,
            missing: Vec::new(),
        },
        selection: "all".into(),
        time: TimePart { started_ms: 1, wall_seconds: 2.0, cpu_seconds: 1.0, build_seconds: None, load: None },
        log: LogPart { chars: 10, hash: "00".into() },
        ..Default::default()
    }
}

#[test]
fn the_copy_is_named_by_its_id_and_carries_the_platform_asked() {
    let w = World::new();
    let sealed = seal_receipt(receipt());
    let original = format!("validation/jin/demo/{}.json", sealed.receipt.id);
    write_file(&w.root, &original, &sealed.text);

    let path = other_platform_receipt(&w.root, "demo", "linux-x86_64");

    assert_eq!(path.parent(), Some(w.root.join("validation/jin/demo").as_path()));
    let text = fs::read_to_string(&path).unwrap();
    let json = Json::parse(&text).unwrap();
    assert_eq!(json.get("id").and_then(Json::as_str), Some(receipt_id(&path).as_str()));
    assert_eq!(json.get("platform").and_then(Json::as_str), Some("linux-x86_64"));
    let files = receipt_files(&w.root, "demo");
    assert_eq!(files.len(), 2, "the original stays beside the copy: {files:?}");
    assert!(files.contains(&w.root.join(&original)), "{files:?}");
}
