//! `read_tracee_path`: a NUL-terminated path read out of a stopped tracee's memory.
//!
//! No sibling unit tests: it reads `/proc/<pid>/mem` of a live tracee, which a unit test may not. It is proved by
//! `tests/trace_linux.rs` on Linux.

use std::ffi::OsString;
use std::fs::File;
use std::os::unix::ffi::OsStringExt;
use std::os::unix::fs::FileExt;
use std::path::PathBuf;

/// The smallest page size of the architectures traced. Each read stays inside one 4096-byte block, so it never
/// crosses a page boundary on any page size (16 KiB and 64 KiB pages are whole multiples of it): a short string just
/// before an unmapped page is read without touching that page, which would fail the whole read.
const BLOCK: u64 = 4096;
/// PATH_MAX, NUL included: the kernel rejects a longer path, so a string with no NUL within it is not one.
const PATH_MAX: usize = 4096;

/// The path at `addr` in `pid`'s memory, up to its first NUL; `None` for a null address, memory that cannot be read
/// (the tracer must be `pid`'s tracer, and the tracee stopped), or no NUL once `PATH_MAX` bytes are read (checked a
/// block at a time, so a string slightly over it that has a NUL may still be returned).
pub(crate) fn read_tracee_path(pid: i32, addr: u64) -> Option<PathBuf> {
    if addr == 0 {
        return None;
    }
    let mem = File::open(format!("/proc/{pid}/mem")).ok()?;
    let mut path = Vec::new();
    let mut block = [0u8; BLOCK as usize];
    let mut at = addr;
    while path.len() < PATH_MAX {
        let room = (BLOCK - at % BLOCK) as usize;
        let read = mem.read_at(&mut block[..room], at).ok().filter(|&read| read > 0)?;
        let bytes = &block[..read];
        if let Some(end) = bytes.iter().position(|&byte| byte == 0) {
            path.extend_from_slice(&bytes[..end]);
            return Some(PathBuf::from(OsString::from_vec(path)));
        }
        path.extend_from_slice(bytes);
        at = at.checked_add(read as u64)?;
    }
    None
}
