//! `parse_proc_stat`: one process's row from its `/proc/<pid>/stat` line.

use std::time::Duration;

use crate::process_row::ProcessRow;

/// The length of one CPU tick in `/proc/<pid>/stat`, in milliseconds. The kernel reports times there at USER_HZ,
/// its fixed user-facing tick rate of 100 per second on x86 and arm (alpha differs, and is not a Tensile target),
/// so no sysconf call or libc dependency is needed to read them.
const TICK_MS: u64 = 10;

/// Reads `pid (comm) state ppid pgrp ...`, with the CPU time as utime plus stime (fields 14 and 15). `comm` may hold
/// spaces and parentheses, so it ends at the last `)`. State `Z` (zombie) or `X` (dead) has ended, so it counts as
/// a zombie here. A line that does not read is `None`.
pub(crate) fn parse_proc_stat(text: &str) -> Option<ProcessRow> {
    let (pid, rest) = text.split_once(" (")?;
    let (_comm, fields) = rest.rsplit_once(')')?;
    let fields: Vec<&str> = fields.split_whitespace().collect();
    // Fields after comm, from 0: state, ppid, pgrp, session, tty_nr, tpgid, flags, minflt, cminflt, majflt,
    // cmajflt, utime, stime.
    let [state, ppid, pgid, _, _, _, _, _, _, _, _, utime, stime, ..] = fields.as_slice() else {
        return None;
    };
    let ticks = utime.parse::<u64>().ok()?.checked_add(stime.parse().ok()?)?;
    Some(ProcessRow {
        pid: pid.parse().ok()?,
        ppid: ppid.parse().ok()?,
        pgid: pgid.parse().ok()?,
        zombie: matches!(*state, "Z" | "X"),
        cpu: Duration::from_millis(ticks.checked_mul(TICK_MS)?),
    })
}
