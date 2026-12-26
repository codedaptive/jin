mod stand_ins;

use cjin_rows::{Row, WT};
use cjin_store::{Observations, Receipts, SavedRun};
use stand_ins::{id, Repo};

#[test]
fn root_does_not_keep_an_unsound_out_of_scope_zone() {
    let mut failures = Vec::new();
    for (name, fault, kept) in [("sound", 0, true), ("newer failure", 1, false), ("broken child", 2, false), ("unreadable child", 3, false)] {
        let result = std::panic::catch_unwind(|| {
            let mut repo = Repo::new();
            let test = id("b/test_b.py");
            let (first, proved) = repo.prove("zit", Some("b"), false, true);
            proved.unwrap();
            assert_eq!(first.exit, 0, "{name}: {}", first.text());
            let mut zone = repo.store.latest_receipt("zone:b", "zit").unwrap().unwrap();
            zone.tests.clear();
            zone.children.clear();
            repo.save_receipt_now(&zone);
            if fault == 2 || fault == 3 {
                let stored = if fault == 3 { "unreadable:3:1" } else { "1" };
                repo.outside.insert("/outside/b".into(), stored.into());
                let mut child = zone.clone();
                child.node = "unit:b/input".into();
                child.outside.insert("/outside/b".into(), stored.into());
                let child_id = repo.save_receipt_now(&child);
                zone.children.push(child_id);
                repo.save_receipt_now(&zone);
                repo.outside.insert("/outside/b".into(), if fault == 3 { stored } else { "2" }.into());
            } else if fault == 1 {
                let rows = [Row::new(WT, "b/test_b.py", &repo.states["b/test_b.py"]), Row::new(WT, "b/src.py", "1")];
                repo.store.save_run(&SavedRun {
                    test: &test, key: "newer-failure", rows: &rows, duration_ms: 1, platform: "test",
                    outcome: "fail", reason: None, output: "failure", caller: "prove", group: None,
                }).unwrap();
            }
            assert_eq!(repo.store.receipt_for("zone:b", "zit", &zone.code).unwrap().map(|receipt| receipt.id()),
                Some(zone.id()), "{name}: the zone receipt must still exist");
            repo.edit("a/src.py", "2");
            let (report, proved) = repo.prove("rit", None, false, false);
            proved.unwrap();
            let root = repo.store.latest_receipt("repo", "rit").unwrap();
            if kept {
                assert!(root.is_some(), "{name}: root receipt missing: {}", report.text());
            }
            if let Some(root) = root {
                assert_eq!(root.children.contains(&zone.id()), kept, "{name}: {}", report.text());
            } else {
                assert!(!report.receipts.iter().any(|line| line.starts_with("repo rit:")), "{name}: {}", report.text());
            }
        });
        if result.is_err() {
            failures.push(name);
        }
    }
    assert!(failures.is_empty(), "failed rows: {failures:?}");
}
