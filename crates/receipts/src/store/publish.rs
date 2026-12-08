use std::io;
use std::path::Path;

use serde_json::Value;

use crate::directory::{directory_fingerprint, write_atomic};
use crate::receipt::{shared_scope, RunScope, SealedReceipt, Verdict};
use crate::test_names::test_list_hash;

use super::layout::{LOGS, RESULTS, SCOPE_EXTENSION, TMP};
use super::{
    rebuild_index, remove_orphan_scopes, save_index, share_receipt, store_check_dir, PublishError, Published, Store,
};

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
    /// or `Reach` and is its kind, and its verdict is not `not available` (spec s20 item 8; s7, s13), replacing the
    /// same check's other receipts for the platform, of either kind, in the check's folder or its legacy folder
    /// (`share_receipt`: the list, then the receipt renamed in as the commit point, then the other receipts removed,
    /// then unnamed lists swept). Any other run, an only receipt, a `Reach` run of a receipt with selection `all` and
    /// a `Reproduce` run of code that is not the folder's own (s14) included, is kept in the store only, so a receipt
    /// read back from the directory always has the scope it was kept with. Then the index is built again and saved.
    /// The caller holds the folder's lock (`.jin/lock`): the scope sweep relies on it, since another process's store
    /// copy has its scope written before its receipt.
    pub fn publish(
        &mut self,
        sealed: &SealedReceipt,
        test_names: &[String],
        scope: RunScope,
        log: &[u8],
        results: &Value,
    ) -> Result<Published, PublishError> {
        let receipt = &sealed.receipt;
        let got = test_list_hash(test_names);
        if got != receipt.tests.list {
            return Err(PublishError::ListMismatch { expected: receipt.tests.list.clone(), got });
        }
        let kind = shared_scope(receipt);
        let scope = match (kind, scope) {
            (RunScope::Only, _) | (RunScope::Reach, RunScope::Whole | RunScope::Reach) => kind,
            _ => scope,
        };
        keep_local(&self.base, sealed, scope, log, results)?;
        // Housekeeping only: no answer reads a scope without its receipt, and one left now goes at the check's next
        // publish.
        let _ = remove_orphan_scopes(&store_check_dir(&self.base, &receipt.check.id));
        let shared = matches!(scope, RunScope::Whole | RunScope::Reach)
            && scope == kind
            && receipt.outcome.verdict != Verdict::NotAvailable;
        let removed = if shared {
            share_receipt(&self.root, &self.base.join(TMP), sealed, test_names)?
        } else {
            Vec::new()
        };
        let index = rebuild_index(&self.root, &self.base, directory_fingerprint(&self.root));
        save_index(&self.base, &index)?;
        self.index = index;
        Ok(Published { shared, removed })
    }
}

/// The store's copy: `<id>.scope` before `<id>.json` in the check's folder (`store_check_dir`), so a receipt is never
/// there without its scope; then `logs/<id>.log` and `results/<id>.json`.
fn keep_local(base: &Path, sealed: &SealedReceipt, scope: RunScope, log: &[u8], results: &Value) -> io::Result<()> {
    let tmp = base.join(TMP);
    let id = &sealed.receipt.id;
    let folder = store_check_dir(base, &sealed.receipt.check.id);
    write_atomic(&folder.join(format!("{id}.{SCOPE_EXTENSION}")), &serde_json::to_vec(&scope)?, &tmp)?;
    write_atomic(&folder.join(format!("{id}.json")), sealed.text.as_bytes(), &tmp)?;
    write_atomic(&base.join(LOGS).join(format!("{id}.log")), log, &tmp)?;
    write_atomic(&base.join(RESULTS).join(format!("{id}.json")), &serde_json::to_vec_pretty(results)?, &tmp)
}
