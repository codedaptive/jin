// codechi:test zit
mod stand_ins;

use stand_ins::{id, Repo};
use cjin_store::Inventories;

#[test]
fn listing_saved_before_a_stop_or_none_in_a_plan() {
    for (name, plan) in [("listing_saved_before_stop", false), ("plan_saves_no_listing", true)] {
        let mut repo = Repo::new();
        repo.edit("a/src.py", "2");
        repo.edit("b/src.py", "2");
        repo.stopping.push("py:b".into());
        let (report, proved, result) = repo.prove_carried("zut", None, plan, false);
        assert!(result.is_ok(), "{name}: {result:?}");
        if plan {
            assert_eq!(proved.listings_saved, 0, "{name}");
            assert!(repo.listed.lock().unwrap().is_empty(), "{name}");
        } else {
            assert_eq!(*repo.listed.lock().unwrap(), ["py:a", "py:b"], "{name}");
            assert_eq!(repo.store.inventories_of("py:a").unwrap().len(), 1, "{name}");
            assert_eq!(proved.listings_saved, 1, "{name}: {}", report.text());
            assert!(report.findings.iter().any(|line| line.contains("b listing was stopped")
                && line.contains("because Jin was told to stop")), "{name}: {}", report.text());
        }
    }
}

#[test]
fn listing_saved_before_fatal() {
    let mut repo = Repo::new();
    repo.roots = vec!["a".into(), "b".into()];
    repo.cargo_roots.clear();
    repo.edit("a/src.py", "2");
    repo.edit("b/src.py", "2");
    repo.broken.push("1:py:b".into());

    let (report, proved, result) = repo.prove_carried("zut", None, false, true);
    assert_eq!(stand_ins::failed(result), "1:b does not compile");
    assert_eq!(*repo.listed.lock().unwrap(), ["py:a", "py:b"]);
    assert_eq!(repo.store.inventories_of("py:a").unwrap().len(), 1);
    assert_eq!(proved.listings_saved, 1, "{}", report.text());
}

#[test]
fn listing_timeout_after_a_save_records_the_fault_and_carries_the_count() {
    for (name, level, full, listed) in [
        ("zut_full", "zut", true, &["py:a", "py:b"][..]),
        ("rit_targets", "rit", false, &["py:a", "py:a/src.py", "py:b", "py:b/src.py"][..]),
    ] {
        let mut repo = Repo::new();
        repo.roots = vec!["a".into(), "b".into()];
        repo.cargo_roots.clear();
        repo.edit("a/src.py", "2");
        repo.edit("b/src.py", "2");
        repo.faulting.push("py:b".into());

        let (report, proved, result) = repo.prove_carried(level, None, false, full);
        assert!(result.is_ok(), "{name}: {result:?}");
        assert!(report.faults.iter().any(|fault| fault.reason == "listing-timeout"), "{name}: {}", report.text());
        assert_eq!(report.exit, 4, "{name}: {}", report.text());
        assert!(report.ran.iter().any(|run| run.case.id.starts_with("py:a/")), "{name}: {}", report.text());
        assert_eq!(*repo.listed.lock().unwrap(), listed, "{name}: {}", report.text());
        assert_eq!(repo.store.inventories_of("py:a").unwrap().len(), 1, "{name}");
        assert!(repo.store.inventories_of("py:b").unwrap().is_empty(), "{name}");
        assert_eq!(proved.listings_saved, 1, "{name}: {}", report.text());
    }
}

#[test]
fn kept_listing_is_not_a_save() {
    let mut repo = Repo::new();
    repo.roots = vec!["a".into()];
    repo.cargo_roots.clear();
    repo.edit("a/src.py", "2");
    let rows = [cjin_rows::Row::new(cjin_rows::LIST, "a", "-")];
    let (tests, test_files) = stand_ins::py_listing(&["a/test_one.py"]);
    repo.store.save_inventory_needing("py:a", "kept", &rows, &tests, &[], None, &test_files).unwrap();

    let (report, proved, result) = repo.prove_carried("zut", None, false, true);
    assert!(result.is_ok(), "{result:?}");
    assert!(repo.current_rows.lock().unwrap().contains(&rows[0]));
    assert!(repo.listed.lock().unwrap().is_empty());
    assert!(repo.started_cases.lock().unwrap().contains(&id("a/test_one.py")));
    assert_eq!(proved.listings_saved, 0, "{}", report.text());
}

#[test]
fn ting_error_after_a_launch_keeps_the_launch_count() {
    let mut repo = Repo::new();
    repo.ting_once.push(id("a/test_one.py"));

    let (report, proved, result) = repo.prove_carried("zut", Some("a"), false, true);
    let error = stand_ins::failed(result);
    assert!(error.contains("ting-not-ready"), "{error}");
    assert!(!error.contains("nothing run"), "{error}");
    let started = repo.started_cases.lock().unwrap();
    assert_eq!(*started, [id("a/test_one.py")], "{}", report.text());
    assert_eq!(proved.launched, 1, "{}", report.text());
    assert!(!started.contains(&id("a/test_three.py")), "{}", report.text());
}

#[test]
fn store_unusable_after_a_launch_keeps_the_launch_count() {
    let mut repo = Repo::new();
    repo.unusable_at = Some(("save_runs", "store failed after launch".into()));

    let (report, proved, result) = repo.prove_carried("zut", Some("a"), false, true);
    let error = stand_ins::failed(result);
    assert!(error.starts_with("4:"), "{error}");
    assert!(error.contains("store-not-ready"), "{error}");
    assert!(error.contains("results not kept"), "{error}");
    assert!(!error.contains("nothing run"), "{error}");
    let started = repo.started_cases.lock().unwrap();
    assert_eq!(started.len(), 1, "{}", report.text());
    assert_eq!(proved.launched, 1, "{}", report.text());
}
