use std::fs::{self, File};
use std::io;
use std::path::Path;

use crate::directory::temp_path;
use crate::receipt::{log_part_chunked, LogPart, LOG_CHUNK};

use super::layout::TMP;
use super::{StagedLog, Store};

impl Store {
    /// Copies the log at `log_path` into a temporary file in the store's `tmp/` (made if missing) in one streaming
    /// pass that also counts and hashes it, then syncs the copy to disk; the `log` of the `StagedLog` returned is the
    /// `LogPart` of the copy's bytes, whatever the file at `log_path` holds afterwards. Seal the receipt from it, then
    /// keep both with `publish_staged`. A log that cannot be opened or read, or a copy that cannot be written, is the error, and the
    /// temporary file is removed.
    pub fn stage_log_path(&self, log_path: &Path) -> io::Result<StagedLog> {
        let tmp = self.base.join(TMP);
        fs::create_dir_all(&tmp)?;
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

fn copy_counted(log_path: &Path, copy: &Path) -> io::Result<LogPart> {
    let mut source = File::open(log_path)?;
    let mut file = File::create(copy)?;
    let log = log_part_chunked(&mut source, LOG_CHUNK, &mut file)?;
    file.sync_all()?;
    Ok(log)
}
