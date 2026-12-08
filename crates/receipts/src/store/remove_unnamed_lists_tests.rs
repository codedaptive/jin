use std::fs;

use tempfile::TempDir;

use crate::directory::{check_dir, directory_root, test_receipt};
use crate::receipt::Verdict;

use super::remove_unnamed_lists;

#[test]
fn remove_unnamed_lists_removes_and_counts_only_unnamed_lists() {
    let rows: [(&str, &[&str], usize); 3] = [
        ("no lists", &[], 0),
        ("only the named list", &["named"], 0),
        ("two unnamed beside the named", &["named", "tests-ffff.txt", "tests-0bad.txt"], 2),
    ];
    let mut failures = Vec::new();
    for (name, lists, expected_count) in rows {
        let repo = TempDir::new().unwrap();
        let folder = check_dir(repo.path(), "unit");
        fs::create_dir_all(&folder).unwrap();
        let (receipt, _) = test_receipt("unit", "linux-x86_64", 1, Verdict::Proven, &["t::a"]);
        let receipt_file = format!("{}.json", receipt.receipt.id);
        let named = format!("tests-{}.txt", receipt.receipt.tests.list);
        fs::write(folder.join(&receipt_file), &receipt.text).unwrap();
        for list in lists {
            let file = if *list == "named" { named.as_str() } else { *list };
            fs::write(folder.join(file), "t::a\n").unwrap();
        }
        let mut expected_left = vec![receipt_file];
        if lists.contains(&"named") {
            expected_left.push(named);
        }
        expected_left.sort();

        let count = remove_unnamed_lists(&directory_root(repo.path()), "unit").unwrap();
        let mut left: Vec<String> = fs::read_dir(&folder)
            .unwrap()
            .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
            .collect();
        left.sort();
        if (count, &left) != (expected_count, &expected_left) {
            failures.push(format!("{name}: expected ({expected_count}, {expected_left:?}), got ({count}, {left:?})"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
