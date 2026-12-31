// codechi:test zit
mod stand_ins;

use stand_ins::Repo;
use std::sync::atomic::{AtomicU64, Ordering};

#[test]
fn told_line_at_late_store_counts_ended_runs() {
    let mut repo = Repo::new();
    repo.edit("a/src.py", "2");
    repo.unusable_at = Some(("receipt_for", "disk I/O error".into()));
    repo.reads_window.stop_on_failure = true;
    repo.reads_window.ends_on_failure.push("in-flight Ting sync");
    let (report, result) = repo.prove_picked_on_clock(&AtomicU64::new(0));
    let text = report.text();
    assert!(repo.reads_window.failure_seen.load(Ordering::SeqCst), "{result:?}: {text}");
    assert!(report.late_faults.iter().any(|late| late.fault.reason == "store-not-ready"), "{result:?}: {text}");
    assert!(text.contains("Jin was told to stop; it ended 1 run and launched nothing more."), "{result:?}: {text}");
}
