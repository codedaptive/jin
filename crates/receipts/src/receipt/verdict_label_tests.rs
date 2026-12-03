use super::{verdict_label, Verdict};

#[test]
fn each_label_is_the_spec_name_and_the_json_name() {
    let expected = [
        (Verdict::Proven, "proven"),
        (Verdict::Failed, "failed"),
        (Verdict::Flaky, "flaky"),
        (Verdict::NoTests, "no tests"),
        (Verdict::Hung, "hung"),
        (Verdict::Broken, "broken"),
        (Verdict::NotAvailable, "not available"),
    ];
    for (verdict, name) in expected {
        assert_eq!(verdict_label(verdict), name, "{verdict:?}");
        let json = serde_json::to_value(verdict).unwrap();
        assert_eq!(json.as_str(), Some(verdict_label(verdict)), "{verdict:?}");
    }
}
