use std::path::Path;

use crate::receipt::ReceiptFileError;

use super::refused_line;

#[test]
fn a_file_that_is_not_json_is_named_from_the_top_of_the_repository() {
    let error = ReceiptFileError::NotJson { path: Path::new("/repo/validation/tensile/unit/x.json").to_path_buf() };
    assert_eq!(refused_line(Path::new("/repo"), &error), "validation/tensile/unit/x.json: not JSON");
}

#[test]
fn a_name_mismatch_names_the_file_and_both_ids() {
    let error = ReceiptFileError::NameMismatch {
        path: Path::new("/repo/validation/tensile/unit/wrong-id.json").to_path_buf(),
        name: "wrong-id".into(),
        text_id: "0123456789abcdef".into(),
    };
    assert_eq!(
        refused_line(Path::new("/repo"), &error),
        "validation/tensile/unit/wrong-id.json: the name wrong-id does not match the text, whose id is 0123456789abcdef"
    );
}
