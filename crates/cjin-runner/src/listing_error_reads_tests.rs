// codechi:test zut
use super::{ListingError, Row};

#[test]
fn only_failed_carries_reads() {
    let rows = vec![Row::new("wt", "a/Cargo.toml", "manifest"), Row::new("wt", "a/src/lib.rs", "source")];
    for (error, expected) in [
        (ListingError::Failed { message: "Cargo build failed".into(), reads: rows.clone() }, rows),
        (ListingError::Fatal("Cargo build failed ...".into()), vec![]),
        (ListingError::Pending { message: "Swift build failed".into(), tracer_fault: false, tests: vec![] }, vec![]),
    ] {
        assert_eq!(error.reads(), expected, "{error:?}");
    }
}
