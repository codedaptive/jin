use std::path::{Path, PathBuf};

use checks::Problem;
use receipts::ReceiptFileError;

use super::problem_from_refused;

const FIX: &str = "only tn writes under validation/tensile/: restore the file from git, or remove it";

#[test]
fn problem_from_refused_names_the_file_and_what_is_wrong() {
    let inside = PathBuf::from("/repo/validation/tensile/unit/0123456789abcdef.json");
    let rows = [
        (
            ReceiptFileError::Io { path: inside.clone(), error: "permission denied".into() },
            "validation/tensile/unit/0123456789abcdef.json",
            "cannot be read: permission denied",
        ),
        (
            ReceiptFileError::NotJson { path: PathBuf::from("/elsewhere/x.json") },
            "/elsewhere/x.json",
            "is not JSON, so it is not a receipt",
        ),
        (
            ReceiptFileError::NameMismatch {
                path: inside.clone(),
                name: "0123456789abcdef".into(),
                text_id: "fedcba9876543210".into(),
            },
            "validation/tensile/unit/0123456789abcdef.json",
            "its name 0123456789abcdef does not match its text, whose id is fedcba9876543210, so it is not a receipt",
        ),
        (
            ReceiptFileError::BadShape { path: inside, detail: "missing field `code`".into() },
            "validation/tensile/unit/0123456789abcdef.json",
            "is not a receipt: missing field `code`",
        ),
    ];
    for (error, file, what) in rows {
        let expected = Problem { file: file.into(), line: 1, col: 1, what: what.into(), fix: FIX.into() };
        assert_eq!(problem_from_refused(Path::new("/repo"), &error), expected, "{error:?}");
    }
}
