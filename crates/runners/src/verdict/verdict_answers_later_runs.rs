use super::Verdict;

impl Verdict {
    /// Whether a receipt with this verdict may answer a later run of unchanged code (spec s9): only a run that
    /// went to its end and said something about the code, `proven` or `failed`, does.
    pub fn answers_later_runs(&self) -> bool {
        matches!(self, Verdict::Proven | Verdict::Failed)
    }
}
