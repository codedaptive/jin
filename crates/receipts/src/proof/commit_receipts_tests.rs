use std::path::PathBuf;

use super::{commit_receipts, fixture_receipt};
use crate::receipt::{seal_receipt, ReceiptFileError, Verdict};

#[test]
fn commit_receipts_reads_receipt_files_and_refuses_bad_ones() {
    let sealed = seal_receipt(fixture_receipt("unit", "c0de", "linux", 100, Verdict::Proven));
    let unsigned = seal_receipt(fixture_receipt("unit", "c0de", "macos", 200, Verdict::Proven));
    let text = sealed.text.as_bytes().to_vec();
    let good = format!("validation/tensile/unit/{}.json", sealed.receipt.id);
    let file = |path: &str, bytes: &[u8]| (path.to_owned(), bytes.to_vec());
    let files = vec![
        file(&good, &text),
        // The signature beside the receipt: paired with it, neither a receipt nor refused.
        file(&format!("{good}.minisig"), b"the signature"),
        file(&format!("validation/tensile/unit/{}.json", unsigned.receipt.id), unsigned.text.as_bytes()),
        file("validation/tensile/unit/wrong.json", &text),
        file("validation/tensile/unit/broken.json", b"not json"),
        // Skipped: a test list, a dotfile, too deep, too shallow, another folder.
        file("validation/tensile/unit/tests-ab12.txt", &text),
        file(&format!("validation/tensile/unit/.{}.json", sealed.receipt.id), &text),
        file(&format!("validation/tensile/unit/sub/{}.json", sealed.receipt.id), &text),
        file(&format!("validation/tensile/{}.json", sealed.receipt.id), &text),
        file(&format!("other/tensile/unit/{}.json", sealed.receipt.id), &text),
    ];
    let (receipts, refused) = commit_receipts(&files);
    let got: Vec<_> =
        receipts.iter().map(|read| (&read.receipt, read.bytes.as_slice(), read.signature.as_deref())).collect();
    assert_eq!(got, vec![
        (&sealed.receipt, sealed.text.as_bytes(), Some(&b"the signature"[..])),
        (&unsigned.receipt, unsigned.text.as_bytes(), None),
    ]);
    assert_eq!(refused.len(), 2, "{refused:?}");
    assert!(matches!(&refused[0], ReceiptFileError::NameMismatch { path, name, .. }
        if path == &PathBuf::from("validation/tensile/unit/wrong.json") && name == "wrong"));
    assert_eq!(refused[1], ReceiptFileError::NotJson { path: PathBuf::from("validation/tensile/unit/broken.json") });
}
