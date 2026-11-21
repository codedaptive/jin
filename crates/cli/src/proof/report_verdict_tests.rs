use super::report_verdict;
use crate::report::Verdict;

#[test]
fn report_verdict_maps_each_verdict_to_its_namesake() {
    let rows = [
        (receipts::Verdict::Proven, Verdict::Proven),
        (receipts::Verdict::Failed, Verdict::Failed),
        (receipts::Verdict::NoTests, Verdict::NoTests),
        (receipts::Verdict::Hung, Verdict::Hung),
        (receipts::Verdict::Broken, Verdict::Broken),
        (receipts::Verdict::NotAvailable, Verdict::NotAvailable),
    ];
    for (given, expected) in rows {
        assert_eq!(report_verdict(given), expected, "{given:?}");
    }
}
