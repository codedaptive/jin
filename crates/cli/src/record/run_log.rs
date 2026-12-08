//! run_log: the bytes of a run's log, read from its file.
//! No sibling unit test: it reads a real file. The ZIT
//! integration::run_log_path_tests::run_log_reads_bytes_or_reports_the_file_error covers it.
use std::io::ErrorKind;
use std::path::Path;

/// The bytes of the log at `path`; a missing file is an empty log, since a run that never started wrote none. Any
/// other error reading it is returned as "the run's log cannot be read: <error>".
pub(crate) fn run_log(path: &Path) -> Result<Vec<u8>, String> {
    match std::fs::read(path) {
        Ok(log) => Ok(log),
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(Vec::new()),
        Err(error) => Err(format!("the run's log cannot be read: {error}")),
    }
}
