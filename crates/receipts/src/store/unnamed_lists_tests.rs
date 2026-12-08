use std::fs;
use std::path::PathBuf;

use tempfile::TempDir;

use crate::directory::{check_dir, directory_root, test_receipt};
use crate::receipt::{seal_receipt, Verdict};

use super::unnamed_lists;

#[test]
fn unnamed_lists_finds_each_list_no_receipt_file_names() {
    let repo = TempDir::new().unwrap();
    let parent = directory_root(repo.path());

    // "plain", not "unit": on a filesystem that ignores case, `unit/` would be the `Unit` row's legacy folder.
    let unit = check_dir(repo.path(), "plain");
    fs::create_dir_all(&unit).unwrap();
    let (named, _) = test_receipt("plain", "linux-x86_64", 1, Verdict::Proven, &["t::a"]);
    fs::write(unit.join(format!("{}.json", named.receipt.id)), &named.text).unwrap();
    fs::write(unit.join(format!("tests-{}.txt", named.receipt.tests.list)), "t::a\n").unwrap();
    fs::write(unit.join("tests-ffff.txt"), "t::stray\n").unwrap();
    fs::create_dir(unit.join("tests-0.txt")).unwrap();
    fs::write(unit.join("bad.json"), "not a receipt").unwrap();
    fs::write(unit.join("notes.md"), "notes").unwrap();

    let hashed = check_dir(repo.path(), "Unit");
    let legacy = parent.join("Unit");
    fs::create_dir_all(&hashed).unwrap();
    fs::create_dir_all(&legacy).unwrap();
    let (earlier, _) = test_receipt("Unit", "linux-x86_64", 1, Verdict::Proven, &["t::b"]);
    let mut earlier = earlier.receipt;
    earlier.tests.earlier_list = Some("e4a2".into());
    let earlier = seal_receipt(earlier);
    fs::write(hashed.join(format!("{}.json", earlier.receipt.id)), &earlier.text).unwrap();
    fs::write(hashed.join(format!("tests-{}.txt", earlier.receipt.tests.list)), "t::b\n").unwrap();
    fs::write(legacy.join("tests-e4a2.txt"), "t::saved\n").unwrap();
    fs::write(legacy.join("tests-dead.txt"), "t::stray\n").unwrap();

    let rows: [(&str, Vec<PathBuf>); 3] = [
        ("plain", vec![unit.join("tests-0.txt"), unit.join("tests-ffff.txt")]),
        ("Unit", vec![legacy.join("tests-dead.txt")]),
        ("absent", Vec::new()),
    ];
    let mut failures = Vec::new();
    for (check, expected) in rows {
        let got = unnamed_lists(&parent, check);
        if got != expected {
            failures.push(format!("{check}: expected {expected:?}, got {got:?}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
