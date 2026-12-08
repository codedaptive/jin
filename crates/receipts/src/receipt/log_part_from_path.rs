use std::fs::File;
use std::io::{self, ErrorKind, Read};
use std::path::Path;

use sha2::{Digest, Sha256};

use super::LogPart;
use crate::digest::hex_encode;

/// The longest incomplete UTF-8 prefix a read can end in: a 4-byte sequence missing its last byte.
const MAX_CARRY: usize = 3;

/// The `LogPart` of the file at `path`: its character count as `String::from_utf8_lossy` counts it and the SHA-256
/// of its bytes, read in one pass through a 64 KiB buffer, never holding the file whole.
pub fn log_part_from_path(path: &Path) -> io::Result<LogPart> {
    log_part_chunked(&mut File::open(path)?, 64 * 1024)
}

/// The `LogPart` of what `reader` gives, read at most `chunk` bytes at a time. A read that ends inside a multi-byte
/// sequence carries those bytes (at most three) to the front of the buffer so the next read completes them; the
/// count is the one `String::from_utf8_lossy` gives over the whole bytes, one U+FFFD per maximal invalid subpart.
fn log_part_chunked(reader: &mut impl Read, chunk: usize) -> io::Result<LogPart> {
    let mut hasher = Sha256::new();
    let mut buffer = vec![0u8; chunk + MAX_CARRY];
    let mut carried = 0;
    let mut chars = 0;
    loop {
        let read = match reader.read(&mut buffer[carried..carried + chunk]) {
            Ok(read) => read,
            Err(error) if error.kind() == ErrorKind::Interrupted => continue,
            Err(error) => return Err(error),
        };
        if read == 0 {
            chars += lossy_chars(&buffer[..carried], false).0;
            return Ok(LogPart { chars, hash: hex_encode(&hasher.finalize()) });
        }
        let filled = carried + read;
        hasher.update(&buffer[carried..filled]);
        let (count, carry) = lossy_chars(&buffer[..filled], true);
        chars += count;
        buffer.copy_within(filled - carry..filled, 0);
        carried = carry;
    }
}

/// The lossy character count of `bytes` and how many bytes at their end were left uncounted. With `keep_tail`, a
/// trailing incomplete prefix is left uncounted for the next read to complete; without it, it counts one U+FFFD.
fn lossy_chars(bytes: &[u8], keep_tail: bool) -> (u64, usize) {
    let mut chars = 0;
    let mut pieces = bytes.utf8_chunks().peekable();
    while let Some(piece) = pieces.next() {
        chars += piece.valid().chars().count() as u64;
        let invalid = piece.invalid();
        if keep_tail && pieces.peek().is_none() && is_incomplete(invalid) {
            return (chars, invalid.len());
        }
        if !invalid.is_empty() {
            chars += 1;
        }
    }
    (chars, 0)
}

/// True when `invalid` is the start of a sequence that more bytes could complete.
fn is_incomplete(invalid: &[u8]) -> bool {
    !invalid.is_empty() && std::str::from_utf8(invalid).is_err_and(|error| error.error_len().is_none())
}

#[cfg(test)]
#[path = "log_part_from_path_tests.rs"]
mod log_part_from_path_tests;
