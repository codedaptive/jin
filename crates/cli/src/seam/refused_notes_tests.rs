use std::path::PathBuf;

use receipts::{RefusedCopy, ReceiptFileError};

use super::refused_notes::refused_notes;

#[test]
fn refused_notes_notes_each_refused_copy_of_the_check_once() {
    let mismatch = ReceiptFileError::NameMismatch {
        path: PathBuf::from("/r/.jin/receipts/unit/abc.json"),
        name: "abc".into(),
        text_id: "def".into(),
    };
    let io = ReceiptFileError::Io { path: PathBuf::from("/r/.jin/receipts/unit/abc.json"), error: "denied".into() };
    let copy = |folder: &str, error: &ReceiptFileError| RefusedCopy {
        check_folder: folder.into(),
        id: "abc".into(),
        error: error.clone(),
    };
    // name, the copy, the ids already noted, the notes for check `unit` (its folder is `unit`).
    let rows: [(&str, RefusedCopy, Vec<String>, Vec<&str>); 4] = [
        (
            "copy in the check's folder, not a receipt",
            copy("unit", &mismatch),
            vec![],
            vec![
                "store copy of receipt abc is not a receipt: /r/.jin/receipts/unit/abc.json: the name abc does not \
                 match the text, whose id is def (as of the last index build)",
            ],
        ),
        ("copy that cannot be read", copy("unit", &io), vec![], vec![]),
        ("copy in another check's folder", copy("lint", &mismatch), vec![], vec![]),
        ("copy already noted", copy("unit", &mismatch), vec!["abc".into()], vec![]),
    ];
    for (name, refused, noted, want) in rows {
        assert_eq!(refused_notes(&[refused], "unit", &noted), want, "{name}");
    }
}
