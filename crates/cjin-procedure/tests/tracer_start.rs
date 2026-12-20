// codechi:test zit
mod stand_ins;
use stand_ins::{id, ran, Repo};

#[test]
fn tracer_scratch_home_failure_is_an_error_run() {
    let mut repo = Repo::new();
    let test = id("a/test_one.py");
    repo.edit("a/src.py", "2");
    repo.outcomes.insert(test.clone(), "error".into());
    repo.reasons.insert(test.clone(), "python3 could not start: could not make the scratch home: Not a directory (os error 20)".into());
    let (report, proved) = repo.prove("zut", Some("a"), false, false);
    assert!(proved.is_ok(), "{proved:?}: {}", report.text());
    assert_eq!(ran(&report), [test], "{}", report.text());
    assert_eq!(report.ran[0].outcome, "error", "{}", report.text());
    assert_eq!(report.exit, 1, "{}", report.text());
    assert_eq!(report.refusal, None, "{}", report.text());
    assert!(report.faults.is_empty(), "{}", report.text());
}
