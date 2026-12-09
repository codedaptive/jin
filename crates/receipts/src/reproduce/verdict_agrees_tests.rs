use super::verdict_agrees;
use crate::receipt::Verdict;

#[test]
fn a_pass_agrees_with_a_pass_and_failed_only_with_failed() {
    let rows = [
        ("proven, proven", Verdict::Proven, Verdict::Proven, true),
        ("failed, failed", Verdict::Failed, Verdict::Failed, true),
        ("proven, failed", Verdict::Proven, Verdict::Failed, false),
        ("failed, proven", Verdict::Failed, Verdict::Proven, false),
        ("hung, hung", Verdict::Hung, Verdict::Hung, false),
        ("broken, broken", Verdict::Broken, Verdict::Broken, false),
        ("proven, flaky", Verdict::Proven, Verdict::Flaky, true),
        ("flaky, proven", Verdict::Flaky, Verdict::Proven, true),
        ("flaky, flaky", Verdict::Flaky, Verdict::Flaky, true),
        ("flaky, failed", Verdict::Flaky, Verdict::Failed, false),
        ("failed, flaky", Verdict::Failed, Verdict::Flaky, false),
    ];
    for (case, first, second, agrees) in rows {
        assert_eq!(verdict_agrees(first, second), agrees, "{case}");
    }
}
