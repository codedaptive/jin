use std::path::{Path, PathBuf};

use crate::receipt::LogPart;

/// A run's log copied into the store's `tmp/` by `Store::stage_log_path`, waiting for `Store::publish_staged` to move
/// it into `logs/<id>.log`. `log` is the `LogPart` of exactly the bytes the staged copy holds, so a receipt sealed
/// from it names the log the store keeps. A staged copy never published is removed by the first `open_store` after
/// this process ends: its name starts with this process's id, and `open_store` empties `tmp/` of a dead process's
/// files.
#[derive(Debug)]
pub struct StagedLog {
    pub log: LogPart,
    /// The staged copy, in the store's `tmp/`.
    pub(super) path: PathBuf,
    /// The log path given to `stage_log_path`, which `PublishError::LogChanged` names.
    pub(super) from: PathBuf,
}

impl StagedLog {
    /// The staged copy's path, in the store's `tmp/`, until `Store::publish_staged` moves it into `logs/<id>.log`;
    /// after that nothing is at this path.
    pub fn path(&self) -> &Path {
        &self.path
    }
}
