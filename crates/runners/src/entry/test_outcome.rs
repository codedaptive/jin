/// How one test ended in a run.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TestOutcome {
    /// The test ran and passed.
    Passed,
    /// The test ran and failed.
    Failed,
    /// The tool reports the test as skipped: ignored, skipped or todo, whatever it calls it. An expected failure
    /// (pytest's xfail) is one too: it ran, but neither passed nor failed.
    Skipped,
}
