//! `CpuLedger`: the CPU time a process tree has used, across samples of the process table.

use std::collections::HashMap;
use std::time::Duration;

/// Per pid, the CPU time last read for the process that holds it, plus a bank of readings from processes that ended
/// while their pid was reused. A process that ended keeps its last reading, so the tree's total never drops.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct CpuLedger {
    /// The latest reading per pid.
    pub(super) held: HashMap<u32, Duration>,
    /// The last readings of earlier processes whose pid a new process took.
    pub(super) banked: Duration,
}
