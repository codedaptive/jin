// codechi:test zit
mod stand_ins;

use cjin_rows::{Row, WT};
use cjin_store::{Observations, Receipts, SavedRun};
use stand_ins::{id, Repo};

#[test]
fn placement_cut_names_each_unreadable_result_once() {
    if std::env::var_os("CJIN_PLACEMENT_UNREAD_CHILD").is_none() {
        let output = std::process::Command::new(std::env::current_exe().unwrap())
            .args(["--exact", "placement_cut_names_each_unreadable_result_once", "--nocapture"])
            .env("CJIN_PLACEMENT_UNREAD_CHILD", "1")
            .output().unwrap();
        let stdout = String::from_utf8_lossy(&output.stdout);
        assert!(output.status.success() && stdout.contains("test result: ok. 1 passed"),
            "{stdout}\n{}", String::from_utf8_lossy(&output.stderr));
        return;
    }

    let mut repo = Repo::new();
    let test = id("a/test_one.py");
    repo.reaches.clear();
    let left = repo.outcomes.remove_entry(&test);
    let (first, proved) = repo.prove("zut", Some("a"), false, true);
    assert!(proved.is_ok(), "{proved:?}; {}", first.text());
    let receipt = repo.store.latest_receipt("zone:a", "zut").unwrap();
    assert!(receipt.as_ref().is_some_and(|receipt| !receipt.tests.iter().any(|held| held.test == test)), "{}", first.text());
    repo.outcomes.extend(left);
    let rows = [Row::new(WT, "a/test_one.py", &repo.states["a/test_one.py"])];
    let older = repo.store.save_run(&SavedRun {
        test: &test, key: "older", rows: &rows, duration_ms: Some(1), platform: "test", outcome: "pass", output: "",
        caller: "prove", reason: None, group: None,
    }, &[]).unwrap();
    repo.store.save_run(&SavedRun {
        test: &test, key: "held", rows: &rows, duration_ms: Some(1), platform: "test", outcome: "pass", output: "",
        caller: "prove", reason: None, group: None,
    }, &[]).unwrap();
    repo.damaged = vec![(older, "unknown outcome".into())];
    repo.cargo_roots.clear();
    repo.outcomes.retain(|id, _| id == &test || id == "py:a/test_three.py::test_three");
    repo.edit("a/src.py", "2");
    repo.edit("a/test_one.py", "2");
    repo.edit("a/test_three.py", "2");
    repo.placement_error = Some(stand_ins::ting_cut());
    repo.bound_at_placement = true;
    let (report, _, result) = repo.prove_carried("zut", Some("a"), false, false);
    assert!(report.pending.iter().any(|(case, _)| case.id == test), "{result:?}; {}", report.text());
    assert!(report.pending.iter().any(|(case, _)| case.id == "py:a/test_three.py::test_three"), "{result:?}; {}", report.text());
    assert!(report.ran.is_empty(), "{}", report.text());
    assert_eq!(report.findings.iter().filter(|line| line.as_str() ==
        "py:a/test_one.py::test_one: result Jin cannot read (unknown outcome)").count(), 1, "{result:?}; {}", report.text());
}
