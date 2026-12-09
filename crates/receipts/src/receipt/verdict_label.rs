use super::Verdict;

/// The verdict's name as spec s9 writes it and its JSON holds it: "proven", "failed", "flaky", "no tests", "hung",
/// "broken" or "not available".
pub fn verdict_label(verdict: Verdict) -> &'static str {
    match verdict {
        Verdict::Proven => "proven",
        Verdict::Failed => "failed",
        Verdict::Flaky => "flaky",
        Verdict::NoTests => "no tests",
        Verdict::Hung => "hung",
        Verdict::Broken => "broken",
        Verdict::NotAvailable => "not available",
    }
}
