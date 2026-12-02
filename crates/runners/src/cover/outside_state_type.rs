//! `OutsideState`: one declared outside input and its state.
//!
//! It is named `_type` because `outside_state.rs` holds the function of the same name.

use super::input_state::InputState;

/// One entry of a check's `outside` list and its state.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OutsideState {
    /// The entry as the check declares it, never the resolved path: a machine path must not enter a shared receipt.
    pub entry: String,
    pub state: InputState,
}
