use serde_json::json;

use super::fixture_receipt::{fixture_receipt, FIXTURE_ID};
use super::{receipt_id, Receipt, Verdict};

const NAMES: [(Verdict, &str); 7] = [
    (Verdict::Proven, "proven"),
    (Verdict::Failed, "failed"),
    (Verdict::Flaky, "flaky"),
    (Verdict::NoTests, "no tests"),
    (Verdict::Hung, "hung"),
    (Verdict::Broken, "broken"),
    (Verdict::NotAvailable, "not available"),
];

#[test]
fn each_verdict_is_written_by_its_spec_name() {
    for (verdict, name) in NAMES {
        assert_eq!(serde_json::to_value(verdict).unwrap(), json!(name));
    }
}

#[test]
fn each_spec_name_reads_back_as_its_verdict() {
    for (verdict, name) in NAMES {
        assert_eq!(serde_json::from_value::<Verdict>(json!(name)).unwrap(), verdict);
    }
}

#[test]
fn an_unknown_name_is_refused() {
    assert!(serde_json::from_value::<Verdict>(json!("NoTests")).is_err());
}

#[test]
fn a_flaky_receipt_is_written_flaky_and_reads_back_whole() {
    let mut receipt = fixture_receipt();
    receipt.outcome.verdict = Verdict::Flaky;
    let text = serde_json::to_string(&receipt).unwrap();
    assert!(text.contains(r#""verdict":"flaky""#), "{text}");
    assert_eq!(serde_json::from_str::<Receipt>(&text).unwrap(), receipt);
    // The verdict is part of the text the id hashes; the fixture's own id (FIXTURE_ID) is pinned in receipt_id_tests.
    assert_ne!(receipt_id(&receipt), FIXTURE_ID);
}
