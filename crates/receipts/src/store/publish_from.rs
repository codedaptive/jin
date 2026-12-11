use std::fs;
use std::io;
use std::path::Path;

use serde_json::Value;

use crate::directory::write_atomic;
use crate::receipt::{shared_scope, RunScope, SealedReceipt, Verdict};
use crate::test_names::test_list_hash;

use super::layout::{LOGS, RESULTS, SCOPE_EXTENSION, TMP};
use super::{hold_index_lock, remove_orphan_scopes, share_receipt, store_check_dir, PublishError, Published, Store};

/// What `Store::publish_staged` does (its doc says it), with the log
/// put at the store's `logs/<id>.log` by `keep_log`, given that path and the store's `tmp/`, before anything else of
/// the receipt is kept. The store's copy and the scope sweep are the check's own files, under the caller's check
/// lock; the directory's copy (`share_receipt`) and the index's update and save are under the index lock
/// (`hold_index_lock`), so a parallel publish of another check never loses this one's index entry
/// (`Store::save_changed_index`). When the index lock cannot be taken, the directory's copy is still made when there
/// is one and the index is updated but not saved, as with a failed save; the answer is the same and neither is the
/// call's error.
pub(super) fn publish_from(
    store: &mut Store,
    sealed: &SealedReceipt,
    test_names: &[String],
    scope: RunScope,
    keep_log: impl FnOnce(&Path, &Path) -> io::Result<()>,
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
    keep_local(&store.base, sealed, scope, keep_log, results)?;
    // Housekeeping only: no answer reads a scope without its receipt, and one left now goes at the check's next
    // publish.
    let _ = remove_orphan_scopes(&store_check_dir(&store.base, &receipt.check.id));
    let shared = matches!(scope, RunScope::Whole | RunScope::Reach)
        && scope == kind
        && receipt.outcome.verdict != Verdict::NotAvailable;
    // Spec s7: an index lock that cannot be taken skips only the index save. When it is taken it is held
    // around the share too: two checks whose folders meet on a case-insensitive disk hold different check locks, and
    // only this lock keeps one's list sweep from removing the other's just-written list.
    let held = hold_index_lock(&store.base).ok();
    let removed = if shared {
        share_receipt(&store.root, &store.base.join(TMP), sealed, test_names, false)?
    } else {
        Vec::new()
    };
    store.save_changed_index(held.as_ref());
    drop(held);
    Ok(Published { shared, removed })
}

/// The store's copy: `logs/<id>.log` first, put there by `keep_log`; then `<id>.scope` before `<id>.json` in the
/// check's folder (`store_check_dir`), so a receipt is never there without its scope or its log; then
/// `results/<id>.json`. When the scope or the receipt cannot be written, the log is removed, so only a `.scope` can
/// be left (removed by `remove_orphan_scopes`), unless `<id>.json` was already there from an earlier publish of the
/// same receipt, whose log it is. `<id>.json` is the commit point: once it is written the log stays, even when the
/// results cannot be.
fn keep_local(
    base: &Path,
    sealed: &SealedReceipt,
    scope: RunScope,
    keep_log: impl FnOnce(&Path, &Path) -> io::Result<()>,
    results: &Value,
) -> io::Result<()> {
    let tmp = base.join(TMP);
    let id = &sealed.receipt.id;
    let log = base.join(LOGS).join(format!("{id}.log"));
    let kept_before = store_check_dir(base, &sealed.receipt.check.id).join(format!("{id}.json")).exists();
    keep_log(&log, &tmp)?;
    if let Err(error) = keep_receipt(base, sealed, scope, &tmp) {
        if !kept_before {
            // The receipt already failed; a log that cannot be removed now has no receipt that names it.
            let _ = fs::remove_file(&log);
        }
        return Err(error);
    }
    write_atomic(&base.join(RESULTS).join(format!("{id}.json")), &serde_json::to_vec_pretty(results)?, &tmp)
}

/// `<id>.scope`, then `<id>.json`, in the check's store folder.
fn keep_receipt(base: &Path, sealed: &SealedReceipt, scope: RunScope, tmp: &Path) -> io::Result<()> {
    let id = &sealed.receipt.id;
    let folder = store_check_dir(base, &sealed.receipt.check.id);
    write_atomic(&folder.join(format!("{id}.{SCOPE_EXTENSION}")), &serde_json::to_vec(&scope)?, tmp)?;
    write_atomic(&folder.join(format!("{id}.json")), sealed.text.as_bytes(), tmp)
}
