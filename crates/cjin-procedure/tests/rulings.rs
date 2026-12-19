// codechi:test rit
//! One test per ruling 30 to 38 (and 19 as replaced), against the stand-ins.
mod stand_ins;
use cjin_store::{Inventories, Observations, Receipts, SavedRun};
use stand_ins::{id, ran, Repo};

#[test]
fn r30_nothing_outside_the_scope_is_read_checked_or_refused() {
    let mut repo = Repo::new();
    repo.edit("a/src.py", "2");
    repo.declared = vec![("b/test_odd.py".into(), "odd".into())];
    repo.undeclared = vec!["b/test_loose.py".into()];
    repo.outcomes.insert(id("b/test_loose.py"), "pass".into());
    repo.reaches.get_mut("a/src.py").unwrap().extend(["b/test_b.py".to_string(), "b/test_loose.py".into()]);
    let (report, proved) = repo.prove("zit", None, false, false);
    proved.unwrap();
    assert_eq!(ran(&report), [id("a/test_one.py"), id("a/test_two.py")], "{}", report.text());
    assert_eq!(report.exit, 0);
    assert!(repo.store.inventories_of("py:b").unwrap().is_empty(), "zone b's root was listed");
    assert!(!report.text().contains("b/test_"), "{}", report.text());
}

#[test]
fn r31_a_path_guess_never_makes_a_test_file() {
    let mut repo = Repo::new();
    repo.edit("a/src.py", "2");
    repo.undeclared = vec!["a/test_helpers.py".into()];
    repo.reaches.get_mut("a/src.py").unwrap().push("a/test_helpers.py".into());
    let (report, proved) = repo.prove("zut", None, false, false);
    proved.unwrap();
    assert_eq!(ran(&report), [id("a/test_one.py")]);
    assert_eq!(report.exit, 0, "{}", report.text());
}

#[test]
fn r32_tings_reach_alone_makes_a_result_stale_and_the_same_failure_is_not_run_again() {
    let mut repo = Repo::new();
    repo.reads.insert(id("a/test_one.py"), vec!["b/src.py".into()]);
    repo.outcomes.insert(id("a/test_one.py"), "fail".into());
    repo.edit("a/src.py", "2");
    let (report, _) = repo.prove("zut", None, false, false);
    assert_eq!(ran(&report), [id("a/test_one.py")]);
    assert!(report.findings.iter().any(|f| f == &format!("{} is declared zut but reads b/src.py in zone:b; those reads never make it stale.", id("a/test_one.py"))),
        "{:?}", report.findings);
    let (again, _) = repo.prove("zut", None, false, false);
    assert!(ran(&again).is_empty(), "{}", again.text());
    assert_eq!(again.answered.len(), 1);
    assert_eq!(again.exit, 1);
    repo.edit("b/src.py", "2");
    let (outside, _) = repo.prove("zut", Some("a"), false, false);
    assert!(ran(&outside).is_empty(), "a read in another zone made it stale: {}", outside.text());
    repo.edit("a/src.py", "3");
    let (reached, _) = repo.prove("zut", Some("a"), false, false);
    assert_eq!(ran(&reached), [id("a/test_one.py")], "its recorded reads overruled Ting: {}", reached.text());
}

#[test]
fn r33_a_test_picked_by_its_reads_runs_alone() {
    let mut repo = Repo::new();
    let other = "py:a/test_three.py::other".to_string();
    repo.outcomes.insert(other.clone(), "pass".into());
    repo.reads.insert(id("a/test_three.py"), vec!["a/data.txt".into()]);
    repo.edit("a/data.txt", "1");
    repo.base.insert("a/data.txt".into(), "1".into());
    repo.prove("zut", None, false, true).1.unwrap();
    repo.edit("a/data.txt", "2");
    let (report, proved) = repo.prove("zut", None, false, false);
    proved.unwrap();
    assert_eq!(ran(&report), [id("a/test_three.py")], "{}", report.text());
    let receipt = repo.store.latest_receipt("zone:a", "zut").unwrap().unwrap();
    assert!(receipt.tests.iter().any(|t| t.test == other), "the untouched sibling lost its result");
}

#[test]
fn r34_a_receipt_says_what_it_stands_for_and_a_missing_result_is_never_a_pass() {
    let mut repo = Repo::new();
    repo.edit("a/src.py", "2");
    repo.prove("zut", Some("a"), false, false).1.unwrap();
    let partial = repo.store.latest_receipt("zone:a", "zut").unwrap().unwrap();
    assert!(!partial.complete);
    let (full, _) = repo.prove("zut", Some("a"), false, true);
    assert!(full.findings.iter().any(|f| f.contains("a full run does not trust it")), "{:?}", full.findings);
    let mut every = ran(&full);
    every.extend(full.answered.iter().map(|(c, _)| c.id.clone()));
    every.sort();
    assert_eq!(every, [id("a/test_one.py"), id("a/test_three.py")]);
    assert!(repo.store.latest_receipt("zone:a", "zut").unwrap().unwrap().complete);
    let (trusted, _) = repo.prove("zut", Some("a"), false, true);
    assert!(trusted.receipts[0].contains("(every test, 2 tests)"), "{:?}", trusted.receipts);

    repo.edit("b/src.py", "2");
    let (empty, _) = repo.prove("zit", Some("b"), false, false);
    assert!(empty.findings.iter().any(|f| f.starts_with("zone:b zit holds with no test")), "{:?}", empty.findings);

    repo.edit("a/src.py", "3");
    repo.silent = vec![id("a/test_one.py")];
    let (silent, _) = repo.prove("zut", Some("a"), false, false);
    assert_ne!(silent.exit, 0);
    assert!(silent.not_run.iter().chain(&silent.findings).all(|l| !l.contains("zone:a zut holds")));
    assert!(repo.store.latest_receipt("zone:a", "zut").unwrap().is_none_or(|r| r.files.get("a/src.py").map(String::as_str) != Some("3")), "a receipt was written without a result");
}

