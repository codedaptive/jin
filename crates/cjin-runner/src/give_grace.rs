use crate::Family;
use std::process::Child;
use std::time::Duration;

pub(crate) fn give_grace(child: &mut Child, family: &mut Family) {
    if procio::kill_requested() {
        return;
    }
    family.term(child.id());
    if let Ok(pid) = libc::pid_t::try_from(child.id()) {
        // SAFETY: a negative pid names the child's own process group.
        unsafe {
            libc::kill(-pid, libc::SIGTERM);
        }
    }
    while !procio::kill_requested() && procio::stop_grace_left().is_some_and(|left| !left.is_zero()) {
        if matches!(child.try_wait(), Ok(Some(_))) && !family.any_alive() {
            break;
        }
        std::thread::sleep(Duration::from_millis(10));
    }
}
