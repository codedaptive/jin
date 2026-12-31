// codechi:test zit
mod stand_ins;
use cjin_store::Observations;
use cjin_ting::{NotReady, TingError::NotReady as NotReadyError};
use stand_ins::{id, ran, Question::Fresh, Repo};

#[test]
fn a_bounded_full_run_without_ting_launches_changed_test_files_first() {
    let mut failures = Vec::new();
    for (row, edits, expected) in [
        ("A cross-zone", &["a/src.py", "b/test_b.py"][..], id("b/test_b.py")),
        ("B in-zone", &["a/test_three.py"][..], id("a/test_three.py")),
    ] {
        let mut repo = Repo::new();
        for file in edits {
            repo.edit(file, "2");
        }
        repo.ting_fails = Some((Fresh, NotReadyError(NotReady::Missing)));
        repo.budget = Some(1);
        let (report, result) = repo.prove("zut", None, false, true);
        if result.is_err() || ran(&report) != [expected.clone()] {
            failures.push(format!("{row}: expected only {expected} to run, ran {:?}; {result:?} {}", ran(&report), report.text()));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn a_bounded_full_run_without_ting_launches_the_changed_test_first_and_replaces_its_failure() {
    let mut repo = Repo::new();
    let test = id("a/test_three.py");
    repo.edit("a/test_three.py", "2");
    repo.ting_fails = Some((Fresh, NotReadyError(NotReady::Missing)));
    repo.outcomes.insert(test.clone(), "fail".into());
    let (first, result) = repo.prove("zut", None, false, true);
    result.unwrap();
    let failed = first.ran.iter().find(|run| run.case.id == test).unwrap();
    assert_eq!(failed.outcome, "fail", "{}", first.text());
    assert!(!failed.result_id.is_empty(), "{}", first.text());
    let old_id = failed.result_id.clone();

    repo.outcomes.insert(test.clone(), "pass".into());
    repo.budget = Some(1);
    let (full, result) = repo.prove("zut", None, false, true);
    result.unwrap();
    assert!(full.size.as_deref().unwrap().contains("full run: asked"));
    assert_eq!(ran(&full), ["py:a/test_three.py::test_three"], "{}", full.text());
    assert_eq!(full.ran[0].outcome, "pass", "{}", full.text());
    assert!(!full.ran[0].result_id.is_empty(), "{}", full.text());
    let after = repo.store.observations_of(std::slice::from_ref(&test)).unwrap();
    assert!(!after.values().flatten().any(|observation| observation.id == old_id), "{}", full.text());
    assert!(after.values().flatten().any(|observation| observation.id == full.ran[0].result_id && observation.outcome == "pass"), "{}", full.text());
}
