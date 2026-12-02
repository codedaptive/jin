use crate::trace::linux::wait_event::WaitEvent;
use crate::trace::linux::wait_event_of::wait_event_of;

#[test]
fn wait_event_of_decodes_each_kind_of_status() {
    // Statuses written out by hand from the encoding: exit = code << 8; killed = signal (| 0x80 with a core);
    // stopped = (event << 16) | (signal << 8) | 0x7f; continued = 0xffff.
    let cases = [
        ("exit 0", 0x0000, WaitEvent::Exited { code: 0 }),
        ("exit 1", 0x0100, WaitEvent::Exited { code: 1 }),
        ("exit 255", 0xff00, WaitEvent::Exited { code: 255 }),
        ("killed by SIGKILL", 0x0009, WaitEvent::Killed { signal: 9 }),
        ("killed by SIGSEGV with a core", 0x008b, WaitEvent::Killed { signal: 11 }),
        ("syscall stop", 0x857f, WaitEvent::SyscallStop),
        ("exec event", 0x4057f, WaitEvent::EventStop { event: 4 }),
        ("fork event", 0x1057f, WaitEvent::EventStop { event: 1 }),
        ("clone event", 0x3057f, WaitEvent::EventStop { event: 3 }),
        ("plain SIGTRAP", 0x057f, WaitEvent::SignalStop { signal: 5 }),
        ("SIGSTOP", 0x137f, WaitEvent::SignalStop { signal: 19 }),
        ("SIGTERM", 0x0f7f, WaitEvent::SignalStop { signal: 15 }),
        ("continued", 0xffff, WaitEvent::Other),
    ];
    for (name, status, expected) in cases {
        assert_eq!(wait_event_of(status), expected, "{name}");
    }
}
