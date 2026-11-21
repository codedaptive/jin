use serde_json::json;

use super::Verdict;

const NAMES: [(Verdict, &str); 6] = [
    (Verdict::Proven, "proven"),
    (Verdict::Failed, "failed"),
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
