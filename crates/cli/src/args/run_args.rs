/// `ccjin run`'s options: the checks it selects, or one ad-hoc command, and how it runs them.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct RunArgs {
    /// Check ids or paths named on the line; empty selects every check.
    pub selectors: Vec<String>,
    /// The words after `--`: one command run with no check file entry.
    pub adhoc: Option<Vec<String>>,
    pub json: bool,
    /// Run only the tests that failed last time on this machine's platform.
    pub failed: bool,
    /// Run even where a receipt would answer.
    pub fresh: bool,
    /// Run in a clean checkout of exactly the code that was hashed.
    pub sealed: bool,
    /// Pass the run's output through as well, for a person watching.
    pub live: bool,
    /// Select checks by this level label.
    pub level: Option<String>,
    /// `--anywhere`: a receipt from any platform and tool versions may answer, its key and build still matching.
    pub anywhere: bool,
    /// `--flaky-ok`: a `flaky` check counts as proven for this call (spec s9).
    pub flaky_ok: bool,
}
