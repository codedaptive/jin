/// What one run says about the code it ran against (spec s9). These are the verdicts a runner can give;
/// `disputed` and `unproven` come from comparing receipts, which is not a runner's work.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Verdict {
    /// The check ran to its end and passed. For a test check, at least one test ran; for a `command`, the exit
    /// code was 0.
    Proven,
    /// The check ran to its end and failed. This says something about the code.
    Failed,
    /// The run ended well and ran no test. A run of only skipped tests is this.
    NoTests,
    /// No output and almost no CPU for a whole window, or the run passed the check's own limit; it was stopped.
    Hung,
    /// The run says nothing about the code as it stands: no disk space, a dependency that would not resolve, a
    /// build folder held by another build, a run killed by something else, results that could not be read.
    Broken {
        /// What broke the run, in words a person can act on.
        reason: String,
    },
    /// The runner or a tool the check needs is not installed.
    NotAvailable {
        /// The missing tool.
        tool: String,
    },
}
