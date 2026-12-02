//! `checkout_state`: the state of an outside input that is a repository of its own.

use super::input_state::InputState;

/// The checkout on `commit` whose changes not yet committed are `changes`, kept by their SHA-256.
pub(crate) fn checkout_state(commit: String, changes: &[u8]) -> InputState {
    InputState::Checkout { commit, changes_digest: receipts::sha256_hex(changes) }
}
