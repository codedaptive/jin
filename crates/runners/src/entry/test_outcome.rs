/// How one test ended in a run.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TestOutcome {
    /// The test ran and passed.
    Passed,
    /// The test ran and failed.
    Failed,
    /// The test did not run: ignored, skipped or todo, whatever the tool calls it.
    Skipped,
}
