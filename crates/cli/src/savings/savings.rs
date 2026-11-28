/// The tokens-saved count of one `ccjin run` call (spec s16): the raw output of its runs against what ccjin printed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Savings {
    /// K: runs made plus receipts that answered.
    pub runs: u64,
    /// Runs this call made.
    pub runs_made: u64,
    /// Checks a receipt answered, with nothing run.
    pub runs_answered: u64,
    /// Characters of the raw output of all K runs.
    pub baseline_chars: u64,
    /// Characters of what ccjin printed.
    pub output_chars: u64,
    /// B: tokens of the raw output.
    pub baseline_tokens: u64,
    /// X: tokens of what ccjin printed.
    pub output_tokens: u64,
    /// N: B - X, never below 0.
    pub tokens_saved: u64,
    /// P: N * 100 / B, rounded down; 0 when B is 0.
    pub percent: u64,
    /// Wall seconds of the receipted runs that answered instead of running again: the union of their measured
    /// walls, so runs that overlapped count once, rounded half up to whole seconds; a wall not measured counts nothing.
    pub seconds_saved: u64,
}
