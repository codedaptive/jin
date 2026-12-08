use std::fs::File;
use std::io;
use std::path::Path;

use super::{log_part_chunked, LogPart, LOG_CHUNK};

/// The `LogPart` of the file at `path`: its character count as `String::from_utf8_lossy` counts it and the SHA-256
/// of its bytes, read in one pass, each read at most `LOG_CHUNK` bytes, never holding the file whole.
pub fn log_part_from_path(path: &Path) -> io::Result<LogPart> {
    log_part_chunked(&mut File::open(path)?, LOG_CHUNK, &mut io::sink())
}
