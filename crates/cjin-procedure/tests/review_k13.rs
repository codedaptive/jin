// codechi:test rit
//! The k13 review's procedure items (REVIEW-k13.md, list one), through the procedure against the stand-ins; each fails
//! on the k13 code.
mod stand_ins;
use stand_ins::{id, ran, Repo};

/// Adds `file` to the repository, committed at state 1.
fn add(repo: &mut Repo, file: &str) {
    for map in [&mut repo.states, &mut repo.base] {
        map.insert(file.into(), "1".into());
    }
}

/// Whether `text` says the tests of `file` would run.
fn would_run(text: &str, file: &str) -> bool {
    text.lines().any(|l| l.starts_with("would run") && l.contains(file))
}

/// Item 1: a plan reaching an undeclared pytest file that the runner's stored listing names tests in refuses with the
/// line to add, as a proof does; it never says the file's tests would run.
#[test]
fn item_1_a_plan_reaching_an_undeclared_python_test_file_refuses() {
    let mut repo = Repo::new();
    add(&mut repo, "a/test_loose.py");
    repo.undeclared.push("a/test_loose.py".into());
    repo.outcomes.insert(id("a/test_loose.py"), "pass".into());
    let (first, proved) = repo.prove("zut", Some("a"), false, true);
    proved.unwrap_or_else(|e| panic!("{e} {}", first.text()));
    repo.reaches.get_mut("a/src.py").unwrap().push("a/test_loose.py".into());
    repo.edit("a/src.py", "2");
    let (plan, proved) = repo.prove("zut", Some("a"), true, false);
    proved.unwrap();
    let text = plan.text();
    assert!(plan.refusal.as_deref().unwrap_or_default().contains("a/test_loose.py declares no level. Add this line"), "{text}");
    assert!(!would_run(&text, "a/test_loose.py"), "{text}");
    assert_eq!(plan.exit, 3, "{text}");
}

/// Item 1: the same for a Rust integration test file (`tests/`) that declares no level.
#[test]
fn item_1_a_plan_reaching_an_undeclared_integration_test_file_refuses() {
    let mut repo = Repo::new();
    let test = "rs:a/test/loose::works".to_string();
    add(&mut repo, "a/tests/loose.rs");
    repo.undeclared.push("a/tests/loose.rs".into());
    repo.inline.insert(test.clone(), "a/tests/loose.rs".into());
    repo.outcomes.insert(test, "pass".into());
    let (first, proved) = repo.prove("zut", Some("a"), false, true);
    proved.unwrap_or_else(|e| panic!("{e} {}", first.text()));
    repo.reaches.get_mut("a/src.py").unwrap().push("a/tests/loose.rs".into());
    repo.edit("a/src.py", "2");
    let (plan, proved) = repo.prove("zut", Some("a"), true, false);
    proved.unwrap();
    let text = plan.text();
    assert!(plan.refusal.as_deref().unwrap_or_default().contains("a/tests/loose.rs declares no level. Add this line"), "{text}");
    assert!(!would_run(&text, "a/tests/loose.rs"), "{text}");
}

/// Item 1: with no stored listing, a changed file declaring no level is not yet known, never "would run"; once a
/// listing named no test in it, the plan says nothing of it.
#[test]
fn item_1_a_file_declaring_no_level_is_never_planned_to_run() {
    let mut repo = Repo::new();
    repo.listing_rows = true;
    repo.edit("a/src.py", "2");
    let (plan, proved) = repo.prove("zut", Some("a"), true, false);
    proved.unwrap();
    let text = plan.text();
    assert!(!would_run(&text, "a/src.py"), "{text}");
    assert!(text.lines().any(|l| l.starts_with("plan zone:a zut: not yet known") && l.contains("a/src.py")), "{text}");
    let (proof, proved) = repo.prove("zut", Some("a"), false, false);
    proved.unwrap_or_else(|e| panic!("{e} {}", proof.text()));
    repo.edit("a/src.py", "3");
    let (plan, proved) = repo.prove("zut", Some("a"), true, false);
    proved.unwrap();
    let text = plan.text();
    assert!(!plan.planned.iter().any(|l| l.contains("not yet known") || l.contains("in a/src.py") || l.contains("reaches a/src.py")), "{text}");
    assert!(plan.planned.iter().any(|l| l.contains("the tests in a/test_one.py")), "{text}");
}

