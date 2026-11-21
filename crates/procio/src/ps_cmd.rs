//! `ps_cmd`: the command that reads the process table.

use std::time::Duration;

use crate::Cmd;

/// `ps` reads the table and ends at once; the limit is there because Temperare's `run` waits forever without one,
/// and 10 s is far longer than it needs.
const PS_TIMEOUT: Duration = Duration::from_secs(10);

/// `ps -A -o pid=,ppid=,pgid=,stat=,time=`: every process, five columns, no header (what `parse_process_table`
/// reads).
pub(crate) fn ps_cmd() -> Cmd {
    Cmd {
        args: vec!["-A".into(), "-o".into(), "pid=,ppid=,pgid=,stat=,time=".into()],
        timeout: Some(PS_TIMEOUT),
        ..Cmd::new("ps")
    }
}
