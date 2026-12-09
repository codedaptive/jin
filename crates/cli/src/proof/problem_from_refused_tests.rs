use std::path::{Path, PathBuf};

use checks::Problem;
use receipts::ReceiptFileError;

use super::problem_from_refused;

const FIX: &str = "remove validation/jin/unit/0123456789abcdef.json, or restore it from history";

#[test]
fn problem_from_refused_names_the_file_and_what_is_wrong() {
    let inside = PathBuf::from("/repo/validation/jin/unit/0123456789abcdef.json");
    let rows = [
        (
            ReceiptFileError::Io { path: inside.clone(), error: "permission denied".into() },
            "validation/jin/unit/0123456789abcdef.json",
            "cannot be read: permission denied",
            "make the file readable by ccjin (its permissions), then run again",
        ),
        (
            ReceiptFileError::NotJson { path: PathBuf::from("/elsewhere/x.json") },
            "/elsewhere/x.json",
            "is not JSON, so it is not a receipt",
            "remove /elsewhere/x.json, or restore it from history",
        ),
        (
            ReceiptFileError::NameMismatch {
                path: inside.clone(),
                name: "0123456789abcdef".into(),
                text_id: "fedcba9876543210".into(),
            },
            "validation/jin/unit/0123456789abcdef.json",
            "its name 0123456789abcdef does not match its text, whose id is fedcba9876543210, so it is not a receipt",
            FIX,
        ),
        (
            ReceiptFileError::BadShape { path: inside, detail: "missing field `code`".into() },
            "validation/jin/unit/0123456789abcdef.json",
            "is not a receipt: missing field `code`",
            FIX,
        ),
    ];
    for (error, file, what, fix) in rows {
        let expected = Problem { file: file.into(), line: 1, col: 1, what: what.into(), fix: fix.into() };
        assert_eq!(problem_from_refused(Path::new("/repo"), &error), expected, "{error:?}");
    }
}
