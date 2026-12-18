// codechi:test rit
//! The k11 review's items the procedure carries (ruling 79, list two), against the stand-ins; each fails on the k11
//! code.
mod stand_ins;
use stand_ins::{id, ran, Repo};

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
