// codechi:test zut
use crate::{Forgetting, SavedRun, SKIPPED};

#[test]
fn forgets() {
    let run = |test, key, outcome| SavedRun {
        test, outcome, key, rows: &[], duration_ms: 0, platform: "", output: "", caller: "", group: None,
    };
    let kept = ["kept".into()];
    let all = Forgetting::all();
    let passes = Forgetting::passes();
    let skipped = Forgetting::replacing(&[run("a", "k", "pass"), run("a", "k", SKIPPED), run("b", "k", "pass")], "a", "k", &kept);
    let passed = Forgetting::replacing(&[run("a", "k", SKIPPED), run("a", "k", "pass")], "a", "k", &kept);
    let other = Forgetting::replacing(&[run("b", "k", SKIPPED)], "a", "k", &[]);
    let legacy = Forgetting::replacing(&[SavedRun { output: "the test was skipped when run", ..run("a", "k", "error") }], "a", "k", &[]);
    let errored = Forgetting::replacing(&[SavedRun { output: "boom", ..run("a", "k", "error") }], "a", "k", &[]);
    let skip_k1 = Forgetting::replacing(&[run("a", "k1", SKIPPED), run("a", "k2", "pass")], "a", "k1", &[]);
    let pass_k2 = Forgetting::replacing(&[run("a", "k1", SKIPPED), run("a", "k2", "pass")], "a", "k2", &[]);
    let pass_k1 = Forgetting::replacing(&[run("a", "k1", "pass"), run("a", "k2", SKIPPED)], "a", "k1", &[]);
    let missing_k1 = Forgetting::replacing(&[run("a", "k2", SKIPPED)], "a", "k1", &[]);
    for (policy, expected) in [(all, true), (passes, false), (skipped, false), (other, false)] {
        assert_eq!(policy.leaves_unread(), expected, "{policy:?}");
    }
    for (policy, id, outcome, expected) in [
        (all, "old", "pass", true),
        (all, "old", "fail", true),
        (all, "old", "error", true),
        (all, "old", SKIPPED, true),
        (passes, "old", "pass", true),
        (passes, "old", "fail", false),
        (passes, "old", "error", false),
        (passes, "old", SKIPPED, false),
        (passes, "kept", "pass", true),
        (passed, "kept", "fail", false),
        (skipped, "kept", "pass", false),
        (skipped, "old", "pass", true),
        (skipped, "old", "fail", false),
        (skipped, "old", "error", false),
        (skipped, "old", SKIPPED, false),
        (other, "old", "fail", true),
        (passed, "old", "fail", true),
        (legacy, "old", "pass", true),
        (legacy, "old", "fail", false),
        (errored, "old", "fail", true),
        (skip_k1, "old", "pass", true),
        (skip_k1, "old", "fail", false),
        (pass_k2, "old", "fail", true),
        (pass_k1, "old", "fail", true),
        (missing_k1, "old", "fail", true),
    ] {
        assert_eq!(policy.forgets(id, outcome), expected, "{policy:?} {id} {outcome}");
    }
}
