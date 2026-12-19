// codechi:test rit
//! The k13 review's procedure items (REVIEW-k13.md, list one), through the procedure against the stand-ins; each fails
//! on the k13 code.
mod stand_ins;
use stand_ins::{id, ran, Repo};
use cjin_rows::{Row, WT};
use cjin_store::Inventories;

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

#[test]
fn item_1_a_plan_names_an_undeclared_python_test_file() {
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
    assert!(plan.refusal.is_none(), "{text}");
    assert!(plan.findings.iter().any(|l| l.contains("a/test_loose.py declares no level. Add this line")), "{text}");
    assert!(plan.planned.iter().any(|l| l.contains("the tests in a/test_loose.py, which declares no level")), "{text}");
    assert_eq!(plan.exit, 0, "{text}");
}

#[test]
fn item_1_a_plan_names_an_undeclared_integration_test_file() {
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
    assert!(plan.refusal.is_none(), "{text}");
    assert!(plan.findings.iter().any(|l| l.contains("a/tests/loose.rs declares no level. Add this line")), "{text}");
    assert!(plan.planned.iter().any(|l| l.contains("the tests in a/tests/loose.rs, which declares no level")), "{text}");
    assert_eq!(plan.exit, 0, "{text}");
}

#[test]
fn item_1_a_file_without_listed_tests_is_not_planned_to_run() {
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
    assert!(!plan.planned.iter().any(|l| l.contains("not yet known") && l.contains("py:a") || l.contains("in a/src.py") || l.contains("reaches a/src.py")), "{text}");
    assert!(plan.planned.iter().any(|l| l.contains("the tests in a/test_one.py")), "{text}");
}

#[test]
fn plan_places_kept_ids_on_plan_only() {
    let mut failed = Vec::new();
    for (name, plan, stale, kept) in [
        ("plan", true, false, true), ("normal path", false, false, true),
        ("stale listing", true, true, true), ("no kept listing", true, false, false),
    ] {
        let result = std::panic::catch_unwind(|| {
            let mut repo = Repo::new();
            repo.edit("a/src.py", "2");
            if kept {
                let mut rows = vec![Row::new(WT, "a/test_one.py", if stale { "stale" } else { &repo.states["a/test_one.py"] })];
                let mut ids = vec![id("a/test_one.py")];
                if name == "plan" {
                    rows.push(Row::new(WT, "a/test_three.py", &repo.states["a/test_three.py"]));
                    ids.push(id("a/test_three.py"));
                }
                repo.store.save_inventory("py:a", "k", &rows, &ids, &[]).unwrap();
            }
            repo.unplaced = vec![id("a/test_one.py")];
            let (report, proved) = repo.prove("zut", Some("a"), plan, false);
            proved.unwrap_or_else(|error| panic!("{name}: {error} {}", report.text()));
            assert!(report.wide.is_none(), "{name}: {}", report.text());
            let placing = repo.placing.lock().unwrap();
            if plan && kept && !stale {
                assert!(placing.contains(&"py:a".to_string()), "{name}: missing py:a plan_places call; got {placing:?}");
                assert!(report.planned.iter().any(|line| line.contains("not yet known") && line.contains("py:a/test_one.py::test_one")), "{name}: {}", report.text());
                assert!(!report.planned.iter().any(|line| line.contains("py:a/test_three.py::test_three")), "{name}: {}", report.text());
            } else if plan {
                assert!(!placing.contains(&"py:a".to_string()), "{name}: unexpected py:a plan_places call");
                assert!(!report.planned.iter().any(|line| line.contains("py:a/test_one.py::test_one")), "{name}: {}", report.text());
                let unknown: Vec<_> = report.planned.iter().filter(|line| line.contains("py:a") && line.contains("not yet known")).collect();
                assert_eq!(unknown.len(), 1, "{name}: {}", report.text());
                assert!(unknown[0].contains("prove decides once it has listed them whether the run goes wide"), "{name}: {}", report.text());
                assert!(!report.planned.iter().any(|line| line.contains("not yet known") && ["a/test_one.py", "a/test_two.py", "a/test_three.py"].iter().any(|file| line.contains(file))), "{name}: {}", report.text());
            } else {
                assert!(placing.is_empty(), "{name}: unexpected plan_places calls {placing:?}");
            }
        });
        if result.is_err() {
            eprintln!("row {name}: FAILED");
            failed.push(name);
        } else {
            eprintln!("row {name}: passed");
        }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}

#[test]
fn item_2_a_listing_that_fails_for_good_is_recorded() {
    let mut repo = Repo::new();
    repo.broken = vec!["py:a".into()];
    repo.edit("a/src.py", "2");
    let (report, proved) = repo.prove("zut", Some("a"), false, false);
    let error = proved.err().unwrap_or_default();
    assert!(error.contains("a does not compile"), "{error} {}", report.text());
    let (plan, _) = repo.prove("zut", Some("a"), true, false);
    assert!(plan.refusal.is_none(), "{}", plan.text());
    assert_eq!(plan.findings.iter().filter(|f| {
        f.contains("zone:a zut: its tests cannot be known: the last listing of py:a failed") && f.contains("a does not compile")
    }).count(), 1, "{}", plan.text());
    assert_eq!(plan.exit, 5, "{}", plan.text());
    let (proven, _) = repo.proven("zut", Some("a"));
    assert_eq!(proven.exit, 1, "{}", proven.text());
    assert!(proven.refusal.is_none(), "{}", proven.text());
    assert_eq!(proven.findings.iter().filter(|f| f.contains("the last listing of py:a failed")).count(), 1, "{}", proven.text());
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

/// Item 5: a new declared test file of a target whose tests Ting could not place is not refused as holding no test.
#[test]
fn item_5_a_new_test_file_of_a_target_with_unplaced_tests_is_not_empty() {
    let (mut repo, test) = package();
    repo.edit("a/Tests/ShopTests/NewTests.swift", "1");
    repo.declared.push(("a/Tests/ShopTests/NewTests.swift".into(), "zut".into()));
    repo.compiled.get_mut(&test).unwrap().push("a/Tests/ShopTests/NewTests.swift".into());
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
