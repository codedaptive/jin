use super::Verdict;

impl Verdict {
    /// The verdict's name as reports print it (spec s9's table).
    pub fn label(&self) -> &'static str {
        match self {
            Verdict::Proven => "proven",
            Verdict::Failed => "failed",
            Verdict::NoTests => "no tests",
            Verdict::Hung => "hung",
            Verdict::Broken { .. } => "broken",
            Verdict::NotAvailable { .. } => "not available",
        }
    }
}
