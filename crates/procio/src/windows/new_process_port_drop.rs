//! `Drop for NewProcessPort`: close the port's handle.
//!
//! No sibling unit tests: it closes a real completion port, which a unit test may not make. Every Windows traced run
//! that attached a port drops it, so `tests/trace_windows.rs` exercises the close; none isolates it.

use windows_sys::Win32::Foundation::CloseHandle;

use crate::windows::new_process_port::NewProcessPort;

impl Drop for NewProcessPort {
    /// Closes the port's handle.
    fn drop(&mut self) {
        // SAFETY: `self.0` is the port handle `NewProcessPort::attach` opened; this `NewProcessPort` owns it alone
        // and it is not used after this call. A failed close leaves nothing to do, so its result is dropped.
        unsafe { CloseHandle(self.0) };
    }
}
