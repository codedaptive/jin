/// `ccjin status`'s options: the checks it selects and how it answers.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct StatusArgs {
    /// Check ids or paths named on the line; empty selects every check.
    pub selectors: Vec<String>,
    pub json: bool,
    /// Select checks by this level label.
    pub level: Option<String>,
    /// `--max-age <time>`, in milliseconds: a fresh check's receipt counts when no older than this.
    pub max_age_ms: Option<u64>,
    /// `--anywhere`: count a receipt from any platform and tool versions.
    pub anywhere: bool,
    /// `--flaky-ok`: a `flaky` check counts as proven (spec s9).
    pub flaky_ok: bool,
}
