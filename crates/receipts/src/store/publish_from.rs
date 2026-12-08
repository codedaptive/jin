use std::fs::File;
use std::io;
use std::path::Path;

use serde_json::Value;

use crate::directory::{directory_fingerprint, write_atomic, write_atomic_with};
use crate::receipt::{shared_scope, RunScope, SealedReceipt, Verdict};
use crate::test_names::test_list_hash;

use super::layout::{LOGS, RESULTS, SCOPE_EXTENSION, TMP};
use super::{
    rebuild_index, remove_orphan_scopes, save_index, share_receipt, store_check_dir, PublishError, Published, Store,
};

/// What `Store::publish` and `Store::publish_log_path` do (their docs say it), with the log written into the store's
/// `logs/<id>.log` by `write_log`.
pub(super) fn publish_from(
    store: &mut Store,
    sealed: &SealedReceipt,
    test_names: &[String],
    scope: RunScope,
    write_log: impl FnOnce(&mut File) -> io::Result<()>,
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
    keep_local(&store.base, sealed, scope, write_log, results)?;
    // Housekeeping only: no answer reads a scope without its receipt, and one left now goes at the check's next
    // publish.
    let _ = remove_orphan_scopes(&store_check_dir(&store.base, &receipt.check.id));
    let shared = matches!(scope, RunScope::Whole | RunScope::Reach)
        && scope == kind
        && receipt.outcome.verdict != Verdict::NotAvailable;
    let removed = if shared {
        share_receipt(&store.root, &store.base.join(TMP), sealed, test_names)?
    } else {
        Vec::new()
    };
    let index = rebuild_index(&store.root, &store.base, directory_fingerprint(&store.root));
    save_index(&store.base, &index)?;
    store.index = index;
    Ok(Published { shared, removed })
}

/// The store's copy: `<id>.scope` before `<id>.json` in the check's folder (`store_check_dir`), so a receipt is never
/// there without its scope; then `logs/<id>.log`, written by `write_log`, and `results/<id>.json`.
fn keep_local(
    base: &Path,
    sealed: &SealedReceipt,
    scope: RunScope,
    write_log: impl FnOnce(&mut File) -> io::Result<()>,
    results: &Value,
) -> io::Result<()> {
    let tmp = base.join(TMP);
    let id = &sealed.receipt.id;
    let folder = store_check_dir(base, &sealed.receipt.check.id);
    write_atomic(&folder.join(format!("{id}.{SCOPE_EXTENSION}")), &serde_json::to_vec(&scope)?, &tmp)?;
    write_atomic(&folder.join(format!("{id}.json")), sealed.text.as_bytes(), &tmp)?;
    write_atomic_with(&base.join(LOGS).join(format!("{id}.log")), &tmp, write_log)?;
    write_atomic(&base.join(RESULTS).join(format!("{id}.json")), &serde_json::to_vec_pretty(results)?, &tmp)
}
