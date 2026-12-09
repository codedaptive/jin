//! `kill_wait_line`: the line that says which processes a stop is still waiting on after SIGKILL.

/// How many ids the line names; the rest are counted. A run with many threads has a tracee for each, and naming
/// them all would print a very long line.
const NAMED: usize = 5;

/// One line, no newline: `ccjin: waiting for processes 11, 12, 13 to end after kill`, or `process 4242` for one.
/// The ids are listed ascending, whatever order `pids` has; past the first five, the line ends `and <n> more`
/// before `to end after kill`.
pub(crate) fn kill_wait_line(pids: &[i32]) -> String {
    let mut sorted = pids.to_vec();
    sorted.sort_unstable();
    let named: Vec<String> = sorted.iter().take(NAMED).map(i32::to_string).collect();
    let noun = if sorted.len() == 1 { "process" } else { "processes" };
    let more = match sorted.len().saturating_sub(NAMED) {
        0 => String::new(),
        rest => format!(" and {rest} more"),
    };
    format!("ccjin: waiting for {noun} {}{more} to end after kill", named.join(", "))
}
