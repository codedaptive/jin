// codechi:test zut
use crate::{Forgetting, SavedRun, SKIPPED};

#[test]
fn forgets() {
    let run = |test, outcome| SavedRun {
        test, outcome, key: "k", rows: &[], duration_ms: 0, platform: "", output: "", caller: "", group: None,
    };
    let kept = ["kept".into()];
    let all = Forgetting::all();
    let passes = Forgetting::passes();
    let skipped = Forgetting::replacing(&[run("a", "pass"), run("a", SKIPPED), run("b", "pass")], "a", &kept);
    let passed = Forgetting::replacing(&[run("a", SKIPPED), run("a", "pass")], "a", &kept);
    let other = Forgetting::replacing(&[run("b", SKIPPED)], "a", &[]);
    let legacy = Forgetting::replacing(&[SavedRun { output: "the test was skipped when run", ..run("a", "error") }], "a", &[]);
    let errored = Forgetting::replacing(&[SavedRun { output: "boom", ..run("a", "error") }], "a", &[]);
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
    ] {
        assert_eq!(policy.forgets(id, outcome), expected, "{policy:?} {id} {outcome}");
    }
}
