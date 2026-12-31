// codechi:test zut
use crate::Latch;
use cjin_runner::{Allowance, ChecksPassed, Permit, Unbounded};
use cjin_store::ReadOnlyRefusal;
use std::time::Instant;

#[test]
fn first_mark_fixes_the_latch_moment() {
    let refusal = ReadOnlyRefusal::new("save_runs").to_string();
    for errors in [["unavailable", refusal.as_str()], [refusal.as_str(), "unavailable"]] {
        let latch = Latch::default();
        let permit = Allowance::new(&Unbounded, &ChecksPassed);
        assert_eq!(permit.shut_at(), None);
        let before = Instant::now();
        super::mark(&latch, &permit, "save_runs", errors[0].into());
        let after = Instant::now();
        let first = permit.shut_at().unwrap();
        assert!((before..=after).contains(&first));
        super::mark(&latch, &permit, "save_runs", errors[1].into());
        assert_eq!(permit.shut_at(), Some(first));
    }
}

#[test]
fn mark() {
    let refusal = ReadOnlyRefusal::new("save_runs").to_string();
    let mut failed = Vec::new();
    for (label, errors, expected) in [
        ("plain error", vec!["store unavailable"],
            (Some("store unusable for this call: save_runs: store unavailable"), None)),
        ("tagged error", vec!["store unusable for this call: budget exceeded"],
            (Some("store unusable for this call: budget exceeded"), None)),
        ("read-only refusal", vec![refusal.as_str()],
            (None, Some("store opened read-only, write refused: save_runs"))),
        ("refusal after latch", vec!["first error", refusal.as_str()],
            (Some("store unusable for this call: save_runs: first error"), Some("store opened read-only, write refused: save_runs"))),
    ] {
        let latch = Latch::default();
        let permit = Allowance::new(&Unbounded, &ChecksPassed);
        for error in errors {
            super::mark(&latch, &permit, "save_runs", error.into());
        }
        let actual = (latch.unusable.get().map(String::as_str), latch.refused.get().map(String::as_str));
        if actual != expected {
            failed.push(format!("{label}: expected {expected:?}, got {actual:?}"));
        }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}
