use std::fs::{self, File};
use std::io;
use std::path::Path;

use crate::directory::temp_path;
use crate::receipt::{log_part_chunked, LogPart, LOG_CHUNK};

use super::layout::TMP_DIR;
use super::{SourceSide, StageLogError, StagedLog, Store, StoreSide};

impl Store {
    pub fn stage_log_path(&self, log_path: &Path) -> io::Result<StagedLog> {
        let tmp = self.base.join(TMP_DIR);
        fs::create_dir_all(&tmp).map_err(|error| StageLogError::Store(error).into_io_error())?;
        let path = temp_path(&tmp);
        match copy_counted(log_path, &path) {
            Ok(log) => Ok(StagedLog { log, path, from: log_path.to_path_buf() }),
            Err(error) => {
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