/// Item 2: a listing that fails for good (a build that does not compile) is recorded before the proof returns, so the
/// next plan and `proven` refuse for that root and say why.
#[test]
fn item_2_a_listing_that_fails_for_good_is_recorded() {
    let mut repo = Repo::new();
    repo.broken = vec!["py:a".into()];
    repo.edit("a/src.py", "2");
    let (report, proved) = repo.prove("zut", Some("a"), false, false);
    let error = proved.err().unwrap_or_default();
    assert!(error.contains("a does not compile"), "{error} {}", report.text());
    let (plan, _) = repo.prove("zut", Some("a"), true, false);
    let refusal = plan.refusal.clone().unwrap_or_default();
    assert!(refusal.contains("the last listing of py:a failed") && refusal.contains("a does not compile"), "{}", plan.text());
    let (proven, _) = repo.proven("zut", Some("a"));
    assert_eq!(proven.exit, 3, "{}", proven.text());
    assert!(proven.refusal.as_deref().unwrap_or_default().contains("the last listing of py:a failed"), "{}", proven.text());
}

/// A Swift package in zone `a` (runner `sw`, root `a`) whose test target `a/Tests/ShopTests/` holds the declared test
/// file `CartTests.swift` (zut) and one test Ting could not place in a file, which belongs to the target as a whole
/// (ruling 81) and is built from `a/Sources/Cart.swift`. Proved once in full.
fn package() -> (Repo, String) {
    let mut repo = Repo::new();
    repo.swift_roots = vec!["a".into()];
    for file in ["a/Tests/ShopTests/CartTests.swift", "a/Sources/Cart.swift"] {
        add(&mut repo, file);
    }
    repo.declared.push(("a/Tests/ShopTests/CartTests.swift".into(), "zut".into()));
    let test = "sw:a/Tests/ShopTests/::ShopTests.CartTests/testTotal".to_string();
    repo.outcomes.insert(test.clone(), "pass".into());
    repo.inline.insert(test.clone(), "a/Tests/ShopTests/".into());
    repo.compiled.insert(test.clone(), vec!["a/Sources/Cart.swift".into()]);
    let (first, proved) = repo.prove("zut", Some("a"), false, true);
    proved.unwrap_or_else(|e| panic!("{e} {}", first.text()));
    assert!(ran(&first).contains(&test), "{}", first.text());
    (repo, test)
}

/// Item 5: a test Ting could not place, picked by its own id (its stored result was built from a file that changed),
/// keeps its target through the Swift listing: its target is listed and the test runs.
#[test]
fn item_5_a_target_test_picked_by_its_id_is_listed_and_runs() {
    let (mut repo, test) = package();
    repo.edit("a/Sources/Cart.swift", "2");
    let (report, proved) = repo.prove("zut", Some("a"), false, false);
    proved.unwrap_or_else(|e| panic!("{e} {}", report.text()));
    assert!(ran(&report).contains(&test), "{}", report.text());
}

/// Item 5: such a test that no listing names now, while no file of its target changed, is not taken for a deleted
/// test: the proof refuses, as for a test of a file (its id is made when the tests are collected).
#[test]
fn item_5_a_target_test_no_listing_names_is_not_taken_for_deleted() {
    let (mut repo, test) = package();
    repo.outcomes.remove(&test);
    repo.outcomes.insert("sw:a/Tests/ShopTests/::ShopTests.CartTests/testTotal2".into(), "pass".into());
    repo.edit("a/Sources/Cart.swift", "2");
    let (report, proved) = repo.prove("zut", Some("a"), false, false);
    let error = proved.err().unwrap_or_default();
    assert!(error.contains(&format!("{test} was picked")), "{error} {}", report.text());
}

/// Item 5: a new declared test file of a target whose tests Ting could not place is not refused as holding no test.
#[test]
fn item_5_a_new_test_file_of_a_target_with_unplaced_tests_is_not_empty() {
    let (mut repo, test) = package();
    repo.edit("a/Tests/ShopTests/NewTests.swift", "1");
    repo.declared.push(("a/Tests/ShopTests/NewTests.swift".into(), "zut".into()));
    let (report, proved) = repo.prove("zut", Some("a"), false, false);
    proved.unwrap_or_else(|e| panic!("{e} {}", report.text()));
    let answered = report.answered.iter().any(|(case, _)| case.id == test);
    assert!(answered || ran(&report).contains(&test), "{}", report.text());
}

/// Part B (note, proven.rs): `proven` counts the tests each receipt that holds stands for, as `prove` does (ruling 85).
#[test]
fn proven_counts_the_tests_its_held_receipts_stand_for() {
    let repo = Repo::new();
    let (first, proved) = repo.prove("zut", Some("a"), false, true);
    proved.unwrap_or_else(|e| panic!("{e} {}", first.text()));
    let (report, result) = repo.proven("zut", Some("a"));
    result.unwrap();
    let text = report.text();
    assert_eq!(report.exit, 0, "{text}");
    assert!(text.ends_with("2 tests: 2 answered (2 by receipt), 0 ran, 0 remaining. exit 0"), "{text}");
}
