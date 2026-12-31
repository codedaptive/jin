// codechi:test zit
mod stand_ins;

use cjin_ting::{NotReady, TingError};
use stand_ins::Repo;

#[test]
fn a_listing_stopped_at_the_bound_with_ting_not_ready_keeps_its_stop() {
    let mut repo = Repo::new();
    repo.edit("a/src.py", "2");
    repo.bound_at = Some("py:b".into());
    repo.placement_error = Some(TingError::NotReady(NotReady::Silent(10)));
    let (report, result) = repo.prove("zut", None, false, true);
    let error = result.err().expect("the bound must stop listing");
    assert!(cjin_runner::at_bound(&error), "{error}");
    assert!(error.contains("stopped at the bound") && error.contains("rs:a"), "{error}");
    assert!(!error.contains("Ting not ready"), "{error}");
    assert!(report.faults.iter().all(|fault| fault.reason != "ting-not-ready"), "{:?}", report.faults);
    assert!(report.ran.is_empty() && repo.runs_seen.lock().unwrap().is_empty(), "{}", report.text());
}
