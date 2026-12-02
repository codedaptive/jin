use serde::{Deserialize, Serialize};

/// One failing test: its name, where it failed and its (scrubbed, cut) message. A flaky test's entry holds its
/// first failing run.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct FailingTest {
    pub name: String,
    pub place: String,
    pub message: String,
}
