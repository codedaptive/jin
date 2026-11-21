use super::verdict_agrees;
use crate::receipt::Verdict;

#[test]
fn only_a_proven_or_failed_verdict_repeated_agrees() {
    let rows = [
        ("proven, proven", Verdict::Proven, Verdict::Proven, true),
        ("failed, failed", Verdict::Failed, Verdict::Failed, true),
        ("proven, failed", Verdict::Proven, Verdict::Failed, false),
        ("failed, proven", Verdict::Failed, Verdict::Proven, false),
        ("hung, hung", Verdict::Hung, Verdict::Hung, false),
        ("broken, broken", Verdict::Broken, Verdict::Broken, false),
    ];
    for (case, first, second, agrees) in rows {
        assert_eq!(verdict_agrees(first, second), agrees, "{case}");
    }
}
