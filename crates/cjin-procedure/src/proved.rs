//! What a proof leaves for its caller beside the report.
use cjin_store::Faults;

#[derive(Debug, Default)]
pub struct Proved {
    pub faults: Faults,
    pub launched: usize,
    pub stopped: usize,
}
