// codechi:test zit
mod stand_ins;

use stand_ins::Repo;
use std::sync::atomic::AtomicU64;
use std::time::{Duration, Instant};

#[test]
fn prove_sets_one_uncapped_ting_wait_end() {
    let mut repo = Repo::new();
    repo.edit("a/src.py", "2");
    let before = Instant::now();
    let (report, result) = repo.prove_on_clock(&AtomicU64::new(13));
    let after = Instant::now();
    assert!(result.is_ok(), "{result:?}: {}", report.text());
    let awaited = repo.awaited.lock().unwrap();
    assert_eq!(awaited.len(), 1);
    assert!(before + Duration::from_secs(287) <= awaited[0]);
    assert!(awaited[0] <= after + Duration::from_secs(287));
    assert_eq!(cjin_runner::ting_wait_end(None), awaited[0]);
    assert_eq!(cjin_runner::ting_wait_end(Some(Instant::now())), awaited[0]);
}
