use serde::{Deserialize, Serialize};

use super::DurationWord;

/// One value for each of a receipt's times: by default the word that says what is known of it; `receipt_times`
/// answers with a `Durations<TimeAnswer>`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Durations<W = DurationWord> {
    pub wall: W,
    pub cpu: W,
    pub build: W,
}
