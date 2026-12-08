use std::fs::File;
use std::io;
use std::path::Path;

use serde_json::Value;

use crate::receipt::{RunScope, SealedReceipt};

use super::publish_from::publish_from;
use super::{PublishError, Published, Store};

impl Store {
    /// Keeps a sealed receipt as `Store::publish` does (its scope rules, the store's copy, the directory's, the
    /// index), except that the log is copied from the file at `log_path` into `logs/<id>.log`: streamed into a
    /// temporary file in the store's `tmp/`, synced to disk, then renamed into place, never held in memory whole. A
    /// log that cannot be opened or read is `PublishError::Io`, with the receipt's `.scope` and `.json` already in the
    /// store, as with any failed log write. The caller holds the folder's lock (`.jin/lock`), as for `publish`.
    pub fn publish_log_path(
        &mut self,
        sealed: &SealedReceipt,
        test_names: &[String],
        scope: RunScope,
        log_path: &Path,
        results: &Value,
    ) -> Result<Published, PublishError> {
        publish_from(self, sealed, test_names, scope, |file| io::copy(&mut File::open(log_path)?, file).map(drop), results)
    }
}
