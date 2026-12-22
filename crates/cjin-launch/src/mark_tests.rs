// codechi:test zut
use crate::Latch;
use cjin_store::ReadOnlyRefusal;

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
        for error in errors {
            super::mark(&latch, "save_runs", error.into());
        }
        let actual = (latch.unusable.get().map(String::as_str), latch.refused.get().map(String::as_str));
        if actual != expected {
            failed.push(format!("{label}: expected {expected:?}, got {actual:?}"));
        } else {
            eprintln!("{label}: passed");
        }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}
