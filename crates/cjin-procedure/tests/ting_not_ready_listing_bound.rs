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
    let error = result.as_ref().err().map_or("", |fault| fault.message());
    let text = format!("{}\n{error}", report.text());
    assert_eq!(report.exit, 5, "{result:?}\n{text}");
    assert!(text.lines().any(|line| line.contains("bound") && line.contains("rs:a")), "{text}");
    assert!(!text.contains("Ting not ready") && !text.contains("no-progress"), "{text}");
    assert!(report.faults.iter().all(|fault| fault.reason != "ting-not-ready" && fault.reason != "no-progress"), "{:?}", report.faults);
    assert!(report.ran.is_empty() && repo.peak.load(std::sync::atomic::Ordering::Relaxed) == 0, "{text}");
}
