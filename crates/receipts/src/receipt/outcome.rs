use serde::{Deserialize, Serialize};

use super::Verdict;

/// The verdict, why, and the exit code of the command where it had one.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Outcome {
    pub verdict: Verdict,
    pub reason: String,
    pub exit_code: Option<i32>,
}
