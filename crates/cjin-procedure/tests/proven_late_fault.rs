// codechi:test zit
mod stand_ins;

use cjin_rows::{Row, WT};
use cjin_store::{Observations, SavedRun};
use stand_ins::{id, Repo};
use std::time::Instant;

#[test]
fn proven_fault_met_after_bound_is_late() {
    let mut repo = Repo::new();
    repo.reaches.clear();
    let test = id("a/test_one.py");
    repo.outcomes.remove(&test);
    let (first, result) = repo.prove("zut", Some("a"), false, true);
    assert!(result.is_ok(), "{result:?}: {}", first.text());
    assert_eq!(first.exit, 0, "{}", first.text());
    repo.store.save_run(&SavedRun {
        test: &test, key: "held", rows: &[Row::new(WT, "a/test_one.py", &repo.states["a/test_one.py"])],
        duration_ms: 1, platform: "test", outcome: "error", output: "error", caller: "prove", group: None,
    }).unwrap();
    repo.file_of_error = Some("4:placement failed\ntool fault: git; slower path: retry".into());
    cjin_runner::bound_invocation(Instant::now());
    let (report, result) = repo.proven("zut", Some("a"));
    assert!(result.is_ok(), "{result:?}: {}", report.text());
    assert_eq!(report.exit, 5, "{}", report.text());
    assert!(report.late_faults.iter().any(|late| late.fault.reason == "git"), "{}", report.text());
    assert_eq!(report.stop_line.as_deref(), Some("the bound passed."), "{}", report.text());
    assert_eq!(report.text().lines().last(), Some("the bound passed."), "{}", report.text());
}
