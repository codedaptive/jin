use std::cell::Cell;
use std::collections::BTreeMap;
use std::path::PathBuf;

use receipts::{Receipt, ReceiptFileError, RunScope, StoredReceipt};

use super::without_bad_store_copies::without_bad_store_copies;

fn stored(id: &str, in_directory: bool) -> StoredReceipt {
    StoredReceipt { receipt: Receipt { id: id.into(), ..Default::default() }, scope: RunScope::Whole, in_directory }
}

#[test]
fn without_bad_store_copies_drops_only_store_copies_that_are_not_receipts() {
    type Read = Result<BTreeMap<String, String>, ReceiptFileError>;
    type Row = (&'static str, StoredReceipt, Read, bool, Vec<&'static str>, usize);
    let mismatch = ReceiptFileError::NameMismatch {
        path: PathBuf::from("/r/.jin/receipts/abc.json"),
        name: "abc".into(),
        text_id: "def".into(),
    };
    let io = ReceiptFileError::Io { path: PathBuf::from("/r/.jin/receipts/abc.json"), error: "denied".into() };
    // name, the candidate, what its read returns, kept, the notes, times read.
    let rows: [Row; 4] = [
        ("directory candidate", stored("abc", true), Err(mismatch.clone()), true, vec![], 0),
        ("store copy read whole", stored("abc", false), Ok(BTreeMap::new()), true, vec![], 1),
        (
            "store copy not a receipt",
            stored("abc", false),
            Err(mismatch),
            false,
            vec![
                "store copy of receipt abc is not a receipt: /r/.jin/receipts/abc.json: the name abc does not match \
                 the text, whose id is def",
            ],
            1,
        ),
        ("store copy unreadable", stored("abc", false), Err(io), true, vec![], 1),
    ];
    for (name, candidate, answer, kept, notes, reads) in rows {
        let read_count = Cell::new(0);
        let read = |_: &StoredReceipt| {
            read_count.set(read_count.get() + 1);
            answer.clone()
        };
        let (left, got_notes) = without_bad_store_copies(vec![candidate.clone()], &read);
        let want: Vec<StoredReceipt> = if kept { vec![candidate] } else { Vec::new() };
        assert_eq!(left, want, "{name}: candidates left");
        assert_eq!(got_notes, notes, "{name}: notes");
        assert_eq!(read_count.get(), reads, "{name}: reads");
    }
}
