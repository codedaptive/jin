use std::fs;

use tempfile::TempDir;

use crate::receipt::Verdict;
use super::{receipt_file_paths, test_receipt};

#[test]
fn receipt_file_paths_walks_only_receipt_candidates_in_path_order() {
    let empty = TempDir::new().unwrap();
    assert!(receipt_file_paths(empty.path()).is_empty(), "no directory");

    let repo = TempDir::new().unwrap();
    let top = repo.path().join("validation/jin");
    let (unit, _) = test_receipt("unit", "linux-x86_64", 1, Verdict::Proven, &["a"]);
    let (lint, _) = test_receipt("lint", "linux-x86_64", 2, Verdict::Failed, &["b"]);
    for (check, sealed) in [("unit", &unit), ("lint", &lint)] {
        fs::create_dir_all(top.join(check)).unwrap();
        fs::write(top.join(check).join(format!("{}.json", sealed.receipt.id)), &sealed.text).unwrap();
    }
    for name in ["unit/tests-0011.txt", "unit/.draft.json", "unit/notes.md", "stray.json"] {
        fs::write(top.join(name), "not a receipt").unwrap();
    }
    assert_eq!(receipt_file_paths(repo.path()), vec![
        top.join("lint").join(format!("{}.json", lint.receipt.id)),
        top.join("unit").join(format!("{}.json", unit.receipt.id)),
    ]);
}
