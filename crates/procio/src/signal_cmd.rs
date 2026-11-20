//! `signal_cmd`: the command that sends one signal to one process.

use std::num::NonZeroU32;
use std::time::Duration;

use crate::signal::Signal;
use crate::Cmd;

/// `kill` gets no input and ends at once; the limit is there because Temperare's `run` waits forever without one,
/// and 10 s is far longer than it needs.
const KILL_TIMEOUT: Duration = Duration::from_secs(10);

/// `kill -TERM <pid>` or `kill -KILL <pid>`: one positive pid, so it reaches that process only, never a process
/// by name and never a group.
pub(crate) fn signal_cmd(pid: NonZeroU32, signal: Signal) -> Cmd {
    let name = match signal {
        Signal::Term => "-TERM",
        Signal::Kill => "-KILL",
    };
    Cmd {
        args: vec![name.into(), pid.to_string().into()],
        timeout: Some(KILL_TIMEOUT),
        ..Cmd::new("kill")
    }
}
