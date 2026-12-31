// codechi:test zut
use crate::{ReadOnlyRefusal, Unusable};

#[test]
fn of() {
    let refusal = "store opened read-only, write refused: save_runs";
    let mut failures = Vec::new();
    for (case, actual, expected) in [
        ("display", Some(ReadOnlyRefusal::new("save_runs").to_string()), Some(refusal)),
        ("prefixed", ReadOnlyRefusal::of("database error: store opened read-only, write refused: save_runs")
            .map(|error| error.call), Some("save_runs")),
        ("unusable", ReadOnlyRefusal::of("store unusable for this call: x").map(|error| error.call), None),
        ("plain text", ReadOnlyRefusal::of("database error").map(|error| error.call), None),
        ("not unusable", Unusable::of(refusal).map(|error| error.reason), None),
    ] {
        if actual.as_deref() != expected {
            failures.push(format!("{case}: expected {expected:?}, got {actual:?}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
