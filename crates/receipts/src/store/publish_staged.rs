use std::fs;
use std::path::Path;

use serde_json::Value;

use crate::receipt::{RunScope, SealedReceipt};

use super::publish_from::publish_from;
use super::{PublishError, Published, StagedLog, Store};

impl Store {
    /// Keeps a sealed receipt (spec s7, "read from the store, write to both"). `test_names` are the run's names,
    /// already scrubbed, and must hash to the list the receipt names. The receipt's kind is `shared_scope`: `Only`
    /// when it carries `only` names or its selection is `only`, else `Reach` when it carries a reach member or its
    /// selection is `reach`, else `Whole`. It is kept with scope `Only` when its kind is `Only`, whatever `scope` is
    /// passed (spec s7 store table, s13: an `--only` run proves nothing); with scope `Reach` when its kind is `Reach`
    /// and `scope` is `Whole` or `Reach`; else with `scope` as passed, so a reach receipt passed as `Failed`,
    /// `NoCheckFile` or `Reproduce` keeps that scope. The store always gets the receipt (with its scope), the log and
    /// the full results; then each `<id>.scope` in the check's store folder with no `<id>.json` beside it, left by a
    /// run killed inside the store's copy, is removed. The directory gets it here only when the kept scope is `Whole`
    /// or `Reach` and is its kind, and its verdict is not `not available` (spec s20 item 8; s7, s13), removing the
    /// same check's receipts of another key for the platform, and older unsigned or mismatched ones when it is validly
    /// signed (`share_receipt`: the list, then the receipt renamed in as the commit point, then those removed from the
    /// check's folder or its legacy folder, then unnamed lists swept; validly signed same-key ones stay). Any other
    /// run, an only receipt, a `Reach` run of a receipt with selection `all` and a `Reproduce` run of code that is not
    /// the folder's own (s14) included, is kept in the store only, so a receipt read back from the
    /// directory always has the scope it was kept with. Then the index is updated (the store's
    /// copies read again, each directory file only when its stamp changed or is racy (`update_index`)), and saved
    /// when an entry changed; a save that fails leaves `index.json` as it was and is not the call's error.
    /// The caller holds the check's lock (`check_lock_path`), and the folder's lock (`.jin/lock`) for a check that is
    /// not parallel: the scope sweep relies on the check's lock, since another process's store copy of the check has
    /// its scope written before its receipt. It takes the index lock itself around the directory's write and the
    /// index's update and save; when it cannot be taken, a shared receipt is still written to the directory and the
    /// index is not saved.
    ///
    /// The log is `staged`, the copy `stage_log_path` made: it is renamed into `logs/<id>.log`, never copied again.
    /// When `staged.log` is not the receipt's `log` part, the receipt is refused as `PublishError::LogChanged`,
    /// naming the log path given to `stage_log_path`, and nothing is kept in the store or the directory. On any
    /// refusal or failure the staged copy is removed.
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
