use std::io;
use std::path::Path;

use serde_json::Value;

use crate::directory::{directory_fingerprint, write_atomic};
use crate::receipt::{RunScope, SealedReceipt, Verdict};
use crate::test_names::test_list_hash;

use super::layout::{LOGS, RECEIPTS, RESULTS, SCOPE_EXTENSION, TMP};
use super::{rebuild_index, save_index, share_receipt, PublishError, Published, Store};

impl Store {
    /// Keeps a sealed receipt (spec s7, "read from the store, write to both"). `test_names` are the run's names,
    /// already scrubbed, and must hash to the list the receipt names. The store always gets the receipt (with its
    /// scope), the log and the full results. The directory gets it here only from a `Whole` run whose verdict is not
    /// `not available` (spec s20 item 8), replacing the same check's earlier receipt for the platform; a run of any
    /// other scope, a `Reproduce` run of code that is not the folder's own included (s14), is kept in the store only.
    /// Then the index is built again and saved.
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
        keep_local(&self.base, sealed, scope, log, results)?;
        let shared = scope == RunScope::Whole && receipt.outcome.verdict != Verdict::NotAvailable;
        let removed =
            if shared { share_receipt(&self.root, &self.base.join(TMP), sealed, test_names)? } else { Vec::new() };
        let index = rebuild_index(&self.root, &self.base, directory_fingerprint(&self.root));
        save_index(&self.base, &index)?;
        self.index = index;
        Ok(Published { shared, removed })
    }
}

/// The store's copy: `receipts/<check>/<id>.scope` before `<id>.json`, so a receipt is never there without its
/// scope; then `logs/<id>.log` and `results/<id>.json`.
fn keep_local(base: &Path, sealed: &SealedReceipt, scope: RunScope, log: &[u8], results: &Value) -> io::Result<()> {
    let tmp = base.join(TMP);
    let id = &sealed.receipt.id;
    let folder = base.join(RECEIPTS).join(&sealed.receipt.check.id);
    write_atomic(&folder.join(format!("{id}.{SCOPE_EXTENSION}")), &serde_json::to_vec(&scope)?, &tmp)?;
    write_atomic(&folder.join(format!("{id}.json")), sealed.text.as_bytes(), &tmp)?;
    write_atomic(&base.join(LOGS).join(format!("{id}.log")), log, &tmp)?;
    write_atomic(&base.join(RESULTS).join(format!("{id}.json")), &serde_json::to_vec_pretty(results)?, &tmp)
}
