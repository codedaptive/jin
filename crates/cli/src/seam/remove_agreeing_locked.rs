//! remove_agreeing_locked: the older receipts a newer agreeing one makes redundant, removed under the folder's run
//! lock (spec s7, s11).
//! No sibling test: it needs the real lock and store; integration::disputed_verb_tests and
//! integration::run_verb_tests cover it.
use super::run_locked::WAIT_LINE_EVERY;
use super::say_waiting::say_waiting;
use receipts::{acquire_lock, key_of, ReceiptKey, RunScope, Store, Verdict};
use std::collections::BTreeSet;
use std::io;

/// Takes the folder's run lock (saying on stderr, once per `WAIT_LINE_EVERY`, that it waits), reads the store's
/// index again when another run held the lock first, then removes `check_id`'s receipts for `key` that a newer
/// agreeing receipt makes redundant (`Store::remove_agreeing`), and returns their ids. The lock is let go on
/// return. When no platform holds two receipts in validation/tensile/ that count for `key`, there is nothing to
/// remove: it takes no lock, writes nothing and returns no ids.
pub(super) fn remove_agreeing_locked(store: &mut Store, check_id: &str, key: &ReceiptKey) -> io::Result<Vec<String>> {
    if !shares_a_platform(store, check_id, key) {
        return Ok(Vec::new());
    }
    let held = acquire_lock(&store.lock_path(), WAIT_LINE_EVERY, &mut say_waiting)?;
    if held.waited {
        store.refresh()?;
    }
    store.remove_agreeing(check_id, key)
}

/// Whether two of `check_id`'s receipts in the directory that count for `key` are of the same platform.
fn shares_a_platform(store: &Store, check_id: &str, key: &ReceiptKey) -> bool {
    let mut platforms = BTreeSet::new();
    store
        .receipts(check_id)
        .into_iter()
        // Mirrors receipts' `counts_for_key` until receipts exposes it (REQ-RECEIPTS-10, then REQ-CLI-9): a receipt
        // of a whole or no-check-file run for this key whose verdict is not `not available`.
        .filter(|stored| {
            stored.in_directory
                && matches!(stored.scope, RunScope::Whole | RunScope::NoCheckFile)
                && stored.receipt.outcome.verdict != Verdict::NotAvailable
                && key_of(&stored.receipt) == *key
        })
        .any(|stored| !platforms.insert(stored.receipt.platform))
}
