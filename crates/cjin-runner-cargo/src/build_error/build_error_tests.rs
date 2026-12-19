use super::BuildError;
use cjin_runner::{ListingError, RunError};

#[test]
fn only_a_changed_build_input_leaves_a_run_pending() {
    for (error, run, listing) in [
        (
            BuildError::Changed("input changed".into()),
            RunError::Pending {
                message: "input changed".into(), fault: None, tracer_fault: false,
                tree_changed: true, retry_on_change: None, reads: Vec::new(),
            },
            "input changed",
        ),
        (BuildError::Failed("build failed".into()), RunError::Fatal("build failed".into()), "build failed"),
    ] {
        assert_eq!(RunError::from(error.clone()), run, "{error:?}");
        assert!(matches!(ListingError::from(error.clone()), ListingError::Fatal(m) if m == listing), "{error:?}");
    }
}
