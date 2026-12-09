use super::not_receipts_of::not_receipts_of;
use receipts::ReceiptFileError;
use std::path::PathBuf;

fn not_json(path: &str) -> ReceiptFileError {
    ReceiptFileError::NotJson { path: PathBuf::from(path) }
}

fn bad_shape(path: &str) -> ReceiptFileError {
    ReceiptFileError::BadShape { path: PathBuf::from(path), detail: "missing field `code`".into() }
}

#[test]
fn not_receipts_of_keeps_the_files_in_the_checks_folders_that_are_not_receipts() {
    let refused = vec![
        not_json("/repo/validation/jin/demo/a.json"),
        ReceiptFileError::Io { path: PathBuf::from("/repo/validation/jin/demo/b.json"), error: "denied".into() },
        bad_shape("/repo/validation/jin/other/c.json"),
        ReceiptFileError::NameMismatch {
            path: PathBuf::from("validation/jin/demo/d.json"),
            name: "d".into(),
            text_id: "e".into(),
        },
        bad_shape("/repo/validation/jin/unowned/e.json"),
        bad_shape("/repo/validation/jin/unit-4e545960f1bffc13/f.json"),
        not_json("/repo/validation/jin/Unit/g.json"),
        not_json("/repo/validation/jin/unit/h.json"),
    ];
    let rows: [(&str, &[usize]); 4] = [("demo", &[0, 3]), ("Unit", &[5, 6]), ("other", &[2]), ("absent", &[])];
    let mut failures = Vec::new();
    for (check, want) in rows {
        let want: Vec<&ReceiptFileError> = want.iter().map(|&i| &refused[i]).collect();
        let got = not_receipts_of(&refused, check);
        if got != want {
            failures.push(format!("{check}: got {got:?}, want {want:?}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
