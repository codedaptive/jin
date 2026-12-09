use serde::{Deserialize, Serialize};

/// What a receipt knows about one of its times (Gortex edit-loop-measurements L128-137); the texts are the
/// snake_case names.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DurationWord {
    /// Both ends were seen, in order; zero is a valid measure.
    Measured,
    /// It started and has not ended: the run has not finished.
    Pending,
    /// Neither end was seen.
    NotObserved,
    /// The time does not apply to this run.
    NotApplicable,
    /// The ends contradict each other.
    InvalidOrder,
}
