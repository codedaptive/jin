//! What a proof leaves for its caller beside the report.
use cjin_store::Faults;

/// The trace faults of the tests that were tried (for repeated-fault findings), and whether the tracer itself failed.
#[derive(Debug, Default)]
pub struct Proved {
    pub faults: Faults,
    pub tracer_fault: bool,
}
