use super::TestOutcome;

/// One test of a run: its name, how it ended, and for a failure where and why, when the output says.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TestEntry {
    /// The test's name as the tool prints it.
    pub name: String,
    /// How the test ended.
    pub outcome: TestOutcome,
    /// Where a failure happened, `file:line` or `file:line:col`, when the output gives it, as the tool printed it
    /// except that on Windows its file path has each `\` turned into `/`.
    pub place: Option<String>,
    /// The failure's message, when the output gives it.
    pub message: Option<String>,
    /// Passed after failing, on Jin's one rerun or on the test tool's own retry (nextest's TRY/FLAKY lines,
    /// surefire's `<flakyFailure>`/`<flakyError>`); its place and message are its first failed attempt's, where the
    /// output gives them.
    pub flaky: bool,
}
