//! What a proof leaves for its caller beside the report.
use cjin_store::Faults;

/// The trace faults of the tests that were tried (for repeated-fault findings), whether the tracer itself failed, and
/// how many test file runs were started.
#[derive(Debug, Default)]
pub struct Proved {
    pub faults: Faults,
    pub tracer_fault: bool,
    pub launched: usize,
    /// How many tests the invocation's bound stopped before they ended (ruling 88).
    pub stopped: usize,
}
