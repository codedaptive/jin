//! `Report::write`: appends one line to the report. No unit tests: the library runs only inside a Windows process;
//! proved by the Windows ZIT crates/procio/tests/trace_windows.rs.

use crate::ffi::{Handle, WriteFile};
use crate::report::Report;
use core::ptr::null_mut;

impl Report {
    /// One WriteFile for the whole line: the file is open for appending only, so the line lands whole at its end.
    /// Called with the report's lock held, so lines never interleave.
    pub fn write(&self, line: &str) {
        let mut written = 0;
        // SAFETY: file is the open report handle; line's bytes are valid for its length.
        unsafe { WriteFile(self.file as Handle, line.as_ptr(), line.len() as u32, &mut written, null_mut()) };
    }
}
