// codechi:test zut
use super::ListingError::{Failed, Fatal, Pending};
use crate::told_to_stop;

#[test]
fn only_a_requested_stop_counts() {
    let rows = [
        (Fatal(told_to_stop("x")), true),
        (Pending { message: told_to_stop("x"), tracer_fault: false, tests: Vec::new() }, true),
        (Fatal("x was stopped at the bound --within gave this invocation, with every process it started. Give a larger --within, or none.".into()), false),
        (Fatal("4:x was stopped at the 5 s deadline, with every process it started.\ntool fault: listing-timeout; slower path: [limits] build = \"1m\" in jin.toml".into()), false),
        (Fatal("build failed".into()), false),
        (Failed { message: told_to_stop("x"), reads: Vec::new() }, true),
        (Failed { message: "Cargo build failed: error[E0308]: mismatched types".into(), reads: Vec::new() }, false),
    ];
    for (error, expected) in rows {
        assert_eq!(error.stopped(), expected, "{error:?}");
    }
}
