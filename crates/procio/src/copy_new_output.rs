//! `copy_new_output`: copy what a log gained since an offset to a writer, for the pass-through of a logged run.
//! Plain std reads and writes, nothing Unix-only, so the Windows logged run will use it as it is.

use std::io::{ErrorKind, Read, Seek, SeekFrom, Write};

/// Big enough that a burst of output takes few reads, small enough to sit on the stack.
const CHUNK: usize = 8 * 1024;

/// Copies `log` from `from` to its end into `out` and returns the offset after the last byte read, where the next
/// call resumes. A seek or read error stops the copy at the offset reached.
pub(crate) fn copy_new_output(log: &mut (impl Read + Seek), from: u64, out: &mut impl Write) -> u64 {
    if log.seek(SeekFrom::Start(from)).is_err() {
        return from;
    }
    let mut at = from;
    let mut buf = [0u8; CHUNK];
    loop {
        let read = match log.read(&mut buf) {
            Ok(0) => break,
            Ok(read) => read,
            Err(err) if err.kind() == ErrorKind::Interrupted => continue,
            Err(_) => break,
        };
        // A write error is ignored and the offset still advances: the copy is a courtesy beside the log, so a closed
        // stderr must never panic or stop the run, and a lost copy costs nothing because the log keeps every byte.
        let _ = out.write_all(&buf[..read]);
        at += read as u64;
    }
    let _ = out.flush();
    at
}
