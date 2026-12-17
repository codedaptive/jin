// codechi:test rit
//! Ruling 93 against the stand-ins: the calls of one bounded proof count one set of tests, a test ruling 39 leaves
//! alone on a later call being answered, not dropped (Dan trial 1: 164 tests, then 109).
mod stand_ins;
use stand_ins::{id, ran, Repo};

/// As on Dan: the first call runs a test the change reaches for sure and one it reaches only through uncertain edges,
/// and the bound leaves another uncertain one. On the second call ruling 39 leaves the first uncertain one alone (an
/// earlier run saw it read files and pass): it is answered, so both calls count the same three tests, in the size
/// line and in the summary.
#[test]
fn r93_a_bounded_proofs_calls_count_one_set_and_a_test_left_alone_later_is_answered() {
    let mut repo = Repo::new();
    repo.zones = vec![("c".into(), vec!["c".into()])];
    repo.listing_rows = true;
    repo.roots.push("c/tests".into());
    let tests = ["c/tests/test_c.py", "c/tests/test_d.py", "c/tests/test_e.py"];
    for map in [&mut repo.states, &mut repo.base] {
        map.insert("c/lib.py".into(), "1".into());
        map.extend(tests.map(|file| (file.to_string(), "1".to_string())));
    }
    for file in tests {
        repo.declared.push((file.into(), "zut".into()));
        repo.outcomes.insert(id(file), "pass".into());
    }
    repo.reads.insert(id("c/tests/test_c.py"), vec!["c/data.txt".into()]);
    repo.reaches.insert("c/lib.py".into(), tests.map(String::from).to_vec());
    repo.uncertain = vec!["c/tests/test_c.py".into(), "c/tests/test_e.py".into()];
    repo.budget = Some(2);
    repo.edit("c/lib.py", "2");
    let (first, _) = repo.prove("zut", Some("c"), false, false);
    assert_eq!(ran(&first), [id("c/tests/test_d.py"), id("c/tests/test_c.py")], "{}", first.text());
    assert_eq!(first.exit, 5, "{}", first.text());
    let (second, _) = repo.prove("zut", Some("c"), false, false);
    assert_eq!(ran(&second), [id("c/tests/test_e.py")], "{}", second.text());
    assert!(second.findings.iter().any(|f| f.contains("left alone")), "ruling 39 did not leave the test alone: {}", second.text());
    assert!(second.answered.iter().any(|(case, a)| case.id == id("c/tests/test_c.py") && a.outcome == "pass"),
        "the test left alone was dropped, not answered: {}", second.text());
    assert_eq!((first.inventory, second.inventory), (3, 3), "the total changed between calls: {}\n{}", first.text(), second.text());
    let (one, two) = (first.size.clone().unwrap_or_default(), second.size.clone().unwrap_or_default());
    assert!(one.starts_with("size: this proof runs 3 tests"), "{one}");
    assert!(two.starts_with("size: this proof counts 3 tests: 2 answered") && two.contains("1 test to run"), "{two}");
}
