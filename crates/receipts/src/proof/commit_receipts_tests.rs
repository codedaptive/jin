use std::cell::RefCell;
use std::collections::BTreeMap;
use std::path::PathBuf;

use ccvcslib::{RevisionEntry, RevisionEntryKind as Kind};

use super::{commit_receipts, fixture_receipt};
use crate::entries::EntriesError;
use crate::receipt::{seal_receipt, Receipt, ReceiptFileError, Verdict, RECEIPT_TEXT_PARSES};

type Row = (&'static str, Vec<RevisionEntry>, BTreeMap<String, Vec<u8>>, Vec<Vec<String>>,
            Vec<(Receipt, String)>, Vec<ReceiptFileError>, &'static [&'static str]);

#[test]
fn commit_receipts_reads_only_receipt_paths_in_batches() {
    let sealed = seal_receipt(fixture_receipt("unit", "c0de", "linux", 100, Verdict::Proven));
    let other = seal_receipt(fixture_receipt("unit", "c0de", "macos", 200, Verdict::Proven));
    let rev = |kind, id: &str, path: &str| RevisionEntry::new(kind, id, path);
    let good = format!("validation/jin/a/{}.json", sealed.receipt.id);
    let second = format!("validation/jin/b/{}.json", other.receipt.id);
    let bad = "validation/jin/unit/broken.json";
    let wrong = "validation/jin/unit/wrong.json";
    let gone = "validation/jin/unit/gone.json";
    let paths = vec![
        rev(Kind::File, "wrong", wrong), rev(Kind::File, "good", &good),
        rev(Kind::File, "second", &second), rev(Kind::File, "bad", bad),
        rev(Kind::File, "skip", &format!("{good}.minisig")),
        rev(Kind::File, "skip", "validation/jin/unit/tests-ab12.txt"),
        rev(Kind::File, "skip", "validation/jin/unit/.hidden.json"),
        rev(Kind::File, "skip", "validation/jin/unit/sub/deep.json"),
        rev(Kind::File, "skip", "validation/jin/shallow.json"),
        rev(Kind::File, "skip", "other/jin/unit/file.json"),
        rev(Kind::File, "skip", "validation/jin//file.json"),
        rev(Kind::NestedRepository, "skip", "validation/jin/unit/submodule.json"),
    ];
    let blobs = BTreeMap::from([
        ("good".into(), sealed.text.as_bytes().to_vec()), ("second".into(), other.text.as_bytes().to_vec()),
        ("wrong".into(), sealed.text.as_bytes().to_vec()), ("bad".into(), b"not json".to_vec()),
    ]);
    let batch_tree: Vec<_> = (0..65).rev().map(|i| {
        rev(Kind::File, &format!("blob-{i:02}"), &format!("validation/jin/check-{i:02}/{}.json", sealed.receipt.id))
    }).collect();
    let batch_blobs = (0..65).map(|i| (format!("blob-{i:02}"), sealed.text.as_bytes().to_vec())).collect();
    let batch_first = (0..64).map(|i| format!("blob-{i:02}")).collect();
    let batch_result = (0..65).map(|i| (sealed.receipt.clone(), format!("blob-{i:02}"))).collect();
    let rows: Vec<Row> = vec![
        ("sorted, refused and skipped", paths, blobs, vec![vec!["good".into(), "second".into(), "bad".into(), "wrong".into()]],
            vec![(sealed.receipt.clone(), "good".into()), (other.receipt.clone(), "second".into())],
            vec![ReceiptFileError::NotJson { path: PathBuf::from(bad) },
                 ReceiptFileError::NameMismatch { path: PathBuf::from(wrong), name: "wrong".into(), text_id: sealed.receipt.id.clone() }], &[]),
        ("65 receipts", batch_tree, batch_blobs, vec![batch_first, vec!["blob-64".into()]], batch_result, vec![], &[]),
        ("a bad id among good ones is narrowed",
            vec![rev(Kind::File, "gone", gone), rev(Kind::File, "second", &second), rev(Kind::File, "good", &good)],
            BTreeMap::from([("good".into(), sealed.text.as_bytes().to_vec()), ("second".into(), other.text.as_bytes().to_vec())]),
            vec![vec!["good".into(), "second".into(), "gone".into()], vec!["good".into()], vec!["second".into()], vec!["gone".into()]],
            vec![(sealed.receipt.clone(), "good".into()), (other.receipt.clone(), "second".into())],
            vec![ReceiptFileError::Io { path: PathBuf::from(gone), error: "git failed: read failed".into() }], &["gone"]),
        ("every read fails", vec![rev(Kind::File, "gone", gone)], BTreeMap::new(), vec![vec!["gone".into()], vec!["gone".into()]],
            vec![], vec![ReceiptFileError::Io { path: PathBuf::from(gone), error: "git failed: read failed".into() }], &["gone"]),
    ];
    for (name, tree, blobs, expected_calls, expected_receipts, expected_refused, failing) in rows {
        let calls = RefCell::new(Vec::new());
        let read = |ids: &[String]| {
            calls.borrow_mut().push(ids.to_vec());
            if ids.iter().any(|id| failing.contains(&id.as_str())) {
                return Err(EntriesError::Git("read failed".into()));
            }
            Ok(ids.iter().map(|id| blobs[id].clone()).collect())
        };
        let (receipts, refused) = commit_receipts(&tree, &read);
        let calls = calls.borrow();
        if name == "sorted, refused and skipped" {
            assert!(calls.iter().all(|batch| !batch.is_empty() && batch.len() <= 64), "{name}");
            assert_eq!(calls.iter().flatten().collect::<Vec<_>>(), expected_calls.iter().flatten().collect::<Vec<_>>(), "{name}");
        } else {
            assert_eq!(*calls, expected_calls, "{name}");
        }
        let got: Vec<_> = receipts.into_iter().map(|item| (item.receipt, item.id)).collect();
        assert_eq!(got, expected_receipts, "{name}");
        assert_eq!(refused, expected_refused, "{name}");
    }
}

