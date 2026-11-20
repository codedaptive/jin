use super::Verdict;

#[test]
fn each_verdict_has_its_spec_name() {
    let cases = [
        (Verdict::Proven, "proven"),
        (Verdict::Failed, "failed"),
        (Verdict::NoTests, "no tests"),
        (Verdict::Hung, "hung"),
        (Verdict::Broken { reason: "No space left on device".to_string() }, "broken"),
        (Verdict::NotAvailable { tool: "cargo".to_string() }, "not available"),
    ];
    for (verdict, label) in cases {
        assert_eq!(verdict.label(), label, "{verdict:?}");
    }
}
