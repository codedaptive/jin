//! `read_process_table`: the process table as it is now.
//!
//! No sibling unit tests: it runs `ps`, which a unit test may not. Its parts (`ps_cmd`, `parse_process_table`) have
//! their own; it is proved by the integration tests in `tests/run_logged.rs`.

use crate::parse_process_table::parse_process_table;
use crate::process_row::ProcessRow;
use crate::ps_cmd::ps_cmd;
use crate::run;

/// Every process `ps` lists, or `None` when `ps` could not run or did not exit 0: the table is then unreadable,
/// and the hang watch never calls a run hung on it.
pub(crate) fn read_process_table() -> Option<Vec<ProcessRow>> {
    let output = run(&ps_cmd()).ok().filter(|output| output.code == Some(0))?;
    Some(parse_process_table(&String::from_utf8_lossy(&output.stdout)))
}
