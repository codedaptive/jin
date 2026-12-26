// codechi:test zut
use crate::call_store::fixture::with_reads;
use cjin_runner::MetFault;
use std::time::{Duration, Instant};

#[test]
fn only_the_owners_earliest_fault_moves_to_the_root() {
    let start = Instant::now();
    for (name, recorded, passed, left) in [
        ("the owner has one", vec![("a", "own", 2), ("b", "other", 1)], true,
            [vec!["t: t: own"], vec![], vec!["t: t: other"]]),
        ("the owner has two", vec![("a", "late", 3), ("a", "early", 2), ("b", "other", 1)], true,
            [vec!["t: t: early"], vec!["t: t: late"], vec!["t: t: other"]]),
        ("the owner has none", vec![("b", "other", 1)], false,
            [vec![], vec![], vec!["t: t: other"]]),
    ] {
        with_reads(Ok(None), |runner| {
            for (key, cause, seconds) in recorded {
                let met = start + Duration::from_secs(seconds);
                runner.bound_faults.record(key, MetFault::new("t", "t", cause, "tool-failed", met));
            }
            assert_eq!(runner.pass_fault("a", "r"), passed, "{name}");
            let causes = ["r", "a", "b"].map(|key| {
                std::iter::from_fn(|| runner.bound_faults.take(key)).map(|fault| fault.cause).collect::<Vec<_>>()
            });
            assert_eq!(causes, left, "{name}");
        });
    }
}
