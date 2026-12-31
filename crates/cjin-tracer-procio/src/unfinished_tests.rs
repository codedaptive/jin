// codechi:test zut
use super::unfinished::unfinished;
use cjin_tracer::Unfinished;
use procio::Outcome;
use std::time::{Duration, Instant};

#[test]
fn only_a_failed_wait_carries_an_unfinished_fault() {
    let met = Instant::now() + Duration::from_secs(7);
    let mut failed = Vec::new();
    for (outcome, expected) in [
        (Outcome::CouldNotFinish { reason: "wait failed".into(), met },
            Some(Unfinished { cause: "wait failed".into(), met })),
        (Outcome::NotInstalled, None),
        (Outcome::CouldNotStart { reason: "permission denied".into() }, None),
        (Outcome::Exited { code: 1 }, None),
        (Outcome::Told, None),
        (Outcome::OverLimit, None),
        (Outcome::Hung, None),
    ] {
        let label = format!("{outcome:?}");
        let result = std::thread::spawn(move || assert_eq!(unfinished(&outcome), expected, "{outcome:?}")).join();
        if result.is_err() { failed.push(label); }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}
