use std::path::Path;

use serde_json::Value;

use crate::receipt::{RunScope, SealedReceipt};

use super::{PublishError, Published, Store};

impl Store {
    /// Keeps a sealed receipt as `Store::publish` does (its scope rules, the store's copy, the directory's, the
    /// index), except that the log is copied from the file at `log_path`: into the store's `tmp/` in one streaming
    /// pass that also counts and hashes it, never held in memory whole, then renamed into `logs/<id>.log`
    /// (`stage_log_path`, then `publish_staged`). When the copy's character count or hash differs from
    /// `sealed.receipt.log`, it is `PublishError::LogChanged` naming `log_path`, and nothing is kept in the store or
    /// the directory. A log that cannot be opened or read is `PublishError::Io`, and nothing is kept. The caller holds
    /// the check's lock, and the folder's lock for a non-parallel check, as for `publish`.
    pub fn publish_log_path(
        &mut self,
        sealed: &SealedReceipt,
        test_names: &[String],
        scope: RunScope,
        log_path: &Path,
        results: &Value,
    ) -> Result<Published, PublishError> {
        let staged = self.stage_log_path(log_path)?;
        self.publish_staged(sealed, test_names, scope, staged, results)
    }
}
