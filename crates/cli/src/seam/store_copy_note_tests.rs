use std::path::PathBuf;

use receipts::ReceiptFileError;

use super::store_copy_note::store_copy_note;

#[test]
fn store_copy_note_says_as_of_the_index_build_only_for_a_copy_refused_then() {
    let mismatch = ReceiptFileError::NameMismatch {
        path: PathBuf::from("/r/.jin/receipts/unit/abc.json"),
        name: "abc".into(),
        text_id: "def".into(),
    };
    // false: a copy found bad this call, plain; true: a copy refused at the index build, dated.
    let rows: [(bool, &str); 2] = [
        (
            false,
            "store copy of receipt abc is not a receipt: /r/.jin/receipts/unit/abc.json: the name abc does not match \
             the text, whose id is def",
        ),
        (
            true,
            "store copy of receipt abc is not a receipt: /r/.jin/receipts/unit/abc.json: the name abc does not match \
             the text, whose id is def (as of the last index build)",
        ),
    ];
    for (at_index_build, want) in rows {
        assert_eq!(store_copy_note("abc", &mismatch, at_index_build), want, "at_index_build {at_index_build}");
    }
}
