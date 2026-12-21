// codechi:test zit
mod stand_ins;

use cjin_rows::{Row, WT};
use cjin_store::Inventories;
use stand_ins::{id, Repo};

#[test]
fn stopped_listing_after_build_failure_counts_pending() {
    let mut repo = Repo::new();
    let test = id("a/test_one.py");
    repo.store.save_inventory("py:a", "prior", &[Row::new(WT, "a/src.py", "old")], &[test.clone()], &[]).unwrap();
    repo.failing.push("py:a".into());
    repo.broken.push("1:py:b".into());
    repo.stopping.push("rs:a".into());
    let (report, result) = repo.prove("zut", None, false, true);
    assert!(matches!(result, Err(ref error) if error.starts_with("1:")), "{result:?}: {}", report.text());
    assert_eq!(report.pending.len(), 1, "{}", report.text());
    assert_eq!(report.pending[0].0.id, test);
    assert_eq!(report.remaining, 1, "{}", report.text());
    assert_eq!(report.remaining, report.pending.len());
    assert_eq!(report.inventory, 1, "{}", report.text());
    assert_eq!(report.inventory, report.answered.len() + report.held + report.ran.len() + report.remaining);
    assert!(report.text().contains("how many tests there are is not yet known"), "{}", report.text());
}

#[test]
fn unkept_run_counts_in_rows_with_pending() {
    let mut repo = Repo::new();
    repo.cargo_roots.clear();
    repo.unusable = Some("unusable store".into());
    repo.budget = Some(1);
    let (report, result) = repo.prove("zut", Some("a"), false, true);
    let error = result.expect_err("an unsaved full proof cannot succeed");
    assert!(error.lines().next().is_some_and(|line| line.starts_with("4:store not ready, results not kept: unusable store")), "{error}: {}", report.text());
    assert_eq!(report.answered.len(), 0, "{}", report.text());
    assert_eq!(report.ran.len(), 1, "{}", report.text());
    assert!(report.ran[0].result_id.is_empty());
    assert_eq!(report.ran[0].outcome, "pass");
    assert_eq!(report.pending.len(), 1, "{}", report.text());
    assert_eq!(report.remaining, 1, "{}", report.text());
    assert_eq!(report.remaining, report.pending.len());
    assert_eq!(report.answered.len() + report.ran.len() + report.remaining, 2);
}
