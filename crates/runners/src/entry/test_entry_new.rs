use super::{TestEntry, TestOutcome};

impl TestEntry {
    /// An entry with no place and no message; a reader fills those in for a failure whose output gives them.
    pub fn new(name: impl Into<String>, outcome: TestOutcome) -> Self {
        TestEntry { name: name.into(), outcome, place: None, message: None }
    }
}
