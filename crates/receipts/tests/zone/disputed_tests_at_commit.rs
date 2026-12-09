use std::fs;

use receipts::{check_folder_name, seal_full_receipt, test_list_name, Dispute, FailingTest, FullReceipt, RunScope, Verdict};
use tempfile::TempDir;

use crate::git_support::{commit, git, write};
use crate::support::receipt;

/// One case: its name, the list written in the hashed and in the legacy folder (`None` writes none there, and no
/// receipt file either), a mode, and the names expected. The mode sets what the proven receipt skipped and how its
/// `<id>.json` is written (`normal` skips none; `skipped`, `missing`, `unreadable` and `different id` skip one, the
/// file being sound, absent, not JSON, or holding another id), whether the list is committed (`uncommitted`), or what
/// is queried (`missing commit`, `not a repository`).
type Row = (&'static str, Option<&'static [u8]>, Option<&'static [u8]>, &'static str, &'static [&'static str]);

#[test]
fn disputed_tests_at_commit_reads_only_the_commit() {
    let rows: [Row; 14] = [
        ("hashed folder", Some(b"suite::two\nsuite::one\n"), None, "normal", &["suite::one", "suite::two"]),
        ("legacy folder", None, Some(b"suite::two\nsuite::one\n"), "normal", &["suite::one", "suite::two"]),
        ("both folders", Some(b"suite::two\n"), Some(b"suite::one\n"), "normal", &["suite::two"]),
        ("missing list", None, None, "normal", &[]),
        ("skipped names", Some(b"suite::one\nsuite::two\n"), None, "skipped", &["suite::two"]),
        ("legacy skipped names", None, Some(b"suite::one\nsuite::two\n"), "skipped", &["suite::two"]),
        ("missing json", Some(b"suite::one\nsuite::two\n"), None, "missing", &[]),
        ("unreadable json", Some(b"suite::one\nsuite::two\n"), None, "unreadable", &[]),
        ("different json id", Some(b"suite::one\nsuite::two\n"), None, "different id", &["suite::two"]),
        ("non-utf8 list", Some(b"suite::one\n\xff"), None, "normal", &[]),
        ("non-utf8 hashed list beside a good legacy list", Some(b"suite::one\n\xff"), Some(b"suite::one\nsuite::two\n"), "normal", &[]),
        ("uncommitted list", Some(b"suite::one\nsuite::two\n"), None, "uncommitted", &[]),
        ("missing commit", Some(b"suite::one\nsuite::two\n"), None, "missing commit", &[]),
        ("not a repository", Some(b"suite::one\nsuite::two\n"), None, "not a repository", &[]),
    ];
    for (name, hashed_list, legacy_list, mode, expected) in rows {
        let repo = TempDir::new().unwrap();
        let root = repo.path();
        git(root, &["init"]);
        let (sealed, _, _) = receipt(RunScope::Whole, "linux-x86_64", 1, Verdict::Proven);
        let mut proven = sealed.receipt;
        proven.check.id = "cargo test".into();
        proven.tests.skipped = u64::from(matches!(mode, "skipped" | "missing" | "unreadable" | "different id"));
        let full = seal_full_receipt(FullReceipt {
            receipt: proven, numbers: vec![], reproduces: None, replaces: vec![], settles: vec![],
            skipped_tests: if matches!(mode, "skipped" | "different id") { vec!["suite::one".into()] } else { vec![] },
            not_counted: false,
        }).unwrap();
        let proven = full.receipt;
        let (sealed, _, _) = receipt(RunScope::Whole, "linux-x86_64", 2, Verdict::Failed);
        let mut failed = sealed.receipt;
        failed.check.id = "cargo test".into();
        failed.tests.failures = ["suite::two", "suite::one", "suite::two", "suite::other"].iter().map(|test| FailingTest {
            name: (*test).into(), place: "test.rs:1".into(), message: "failed".into(),
        }).collect();
        let list_name = test_list_name(&proven.tests.list);
        let hashed = format!("validation/jin/{}", check_folder_name("cargo test"));
        let legacy = "validation/jin/cargo test";
        for (folder, list) in [(&*hashed, hashed_list), (legacy, legacy_list)] {
            if let Some(bytes) = list {
                fs::create_dir_all(root.join(folder)).unwrap();
                fs::write(root.join(folder).join(&list_name), bytes).unwrap();
                let json = match mode {
                    "missing" => None,
                    "unreadable" => Some("not JSON".to_owned()),
                    "different id" => {
                        let mut value: serde_json::Value = serde_json::from_str(&full.text).unwrap();
                        value["id"] = "different-id".into();
                        Some(serde_json::to_string(&value).unwrap())
                    }
                    _ => Some(full.text.clone()),
                };
                if let Some(json) = json {
                    write(root, &format!("{folder}/{}.json", proven.id), &json);
                }
            }
        }
        write(root, "tracked.txt", "initial\n");
        if mode == "uncommitted" {
            fs::remove_file(root.join(&hashed).join(&list_name)).unwrap();
        }
        commit(root, "fixture");
        let head = git(root, &["rev-parse", "HEAD"]);
        if mode == "uncommitted" {
            write(root, &format!("{hashed}/{list_name}"), "suite::one\nsuite::two\n");
        }
        let non_repo = TempDir::new().unwrap();
        let query_root = if mode == "not a repository" { non_repo.path() } else { root };
        let revision = if mode == "missing commit" { "0000000000000000000000000000000000000000" } else { &head };
        let dispute = Dispute { receipts: vec![proven, failed] };
        assert_eq!(receipts::disputed_tests_at_commit(query_root, revision, &dispute), expected, "{name}");
    }
}
