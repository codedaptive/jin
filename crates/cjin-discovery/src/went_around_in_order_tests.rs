// codechi:test zut
use crate::{went_around_in_order, Refused};
use cjin_runner::MetFault;
use std::time::{Duration, Instant};

#[test]
fn went_around_in_order_alone() {
    let t0 = Instant::now();
    let at = |s| t0 + Duration::from_secs(s);
    let fault = |cause: &str, s| MetFault::new("cargo", "test", cause, "spawn", at(s));
    for (label, around, met, expected) in [
        ("none", vec![], vec![fault("met", 0)], vec![]),
        ("by moment", vec![fault("late", 3), fault("early", 1)], vec![], vec!["cargo: test: early", "cargo: test: late"]),
        ("repeat dropped", vec![fault("early", 1), fault("early", 2)], vec![], vec!["cargo: test: early"]),
        ("met faults not merged", vec![fault("around", 2)], vec![fault("around", 1), fault("met", 0)], vec!["cargo: test: around"]),
    ] {
        let refused = Refused { went_around: around, met_faults: met, ..Refused::default() };
        let causes: Vec<&str> = went_around_in_order(&refused).iter().map(|m| m.cause.as_str()).collect();
        assert_eq!(causes, expected, "{label}");
    }
    let refused = Refused { went_around: vec![fault("early", 1), fault("early", 2)], ..Refused::default() };
    assert_eq!(went_around_in_order(&refused)[0].met, at(1), "repeat keeps the first met");
}
