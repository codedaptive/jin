use std::fs;
use std::path::Path;

use serde_json::Value;

use crate::receipt::{RunScope, SealedReceipt};

use super::publish_from::publish_from;
use super::{PublishError, Published, StagedLog, Store};

impl Store {
    /// Keeps a sealed receipt as `Store::publish` does (its scope rules, the store's copy, the directory's, the
    /// index), except that the log is `staged`, the copy `stage_log_path` made: it is renamed into `logs/<id>.log`,
    /// never copied again. When `staged.log` is not the receipt's `log` part, the receipt is refused as
    /// `PublishError::LogChanged`, naming the log path given to `stage_log_path`, and nothing is kept in the store or
    /// the directory. On any refusal or failure the staged copy is removed. The caller holds the check's lock
    /// (`check_lock_path`), and the folder's lock (`.jin/lock`) for a check that is not parallel, as for `publish`,
    /// which takes the index lock itself around the directory's write and the index's save.
    pub fn publish_staged(
        &mut self,
        sealed: &SealedReceipt,
        test_names: &[String],
        scope: RunScope,
        staged: StagedLog,
        results: &Value,
    ) -> Result<Published, PublishError> {
        if staged.log != sealed.receipt.log {
            // Refused already; a copy that cannot be removed now goes at the first `open_store` after this process
            // ends.
            let _ = fs::remove_file(&staged.path);
            return Err(PublishError::LogChanged { path: staged.from });
        }
        let published = publish_from(self, sealed, test_names, scope, |target, _| move_in(&staged.path, target), results);
        if published.is_err() {
            // A failure before the rename leaves the copy, which goes now; after it, nothing is left to remove.
            let _ = fs::remove_file(&staged.path);
        }
        published
    }
}

fn move_in(staged: &Path, target: &Path) -> std::io::Result<()> {
    if let Some(parent) = target.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::rename(staged, target)
}
