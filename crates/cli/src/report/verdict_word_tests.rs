use super::{verdict_word, Verdict};
use receipts::Verdict as R;

#[test]
fn each_verdict_has_its_word() {
    assert_eq!(verdict_word(Verdict::Receipt(R::Proven)), "proven");
    assert_eq!(verdict_word(Verdict::Receipt(R::Failed)), "failed");
    assert_eq!(verdict_word(Verdict::Receipt(R::NoTests)), "no tests");
    assert_eq!(verdict_word(Verdict::Receipt(R::Hung)), "hung");
    assert_eq!(verdict_word(Verdict::Receipt(R::Broken)), "broken");
    assert_eq!(verdict_word(Verdict::Receipt(R::NotAvailable)), "not available");
    assert_eq!(verdict_word(Verdict::Disputed), "disputed");
    assert_eq!(verdict_word(Verdict::Unproven), "unproven");
}
