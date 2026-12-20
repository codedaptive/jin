// codechi:test zit
mod stand_ins;
use cjin_ting::{NotReady, TingError::NotReady as NotReadyError};
use stand_ins::{id, ran, Question::Fresh, Repo};

#[test]
fn a_bounded_wide_run_launches_changed_test_files_first() {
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
        let (report, result) = repo.prove("zut", None, false, false);
        if result.is_err() || report.wide.is_none() || ran(&report) != [expected.clone()] {
            failures.push(format!("{row}: expected only {expected} to run, ran {:?}; {result:?} {}", ran(&report), report.text()));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
