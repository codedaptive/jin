//! `read_as_text`: a results file read through once as UTF-8 text, so it fails as reading it whole would.
//!
//! Proved by `read_as_text_tests.rs`.

use std::io::{self, BufRead};

/// Reads `reader` to its end, holding one buffer and at most the three bytes of a character the buffer's end cut,
/// and fails with the first fault it meets: a read that fails, or `stream did not contain valid UTF-8` for bytes
/// that are not UTF-8 (for a file with only one fault, what `fs::read_to_string` gives). `read_exited` reads the results file through it before `read_junit`
/// does, so an unreadable file is refused naming it, even where a parse error comes first in the file.
pub(crate) fn read_as_text(reader: &mut impl BufRead) -> io::Result<()> {
    let not_utf8 = || io::Error::new(io::ErrorKind::InvalidData, "stream did not contain valid UTF-8");
    let mut held = Vec::new();
    loop {
        let buf = reader.fill_buf()?;
        if buf.is_empty() {
            return if held.is_empty() { Ok(()) } else { Err(not_utf8()) };
        }
        held.extend_from_slice(buf);
        let len = buf.len();
        reader.consume(len);
        let valid = match std::str::from_utf8(&held) {
            Ok(text) => text.len(),
            Err(error) if error.error_len().is_none() => error.valid_up_to(),
            Err(_) => return Err(not_utf8()),
        };
        held.drain(..valid);
    }
}
