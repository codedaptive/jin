use std::fs::File;
use std::io::{self, Write};

use super::StageLogError;

/// The copy in `tmp/`; a failed write is the store side's. `write_all` goes to the file's own, so its retries and
/// its short-write error are the file's and come out tagged too.
pub(super) struct StoreSide(pub(super) File);

impl Write for StoreSide {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        self.0.write(buf).map_err(|error| StageLogError::Store(error).into_io_error())
    }

    fn write_all(&mut self, buf: &[u8]) -> io::Result<()> {
        self.0.write_all(buf).map_err(|error| StageLogError::Store(error).into_io_error())
    }

    fn flush(&mut self) -> io::Result<()> {
        self.0.flush().map_err(|error| StageLogError::Store(error).into_io_error())
    }
}
