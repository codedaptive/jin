use super::{verdict_word, Verdict};

#[test]
fn each_verdict_has_its_word() {
    assert_eq!(verdict_word(Verdict::Proven), "proven");
    assert_eq!(verdict_word(Verdict::Failed), "failed");
    assert_eq!(verdict_word(Verdict::NoTests), "no tests");
    assert_eq!(verdict_word(Verdict::Hung), "hung");
    assert_eq!(verdict_word(Verdict::Broken), "broken");
    assert_eq!(verdict_word(Verdict::NotAvailable), "not available");
    assert_eq!(verdict_word(Verdict::Unproven), "unproven");
}
