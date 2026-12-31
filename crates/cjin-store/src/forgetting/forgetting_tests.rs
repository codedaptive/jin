// codechi:test zut
use crate::{Forgetting, RunnerKinds, SavedRun, SKIPPED};

#[test]
fn forgets() {
    let run = |test, key, outcome| SavedRun {
        test, outcome, key, rows: &[], duration_ms: Some(0), platform: "", output: "", caller: "", group: None, reason: None,
    };
    let kept = ["kept".into()];
    let all = Forgetting::all();
    let every = Forgetting::every();
    let empty = RunnerKinds::new();
    let kinds = RunnerKinds::from([("sw".into(), "swift".into())]);
    let skipped = Forgetting::replacing(&empty, &[run("a", "k", "pass"), run("a", "k", SKIPPED), run("b", "k", "pass")], "a", "k", &kept);
    let passed = Forgetting::replacing(&empty, &[run("a", "k", SKIPPED), run("a", "k", "pass")], "a", "k", &kept);
    let other = Forgetting::replacing(&empty, &[run("b", "k", SKIPPED)], "a", "k", &[]);
    let swift = [SavedRun { output: "the test was skipped when run, so it proves nothing", ..run("sw:a", "k", "error") }];
    let legacy = Forgetting::replacing(&kinds, &swift, "sw:a", "k", &[]);
    let undeclared = Forgetting::replacing(&empty, &swift, "sw:a", "k", &[]);
    let cut = format!("{:x<32768}{}{}", swift[0].output, cjin_rows::cut_marker(5), "x".repeat(32_768));
    let truncated = Forgetting::replacing(&kinds, &[SavedRun { output: &cut, ..run("sw:a", "k", "error") }], "sw:a", "k", &[]);
    let errored = Forgetting::replacing(&empty, &[SavedRun { output: "boom", ..run("a", "k", "error") }], "a", "k", &[]);
    let skip_k1 = Forgetting::replacing(&empty, &[run("a", "k1", SKIPPED), run("a", "k2", "pass")], "a", "k1", &[]);
    let pass_k2 = Forgetting::replacing(&empty, &[run("a", "k1", SKIPPED), run("a", "k2", "pass")], "a", "k2", &[]);
    let pass_k1 = Forgetting::replacing(&empty, &[run("a", "k1", "pass"), run("a", "k2", SKIPPED)], "a", "k1", &[]);
    let missing_k1 = Forgetting::replacing(&empty, &[run("a", "k2", SKIPPED)], "a", "k1", &[]);
    for (policy, expected) in [(all, true), (every, false), (skipped, false), (other, false)] {
        assert_eq!(policy.leaves_unread(), expected, "{policy:?}");
    }
    for (policy, id, outcome, expected) in [
        (all, "old", Some("pass"), true),
        (all, "old", Some("fail"), true),
        (all, "old", Some("error"), true),
        (all, "old", Some(SKIPPED), true),
        (every, "old", Some("pass"), true),
        (every, "old", Some("fail"), true),
        (every, "old", Some("error"), true),
        (every, "old", Some(SKIPPED), true),
        (every, "kept", Some("pass"), true),
        (passed, "kept", Some("fail"), false),
        (skipped, "kept", Some("pass"), false),
        (skipped, "old", Some("pass"), true),
        (skipped, "old", Some("fail"), false),
        (skipped, "old", Some("error"), false),
        (skipped, "old", Some(SKIPPED), false),
        (other, "old", Some("fail"), true),
        (passed, "old", Some("fail"), true),
        (legacy, "old", Some("pass"), true),
        (legacy, "old", Some("fail"), false),
        (truncated, "old", Some("fail"), false),
        (undeclared, "old", Some("fail"), true),
        (errored, "old", Some("fail"), true),
        (skip_k1, "old", Some("pass"), true),
        (skip_k1, "old", Some("fail"), false),
        (pass_k2, "old", Some("fail"), true),
        (pass_k1, "old", Some("fail"), true),
        (missing_k1, "old", Some("fail"), true),
        (all, "old", None, false),
        (every, "old", None, true),
        (passed, "old", None, true),
        (passed, "kept", None, false),
        (skipped, "old", None, false),
    ] {
        assert_eq!(policy.forgets(id, outcome), expected, "{policy:?} {id} {outcome:?}");
    }
}

#[test]
fn forgets_unkept() {
    let skip = SavedRun {
        test: "a", key: "k", outcome: SKIPPED, rows: &[], duration_ms: Some(0), platform: "", output: "", caller: "", group: None, reason: None,
    };
    for (label, policy, expected) in [
        ("all", Forgetting::all(), [true, true, false]),
        ("every", Forgetting::every(), [true, true, true]),
        ("skip replacement", Forgetting::replacing(&RunnerKinds::new(), &[skip], "a", "k", &[]), [true, false, false]),
    ] {
        for (outcome, forget) in [Some("pass"), Some("fail"), None].into_iter().zip(expected) {
            assert_eq!(policy.forgets_unkept(outcome), forget, "{label}: {outcome:?}");
        }
    }
}
