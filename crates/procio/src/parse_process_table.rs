//! `parse_process_table`: the rows of `ps -A -o pid=,ppid=,pgid=,stat=,time=`.

use crate::parse_cpu_time::parse_cpu_time;
use crate::process_row::ProcessRow;

/// One row per line of exactly five whitespace-separated fields: pid, ppid, pgid, stat, time. A stat starting with
/// `Z` is a zombie. A line that does not read as a row is skipped: the table is a snapshot, and one odd line must
/// not hide the rest.
pub(crate) fn parse_process_table(text: &str) -> Vec<ProcessRow> {
    text.lines().filter_map(parse_row).collect()
}

fn parse_row(line: &str) -> Option<ProcessRow> {
    let fields: Vec<&str> = line.split_whitespace().collect();
    let [pid, ppid, pgid, stat, time] = fields.as_slice() else {
        return None;
    };
    Some(ProcessRow {
        pid: pid.parse().ok()?,
        ppid: ppid.parse().ok()?,
        pgid: pgid.parse().ok()?,
        zombie: stat.starts_with('Z'),
        cpu: parse_cpu_time(time)?,
    })
}