#[test]
fn r35_a_failure_removes_every_receipt_that_stood_on_it() {
    let mut repo = Repo::new();
    repo.edit("a/src.py", "2");
    repo.prove("zit", Some("a"), false, false).1.unwrap();
    let zut = repo.store.latest_receipt("zone:a", "zut").unwrap().unwrap();
    let zit = repo.store.latest_receipt("zone:a", "zit").unwrap().unwrap();
    assert_eq!(zit.children, [zut.id()]);
    let test = id("a/test_one.py");
    let run = SavedRun { test: &test, key: "elsewhere", rows: &[], duration_ms: 1, platform: "test", outcome: "fail", output: "",
        caller: "other", group: None };
    repo.store.save_runs(&[run]).unwrap();
    assert_eq!(repo.store.receipt(&zut.id()).unwrap(), None);
    assert_eq!(repo.store.receipt(&zit.id()).unwrap(), None);
    let (report, _) = repo.prove("zit", Some("a"), false, false);
    assert!(report.receipts.is_empty(), "{:?}", report.receipts);
}

#[test]
fn r36_a_declared_level_not_listed_runs_and_is_named() {
    let mut repo = Repo::new();
    repo.edit("a/test_odd.py", "1");
    repo.outcomes.insert(id("a/test_odd.py"), "pass".into());
    repo.declared = vec![("a/test_odd.py".into(), "unit".into())];
    let (report, proved) = repo.prove("zut", None, false, false);
    proved.unwrap();
    assert!(report.refusal.is_none(), "{}", report.text());
    assert_eq!(report.exit, 0, "{}", report.text());
    assert!(report.findings.iter().any(|line| line.contains("a/test_odd.py declares level unit, which jin.toml does not list")), "{}", report.text());
    assert!(ran(&report).contains(&id("a/test_odd.py")), "{}", report.text());
    assert!(report.findings.iter().any(|l| l.contains("Declare one of: zut, zit, rit")));
}

#[test]
fn r37_a_full_run_of_one_zone() {
    let repo = Repo::new();
    let (report, proved) = repo.prove("rit", Some("a"), false, true);
    proved.unwrap();
    let mut ran = ran(&report);
    ran.sort();
    assert_eq!(ran, [id("a/test_one.py"), id("a/test_three.py"), id("a/test_two.py")], "{}", report.text());
    assert_eq!(repo.store.latest_receipt("zone:b", "zut").unwrap(), None);
    assert_eq!(repo.store.latest_receipt("repo", "rit").unwrap(), None);
}

#[test]
fn r38_plan_lists_runs_and_writes_nothing() {
    let mut repo = Repo::new();
    repo.edit("a/src.py", "2");
    let (report, proved) = repo.prove("rit", None, true, false);
    proved.unwrap();
    assert!(report.ran.is_empty() && report.answered.is_empty());
    assert!(!report.planned.is_empty());
    assert!(repo.store.inventories_of("py:a").unwrap().is_empty());
    assert!(repo.store.observations_of(&[id("a/test_one.py")]).unwrap().is_empty());
    assert_eq!(repo.store.latest_receipt("zone:a", "zut").unwrap(), None);
}

#[test]
fn r19_a_test_inside_a_product_file_runs_with_its_feedback_line() {
    let mut repo = Repo::new();
    let inline = "rs:a/unit/lib::tests::inside".to_string();
    repo.inline.insert(inline.clone(), "a/src.py".into());
    repo.outcomes.insert(inline.clone(), "pass".into());
    repo.edit("a/src.py", "2");
    let (report, proved) = repo.prove("zut", None, false, false);
    proved.unwrap();
    assert!(ran(&report).contains(&inline), "{}", report.text());
    assert_eq!(report.exit, 0);
    let line = report.findings.iter().find(|f| f.starts_with("a/src.py holds 1 tests inside product code")).expect("feedback line");
    assert!(line.contains("every result that reaches it goes stale") && line.contains("#[cfg(test)] mod tests;"), "{line}");
}

#[test]
fn r20_a_commit_made_without_proving_still_touches_the_zone() {
    let mut repo = Repo::new();
    repo.edit("a/src.py", "2");
    repo.prove("zut", None, false, false).1.unwrap();
    repo.edit("a/src.py", "3");
    repo.base.insert("a/src.py".into(), "3".into());
    let (report, proved) = repo.prove("zut", None, false, false);
    proved.unwrap();
    assert_eq!(ran(&report), [id("a/test_one.py")], "{}", report.text());
}
