// codechi:test rit
//! The k11 review's items the procedure carries (ruling 79, list two), against the stand-ins; each fails on the k11
//! code.
mod stand_ins;
use stand_ins::{id, ran, Repo};

/// Ruling 77 (trial 2, item 2): a Rust test module in a file of its own (`one_tests.rs`, mounted from product code)
/// that declares no level is a test file: the change reaching it is refused with the exact line to add, and it never
/// Ruling 77, the other side: tests written inside a file that also holds product code still run as its tests, with
/// Ruling 78 (trial 2, item 6): a plan whose change reaches a test file in no zone that declares no level never says
/// Ruling 78: once a runner root's listing failed, a plan and `proven` for the files it holds now refuse for that root
/// k11 review, list two (write.rs): a receipt's completeness is carried over only while every test the listing names
/// now for the node is among its tests: a new test in a file the change does not reach makes the receipt partial.
#[test]
fn a_completeness_carried_over_is_rechecked_against_the_listing() {
    let mut repo = Repo::new();
    repo.prove("zut", Some("a"), false, true).1.unwrap();
    repo.outcomes.insert("py:a/test_three.py::test_three[new]".into(), "pass".into());
    repo.edit("a/src.py", "2");
    repo.prove("zut", Some("a"), false, false).1.unwrap();
    let (again, _) = repo.proven("zut", Some("a"));
    assert!(again.receipts.iter().any(|r| r.starts_with("zone:a zut: receipt") && r.contains("(the tests it holds")),
        "a receipt missing a newly listed test stands for every test: {}", again.text());
}

/// Ruling 79: what a test's newest result was built from decides what picks it; a file an older result's wider
/// build group held (a README) picks nothing once the test has run again without it.
#[test]
fn r79_only_the_newest_result_decides_what_a_test_was_built_from() {
    let mut repo = Repo::new();
    for map in [&mut repo.states, &mut repo.base] {
        map.insert("a/README.md".into(), "1".into());
    }
    let three = id("a/test_three.py");
    repo.compiled.insert(three.clone(), vec!["a/README.md".into()]);
    repo.prove("zut", Some("a"), false, true).1.unwrap();
    repo.compiled.insert(three.clone(), vec!["a/src.py".into()]);
    repo.edit("a/src.py", "2");
    let (rerun, proved) = repo.prove("zut", Some("a"), false, false);
    proved.unwrap();
    assert!(ran(&rerun).contains(&three), "{}", rerun.text());
    repo.edit("a/README.md", "2");
    let (plan, _) = repo.prove("zut", Some("a"), true, false);
    assert!(!plan.planned.iter().any(|l| l.contains(&three)), "an older build group picked the test: {}", plan.text());
}
