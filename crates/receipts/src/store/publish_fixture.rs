use std::fs;

use serde_json::Value;
use tempfile::TempDir;

use crate::build::signature_valid;
use crate::receipt::{read_full_receipt_file, seal_full_receipt, seal_full_receipt_built, RunScope, SealedReceipt};
use crate::store::{PublishError, Published, Store};

/// Publishes `sealed` with the log `log` for the tests, through the path the library uses: `log` is written to a
/// file in a temporary folder, staged with `Store::stage_log_path`, and the receipt sealed again with the staged
/// copy's `LogPart` (its full parts kept) before `Store::publish_staged` keeps both. A receipt whose signature is
/// valid is signed again by its build under the new id; any other keeps its signature, or none, as it was, so an
/// invalid signature stays invalid. Returns the receipt as sealed again with what was published; the names are not
/// checked here, so a refusal from `publish_staged` (such as `ListMismatch`) is the error.
///
/// Only `crate::` paths: the test binaries in `tests/` include this file and give it those paths.
pub(crate) fn publish_fixture(
    store: &mut Store,
    sealed: &SealedReceipt,
    test_names: &[String],
    scope: RunScope,
    log: &[u8],
    results: &Value,
) -> Result<(SealedReceipt, Published), PublishError> {
    let dir = TempDir::new()?;
    let log_path = dir.path().join("run.log");
    fs::write(&log_path, log)?;
    let staged = store.stage_log_path(&log_path)?;
    let receipt_path = dir.path().join(format!("{}.json", sealed.receipt.id));
    fs::write(&receipt_path, &sealed.text)?;
    let mut full = read_full_receipt_file(&receipt_path).expect("test fixture: the sealed receipt reads back");
    full.receipt.code.files.clone_from(&sealed.receipt.code.files);
    full.receipt.log = staged.log.clone();
    let resealed = match sealed.receipt.build.as_deref().filter(|_| signature_valid(&sealed.receipt)) {
        Some(build) => seal_full_receipt_built(full, build),
        None => seal_full_receipt(full),
    }
    .expect("test fixture: the receipt read back seals again");
    let published = store.publish_staged(&resealed, test_names, scope, staged, results)?;
    Ok((resealed, published))
}
