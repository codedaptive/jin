//! `signal_cmd`: the command that sends one signal to one process.

use std::num::NonZeroU32;

use crate::kill_timeout::KILL_TIMEOUT;
use crate::signal::Signal;
use crate::Cmd;

/// `kill -TERM <pid>` or `kill -KILL <pid>`: one positive pid, so it reaches that process only, never a process
/// by name and never a group.
pub(crate) fn signal_cmd(pid: NonZeroU32, signal: Signal) -> Cmd {
    let name = match signal {
        Signal::Term => "-TERM",
        Signal::Kill => "-KILL",
    };
    Cmd {
        args: vec![name.into(), pid.to_string().into()],
        // Bounded because `run` waits forever without a timeout.
        timeout: Some(KILL_TIMEOUT),
        ..Cmd::new("kill")
    }
}
