// codechi:test zit
mod stand_ins;
use cjin_rows::{Row, WT};
use cjin_store::Inventories;
use stand_ins::Repo;

fn plan_with(failed: bool, full: bool) -> String {
    let mut repo = Repo::new();
    repo.roots = vec!["a".into()];
    repo.cargo_roots.clear();
    repo.undeclared.push("a/loose.py".into());
    repo.states.insert("a/loose.py".into(), "1".into());
    repo.base.insert("a/loose.py".into(), "1".into());
    if !full {
        repo.reaches.insert("a/src.py".into(), vec!["a/loose.py".into()]);
        repo.edit("a/src.py", "2");
    }
    if failed {
        repo.store.save_failed_inventory("py:a", "k", &[Row::new(WT, "a/loose.py", "1")], "1:collection failed").unwrap();
    }
    let (report, result) = repo.prove("zut", Some("a"), true, full);
    result.unwrap();
    report.text()
}

#[test]
fn plan_does_not_treat_failed_listing_reads_as_coverage() {
    let mut failures = Vec::new();
    for (name, full, expected) in [
        ("picked file", false, "not yet known: the change reaches a/loose.py"),
        ("full run", true, "size: how many tests this proof would run is not yet known"),
    ] {
        if std::panic::catch_unwind(|| {
            let without = plan_with(false, full);
            assert!(without.contains(expected), "{without}");
            assert_eq!(plan_with(true, full), without);
        }).is_err() {
            failures.push(name);
        }
    }
    assert!(failures.is_empty(), "failed rows: {failures:?}");
}

#[test]
fn failed_cargo_listing_is_needed_for_a_pick_outside_its_root() {
    let mut repo = Repo::new();
    repo.roots.clear();
    repo.cargo_roots = vec!["a/target".into()];
    repo.base.insert("a/target/src.rs".into(), "1".into());
    repo.states.insert("a/target/src.rs".into(), "1".into());
    repo.edit("a/test_one.py", "2");
    repo.store.save_failed_inventory(
        "rs:a/target", "failed", &[Row::new(WT, "a/target/src.rs", "1")], "1:target listing failed",
    ).unwrap();
    let (report, result) = repo.prove("zut", Some("a"), false, false);
    assert!(matches!(result, Err(cjin_runner::RunFault::Failed(ref message)) if message.contains("target listing failed")),
        "{result:?} {}", report.text());
}

#[test]
fn plan_keeps_ignored_from_stale_listing_when_matching_listing_failed() {
    let mut failures = Vec::new();
    for (name, failed) in [("no failed listing", false), ("matching failed listing", true)] {
        if std::panic::catch_unwind(|| {
            let mut repo = Repo::new();
            repo.edit("a/src.py", "2");
            repo.store.save_inventory_needing("py:a", "old", &[Row::new(WT, "a/src.py", "1")],
                &[], &["py:a/test_one.py::test_one".into()], None, &[]).unwrap();
            if failed {
                repo.store.save_failed_inventory("py:a", "failed", &[Row::new(WT, "a/src.py", "2")], "1:collection failed").unwrap();
            }
            let (report, result) = repo.prove("zut", Some("a"), true, true);
            result.unwrap();
            assert!(report.findings.iter().any(|line| line == "1 ignored test not run; --include-ignored to run them"), "{}", report.text());
        }).is_err() {
            failures.push(name);
        }
    }
    assert!(failures.is_empty(), "failed rows: {failures:?}");
}
