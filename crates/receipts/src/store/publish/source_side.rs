use std::fs::File;
use std::io::{self, Read};

use super::StageLogError;

/// The log being copied; a failed read is the source side's, with its kind kept so `log_part_chunked` still retries
/// an `Interrupted` read.
pub(super) struct SourceSide(pub(super) File);

impl Read for SourceSide {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        self.0.read(buf).map_err(|error| StageLogError::Source(error).into_io_error())
    }
}
