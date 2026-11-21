//! FailingTest: one test a failed run named.

/// One failing test, as the run's output named it.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct FailingTest {
    /// The test's name.
    pub name: String,
    /// Where it failed, as `path:line`.
    pub place: String,
    /// The failure's message.
    pub message: String,
}
