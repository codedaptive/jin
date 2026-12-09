use std::fs::{self, File};
use std::io;
use std::path::Path;

use crate::directory::temp_path;
use crate::receipt::{log_part_chunked, LogPart, LOG_CHUNK};

use super::layout::TMP;
use super::{SourceSide, StageLogError, StagedLog, Store, StoreSide};

impl Store {
    /// Copies the log at `log_path` into a temporary file in the store's `tmp/` (made if missing) in one streaming
    /// pass that also counts and hashes it, then syncs the copy to disk; the `log` of the `StagedLog` returned is the
    /// `LogPart` of the copy's bytes, whatever the file at `log_path` holds afterwards. Seal the receipt from it, then
    /// keep both with `publish_staged`. On an error the copy is removed, or, where that fails, the first `open_store`
    /// after this process ends removes it; an error making `tmp/` comes before any copy exists. The error says which
    /// side failed through the `StageLogError` it wraps (`error.get_ref()` downcast to `StageLogError`):
    /// `StageLogError::Source` when the log at `log_path` cannot be opened or read, `StageLogError::Store` when
    /// `tmp/` cannot be made or the copy cannot be created, written or synced. Its `kind()` and Display are the OS
    /// error's.
    pub fn stage_log_path(&self, log_path: &Path) -> io::Result<StagedLog> {
        let tmp = self.base.join(TMP);
        fs::create_dir_all(&tmp).map_err(|error| StageLogError::Store(error).into_io_error())?;
        let path = temp_path(&tmp);
        match copy_counted(log_path, &path) {
            Ok(log) => Ok(StagedLog { log, path, from: log_path.to_path_buf() }),
            Err(error) => {
                // The copy already failed; a file that cannot be removed now goes at the first `open_store` after
                // this process ends.
                let _ = fs::remove_file(&path);
                Err(error)
            }
        }
    }
}

/// Every error it returns is already tagged with its side: the reads through `SourceSide`, the writes through
/// `StoreSide`, so what `log_part_chunked` returns passes through as it is.
fn copy_counted(log_path: &Path, copy: &Path) -> io::Result<LogPart> {
    let mut source = SourceSide(File::open(log_path).map_err(|error| StageLogError::Source(error).into_io_error())?);
    let mut store = StoreSide(File::create(copy).map_err(|error| StageLogError::Store(error).into_io_error())?);
    let log = log_part_chunked(&mut source, LOG_CHUNK, &mut store)?;
    store.0.sync_all().map_err(|error| StageLogError::Store(error).into_io_error())?;
    Ok(log)
}
