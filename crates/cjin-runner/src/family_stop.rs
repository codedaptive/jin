use std::process::Child;

use crate::Family;

impl Family {
    pub fn stop(&mut self, child: &mut Child) {
        self.end(child.id());
        #[cfg(unix)]
        if let Ok(pid) = libc::pid_t::try_from(child.id()) {
            // SAFETY: kill only sends a signal; a negative pid names the child's own process group.
            unsafe {
                libc::kill(-pid, libc::SIGKILL);
            }
        }
        let _ = child.kill();
        let _ = child.wait();
    }
}
