// codechi:test zut
use super::{Finding, State};

fn feedback<'a>(kind: &'a str, tests: &'a [String], message: &str) -> Finding<'a> {
    Finding::Feedback { kind, tests, message: message.into() }
}

fn event<'a>(kind: &'a str, message: &str) -> Finding<'a> {
    Finding::Event { kind, test: "t", files: Vec::new(), message: message.into() }
}

#[test]
fn push_findings() {
    let a = ["a".to_string()];
    let b = ["b".to_string()];
    for (name, calls, expected) in [
        (
            "identical feedback is pushed again",
            vec![vec![feedback("slow", &a, "first")], vec![feedback("slow", &a, "first")]],
            vec![("slow", "first", Some(vec!["a"]), 2)],
        ),
        (
            "identical feedback moves to the end",
            vec![
                vec![feedback("slow", &a, "first"), feedback("slow", &b, "other tests")],
                vec![feedback("slow", &a, "first")],
            ],
            vec![("slow", "other tests", Some(vec!["b"]), 2), ("slow", "first", Some(vec!["a"]), 3)],
        ),
        (
            "a newer feedback replaces the one for its kind and tests",
            vec![vec![feedback("slow", &a, "first")], vec![feedback("slow", &a, "second")]],
            vec![("slow", "second", Some(vec!["a"]), 2)],
        ),
        (
            "feedback for other tests or another kind survives",
            vec![vec![
                feedback("slow", &a, "first"),
                feedback("slow", &b, "other tests"),
                feedback("late", &a, "other kind"),
                feedback("slow", &a, "second"),
            ]],
            vec![
                ("slow", "other tests", Some(vec!["b"]), 2),
                ("late", "other kind", Some(vec!["a"]), 3),
                ("slow", "second", Some(vec!["a"]), 4),
            ],
        ),
        (
            "events append and outlive feedback of their kind",
            vec![
                vec![event("slow", "ran"), event("slow", "ran")],
                vec![feedback("slow", &a, "first"), feedback("slow", &a, "second")],
            ],
            vec![("slow", "ran", None, 1), ("slow", "ran", None, 2), ("slow", "second", Some(vec!["a"]), 4)],
        ),
    ] {
        let mut state = State::default();
        for findings in &calls {
            let before = state.clone();
            super::push_findings(&mut state, findings);
            assert!(state != before, "{name}");
        }
        assert_eq!(
            state.findings.iter()
                .map(|(kind, message, tests, key)| {
                    let tests = tests.as_ref().map(|t| t.iter().map(String::as_str).collect::<Vec<_>>());
                    (kind.as_str(), message.as_str(), tests, key.1)
                })
                .collect::<Vec<_>>(),
            expected,
            "{name}"
        );
    }
}
