//! `RootState::of`: a run's own process's state from its row in the process table.

use crate::process_row::ProcessRow;
use crate::root_state::RootState;

impl RootState {
    /// `root`'s state in `rows`: a non-zombie row is `Running`, a zombie row is `Ended`, no row is `Missing`.
    pub(crate) fn of(rows: &[ProcessRow], root: u32) -> RootState {
        match rows.iter().find(|row| row.pid == root) {
            Some(row) if row.zombie => RootState::Ended,
            Some(_) => RootState::Running,
            None => RootState::Missing,
        }
    }
}
