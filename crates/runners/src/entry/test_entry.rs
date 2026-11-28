use super::TestOutcome;

/// One test of a run: its name, how it ended, and for a failure where and why, when the output says.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TestEntry {
    /// The test's name as the tool prints it.
    pub name: String,
    /// How the test ended.
    pub outcome: TestOutcome,
    /// Where a failure happened, `file:line` or `file:line:col`, when the output gives it.
    pub place: Option<String>,
    /// The failure's message, when the output gives it.
    pub message: Option<String>,
    /// Passed on the one rerun after failing the first run; its place and message are the first run's.
    pub flaky: bool,
}
