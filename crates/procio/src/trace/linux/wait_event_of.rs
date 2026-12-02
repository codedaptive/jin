//! `wait_event_of`: decode a `waitpid` status the way the kernel encodes it.

use crate::trace::linux::wait_event::WaitEvent;

/// The signal number of a syscall stop under `PTRACE_O_TRACESYSGOOD`: SIGTRAP (5) with bit 0x80 set, so it cannot
/// be taken for a real SIGTRAP.
const SYSCALL_TRAP: i32 = 0x85;
/// SIGTRAP: the signal a ptrace event stop reports, its event number in the status's third byte.
const SIGTRAP: i32 = 5;

/// Reads `status` as the kernel writes it (glibc's `W*` macros): low 7 bits 0 is an exit, its code in the second
/// byte; low byte 0x7f is a stop, the signal in the second byte and a ptrace event in the third; 0xffff is a
/// continued process; anything else is a death by the signal in the low 7 bits (bit 0x80 says a core was dumped).
pub(crate) fn wait_event_of(status: i32) -> WaitEvent {
    if status & 0x7f == 0 {
        return WaitEvent::Exited { code: (status >> 8) & 0xff };
    }
    if status & 0xff == 0x7f {
        let signal = (status >> 8) & 0xff;
        let event = (status >> 16) & 0xff;
        return match signal {
            SYSCALL_TRAP => WaitEvent::SyscallStop,
            SIGTRAP if event != 0 => WaitEvent::EventStop { event },
            _ => WaitEvent::SignalStop { signal },
        };
    }
    if status & 0x7f != 0x7f {
        return WaitEvent::Killed { signal: status & 0x7f };
    }
    WaitEvent::Other
}
