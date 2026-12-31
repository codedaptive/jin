// codechi:test zit
mod stand_ins;

use stand_ins::Repo;

#[test]
fn prove_reports_one_reason_for_a_changed_built_folder() {
    let mut repo = Repo::new();
    let test = "py:a/test_one.py::test_one";
    repo.listing_rows = true;
    repo.built_lists.insert(test.into(), vec!["a/data".into()]);
    for states in [&mut repo.states, &mut repo.base] {
        states.insert("a/data".into(), "1".into());
    }
    let (first, proved) = repo.prove("zut", Some("a"), false, true);
    assert!(proved.is_ok(), "{proved:?} {}", first.text());
    assert!(first.ran.iter().any(|run| run.case.id == test), "{}", first.text());

    for file in ["a/data/one.py", "a/data/two.py", "a/data/three.py"] {
        repo.edit(file, "1");
    }
    repo.edit("a/data", "2");
    let (report, proved) = repo.prove("zut", Some("a"), false, false);
    assert!(proved.is_ok(), "{proved:?} {}", report.text());
    let run = report.ran.iter().find(|run| run.case.id == test).expect("test was selected");
    let reasons: Vec<&str> = run.why.iter().map(String::as_str)
        .filter(|why| why.starts_with("it is built from the files of a/data,")).collect();
    assert_eq!(reasons, ["it is built from the files of a/data, and 3 changed files lie under it"]);
    for file in ["one.py", "two.py", "three.py"] {
        assert!(run.why.iter().all(|why| !why.contains(file)), "{:?}", run.why);
    }
}
