use std::fs;
use std::io;
use std::path::Path;

use serde_json::Value;

use crate::directory::write_atomic;
use crate::receipt::{read_full_receipt_file, shared_scope, Receipt, RunScope, SealedReceipt, Verdict};
use crate::run_log::{run_log_line, write_run_log};
use crate::test_names::test_list_hash;

use super::keep_digests::keep_digests;
use super::layout::{DIGESTS, LOGS, RESULTS, SCOPE_EXTENSION, TMP_DIR};
use super::{
    hold_index_lock, remove_orphan_scopes, share_receipt, store_check_dir, PublishError, Published, ReceiptsMode, Store,
};

pub(super) fn publish_from(
    store: &mut Store,
    sealed: &SealedReceipt,
    test_names: &[String],
    scope: RunScope,
    keep_log: impl FnOnce(&Path, &Path) -> io::Result<()>,
    results: &Value,
) -> Result<Published, PublishError> {
    if store.mode == ReceiptsMode::NotSettled {
        return Err(PublishError::NotSettled);
    }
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
    let _ = remove_orphan_scopes(&store_check_dir(&store.base, &receipt.check.id));
    let shared = matches!(scope, RunScope::Whole | RunScope::Reach)
        && scope == kind
        && receipt.outcome.verdict != Verdict::NotAvailable;
    let held = hold_index_lock(&store.base).ok();
    let published = match &store.mode {
        ReceiptsMode::Local { ccjin } => {
            if shared {
                log_local_run(store, receipt, ccjin)?;
            }
            Published { shared: false, removed: Vec::new() }
        }
        _ => {
            let removed = if shared {
                share_receipt(&store.root, &store.base.join(TMP_DIR), sealed, test_names, false)?
            } else {
                Vec::new()
            };
            Published { shared, removed }
        }
    };
    store.save_changed_index(held.as_ref());
    drop(held);
    Ok(published)
}

fn log_local_run(store: &Store, receipt: &Receipt, ccjin: &str) -> io::Result<()> {
    let kept = store_check_dir(&store.base, &receipt.check.id).join(format!("{}.json", receipt.id));
    let not_counted = read_full_receipt_file(&kept).is_ok_and(|full| full.not_counted);
    write_run_log(&store.root, &store.base.join(TMP_DIR), &receipt.check.id, &run_log_line(receipt, not_counted, ccjin))
}

fn keep_local(
    base: &Path,
    sealed: &SealedReceipt,
    scope: RunScope,
    keep_log: impl FnOnce(&Path, &Path) -> io::Result<()>,
    results: &Value,
) -> io::Result<()> {
    let tmp = base.join(TMP_DIR);
    let id = &sealed.receipt.id;
    let log = base.join(LOGS).join(format!("{id}.log"));
    let kept_before = store_check_dir(base, &sealed.receipt.check.id).join(format!("{id}.json")).exists();
    keep_log(&log, &tmp)?;
    let files = &sealed.receipt.code.files;
    let digests = (!files.is_empty()).then(|| base.join(DIGESTS).join(format!("{id}.json")));
    let kept = match digests {
        Some(_) => keep_digests(base, id, files, &tmp),
        None => Ok(()),
    };
    if let Err(error) = kept.and_then(|()| keep_receipt(base, sealed, scope, &tmp)) {
        if !kept_before {
            let _ = fs::remove_file(&log);
            if let Some(digests) = &digests {
                let _ = fs::remove_file(digests);
            }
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
