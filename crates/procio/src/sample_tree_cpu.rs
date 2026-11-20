//! `sample_tree_cpu`: one sample of a run's tree CPU time from the process table.
//!
//! No sibling unit tests: it runs `ps`, which a unit test may not. Its parts (`descendants`, `CpuLedger`) have their
//! own; it is proved by the integration tests in `tests/run_logged.rs`.

use std::time::Duration;

use crate::cpu_ledger::CpuLedger;
use crate::descendants::descendants;
use crate::read_process_table::read_process_table;

/// Records `root` and its descendants as the table lists them now into `ledger`, and returns the tree's CPU time
/// so far; `None` when the table cannot be read (the ledger is then unchanged).
pub(crate) fn sample_tree_cpu(ledger: &mut CpuLedger, root: u32) -> Option<Duration> {
    let rows = read_process_table()?;
    let mut tree = descendants(&rows, root);
    tree.push(root);
    ledger.record(&rows, &tree);
    Some(ledger.total())
}
