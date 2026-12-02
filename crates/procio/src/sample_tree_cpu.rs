//! `sample_tree_cpu`: one sample of a run's tree CPU time from one read of the process table.

use std::time::Duration;

use crate::cpu_ledger::CpuLedger;
use crate::process_row::ProcessRow;
use crate::tree_of::tree_of;

/// Records `root` and its tree in `rows` (every member of its process group and every process under either, as
/// `tree_of` finds them) into `ledger`, and returns the tree's CPU time so far.
pub(crate) fn sample_tree_cpu(ledger: &mut CpuLedger, rows: &[ProcessRow], root: u32) -> Duration {
    let mut tree = tree_of(rows, root);
    tree.push(root);
    ledger.record(rows, &tree);
    ledger.total()
}