#[test]
fn each_receipt_blob_is_parsed_once() {
    let sealed = seal_receipt(fixture_receipt("unit", "c0de", "linux", 100, Verdict::Proven));
    let other = seal_receipt(fixture_receipt("unit", "c0de", "macos", 200, Verdict::Proven));
    let tree = vec![
        RevisionEntry::new(Kind::File, "good", format!("validation/jin/a/{}.json", sealed.receipt.id)),
        RevisionEntry::new(Kind::File, "second", format!("validation/jin/b/{}.json", other.receipt.id)),
    ];
    let blobs = BTreeMap::from([("good", sealed.text.into_bytes()), ("second", other.text.into_bytes())]);
    let read = |ids: &[String]| Ok(ids.iter().map(|id| blobs[id.as_str()].clone()).collect());
    let before = RECEIPT_TEXT_PARSES.with(|parses| parses.get());
    let (receipts, refused) = commit_receipts(&tree, &read);
    assert_eq!(RECEIPT_TEXT_PARSES.with(|parses| parses.get()) - before, 2);
    assert_eq!((receipts.len(), refused), (2, vec![]));
}

#[test]
fn a_blob_that_repeats_a_key_is_refused_by_its_path() {
    let sealed = seal_receipt(fixture_receipt("unit", "c0de", "linux", 100, Verdict::Proven));
    let other = seal_receipt(fixture_receipt("unit", "c0de", "macos", 200, Verdict::Proven));
    let repeated = other.text.replacen('{', r#"{"machine": "m2","#, 1);
    assert_ne!(repeated, other.text, "the repeat is inserted");
    let good = format!("validation/jin/a/{}.json", sealed.receipt.id);
    let twice = format!("validation/jin/b/{}.json", other.receipt.id);
    let tree = vec![RevisionEntry::new(Kind::File, "good", &good), RevisionEntry::new(Kind::File, "twice", &twice)];
    let blobs = BTreeMap::from([("good", sealed.text.into_bytes()), ("twice", repeated.into_bytes())]);
    let read = |ids: &[String]| Ok(ids.iter().map(|id| blobs[id.as_str()].clone()).collect());
    let (receipts, refused) = commit_receipts(&tree, &read);
    let got: Vec<_> = receipts.into_iter().map(|item| (item.receipt, item.id)).collect();
    assert_eq!(got, vec![(sealed.receipt, "good".to_owned())]);
    match refused.as_slice() {
        [ReceiptFileError::BadShape { path, detail }] => {
            assert_eq!(path, &PathBuf::from(&twice));
            assert!(detail.contains("`machine`"), "{detail}");
        }
        other => panic!("refused: {other:?}"),
    }
}
