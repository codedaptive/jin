//! `alive_line`: the short line that says a run is still going.

use std::time::Duration;

/// One line, no newline: `ccjin: cargo still running, 2m05s, 12345 bytes of output`. Elapsed reads `<m>m<ss>s`,
/// and `<h>h<mm>m<ss>s` from an hour on. `output_len` is the run's output in bytes: the log's, plus the stderr
/// log's when the run has one.
pub(crate) fn alive_line(program: &str, elapsed: Duration, output_len: u64) -> String {
    let secs = elapsed.as_secs();
    let (hours, minutes, seconds) = (secs / 3600, secs / 60 % 60, secs % 60);
    let clock = if hours > 0 {
        format!("{hours}h{minutes:02}m{seconds:02}s")
    } else {
        format!("{minutes}m{seconds:02}s")
    };
    format!("ccjin: {program} still running, {clock}, {output_len} bytes of output")
}
