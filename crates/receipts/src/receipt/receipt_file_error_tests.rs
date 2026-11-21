use std::path::PathBuf;

use super::ReceiptFileError;

#[test]
fn every_error_names_the_file() {
    let path = PathBuf::from("validation/tensile/unit/x.json");
    let errors = [
        (ReceiptFileError::Io { path: path.clone(), error: "denied".into() }, "cannot read: denied"),
        (ReceiptFileError::NotJson { path: path.clone() }, "not JSON"),
        (
            ReceiptFileError::NameMismatch { path: path.clone(), name: "x".into(), text_id: "0123456789abcdef".into() },
            "the name x does not match the text, whose id is 0123456789abcdef",
        ),
        (ReceiptFileError::BadShape { path: path.clone(), detail: "missing field".into() }, "not a receipt: missing field"),
    ];
    for (error, why) in errors {
        assert_eq!(error.to_string(), format!("validation/tensile/unit/x.json: {why}"));
    }
}
