//! claim_credit: the credit ledger's one write, a marker per credited receipt (spec s16).
//!
//! No sibling ZUT: it creates files under the working copy's `.jin/`; its tests are the zone integration tests in
//! `savings/integration/claim_credit_tests.rs`.
use std::fs::{self, OpenOptions};
use std::io::ErrorKind;
use std::path::Path;

use super::RunCount;

/// Credits `count`'s receipt to `session` once: true when this call is the first to claim (session, check id,
/// receipt id), false when it was already credited. `session` is the place of the key: the session name, or the
/// working folder where no session is set.
///
/// The ledger is `<top>/.jin/credits/`, one empty marker file per credited key, made with `create_new`: of two calls
/// at once only one can create a marker, so no receipt is credited twice and there is no read-check-write of a
/// shared file. The marker's name is the SHA-256 of the length-prefixed key, so a path in the key never reaches the
/// file name, and the length prefixes keep two keys from giving the same text to hash. Deleting
/// `.jin/` forgets the credits; the folder grows by one empty file per credited receipt. A ledger that cannot be
/// made or written counts as empty: the claim is true, and the call never fails over it.
pub fn claim_credit(top: &Path, session: &str, count: &RunCount) -> bool {
    let credits = top.join(".jin").join("credits");
    if fs::create_dir_all(&credits).is_err() {
        return true;
    }
    let key = format!(
        "{}:{}{}:{}{}:{}",
        session.len(),
        session,
        count.check.len(),
        count.check,
        count.receipt.len(),
        count.receipt
    );
    let marker = credits.join(receipts::sha256_hex(key.as_bytes()));
    match OpenOptions::new().write(true).create_new(true).open(marker) {
        Err(error) => error.kind() != ErrorKind::AlreadyExists,
        Ok(_) => true,
    }
}
