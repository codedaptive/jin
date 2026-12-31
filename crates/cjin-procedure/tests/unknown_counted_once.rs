// codechi:test zit
mod stand_ins;

use cjin_rows::Reason;
use cjin_runner::RunError;
use stand_ins::{id, Repo};

#[test]
fn unknown_output_does_not_count_as_another_unknown_test() {
    let mut repo = Repo::new();
    let test = id("a/test_one.py");
    repo.edit("a/src.py", "2");
    repo.errors.insert(test.clone(), RunError::no_result(&test, Reason::Unclear, "unknown test py:other\n"));

    let (report, proved) = repo.prove("zit", Some("a"), false, false);
    assert!(proved.is_ok(), "{proved:?}; {}", report.text());
    assert_eq!(report.exit, 1, "{}", report.text());
    assert!(report.ran.iter().any(|run| run.case.id == test && run.outcome == "error"), "{}", report.text());
    let blocked = report.not_run.iter().find(|line| line.starts_with("zone:a zit: not run;")).unwrap();
    assert_eq!(blocked, "zone:a zit: not run; zut did not hold in zone:a (1 did not pass).");
    assert!(report.not_run.iter().all(|line| !line.contains("got no result from the runner")), "{}", report.text());
}
