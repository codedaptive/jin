//! outside_entries: a check's outside inputs as runners reads them, in the form a receipt and its narrowing hold them
//! (spec s8).
use receipts::{OutsideEntry, OutsideState};
use runners::InputState;

/// One `OutsideEntry` per state in `states`, in their order, each with its declared entry and the same state.
pub(super) fn outside_entries(states: Vec<runners::OutsideState>) -> Vec<OutsideEntry> {
    states
        .into_iter()
        .map(|read| OutsideEntry {
            entry: read.entry,
            state: match read.state {
                InputState::File { digest } => OutsideState::File { digest },
                InputState::Folder { digest } => OutsideState::Folder { digest },
                InputState::Checkout { commit, changes_digest } => OutsideState::Checkout { commit, changes_digest },
                InputState::Absent => OutsideState::Absent,
            },
        })
        .collect()
}
