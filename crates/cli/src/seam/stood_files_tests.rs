use std::cell::Cell;

use receipts::{FullReceipt, Receipt, ReceiptFileError};

use super::stood_files::stood_files;

#[test]
fn stood_files_uses_matching_receipt_or_plain_and_preserves_errors() {
    let mut matching = FullReceipt::default();
    matching.receipt.id = "wanted".into();
    matching.receipt.code.commit = Some("full".into());
    let mut other = matching.clone();
    other.receipt.id = "other".into();
    let fallback = Receipt { id: "wanted".into(), platform: "plain".into(), ..Default::default() };
    let bad_shape = ReceiptFileError::BadShape { path: "receipt".into(), detail: "shape".into() };
    let io = ReceiptFileError::Io { path: "receipt".into(), error: "read".into() };
    let mismatch = ReceiptFileError::NameMismatch { path: "receipt".into(), name: "wanted".into(), text_id: "text".into() };
    let not_json = ReceiptFileError::NotJson { path: "receipt".into() };
    let rows = [
        (Ok(matching.clone()), Ok(matching.receipt), 0),
        (Ok(other), Ok(fallback.clone()), 1),
        (Err(bad_shape), Ok(fallback.clone()), 1),
        (Err(io.clone()), Err(io), 0),
        (Err(mismatch.clone()), Err(mismatch), 0),
        (Err(not_json.clone()), Err(not_json), 0),
    ];
    for (full, expected, calls) in rows {
        let asks = Cell::new(0);
        let plain = || {
            asks.set(asks.get() + 1);
            Ok(fallback.clone())
        };
        assert_eq!(stood_files(full, "wanted", &plain), expected);
        assert_eq!(asks.get(), calls);
    }
}
