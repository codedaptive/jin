//! report_verdict: a receipt's verdict as tn's report names it.
use crate::report::Verdict;

/// The report's verdict for a receipt's verdict, one to one. A receipt never holds `Unproven`: that is tn's word
/// for a check no receipt answers.
pub fn report_verdict(verdict: receipts::Verdict) -> Verdict {
    match verdict {
        receipts::Verdict::Proven => Verdict::Proven,
        receipts::Verdict::Failed => Verdict::Failed,
        receipts::Verdict::NoTests => Verdict::NoTests,
        receipts::Verdict::Hung => Verdict::Hung,
        receipts::Verdict::Broken => Verdict::Broken,
        receipts::Verdict::NotAvailable => Verdict::NotAvailable,
    }
}
