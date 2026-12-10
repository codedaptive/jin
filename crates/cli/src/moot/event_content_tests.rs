use super::{event_content, MootEvent};
use receipts::ScrubContext;

fn event(check: &str, level: Option<&str>, what: &str) -> MootEvent {
    MootEvent { check: check.into(), level: level.map(Into::into), what: what.into() }
}

#[test]
fn event_content_is_one_scrubbed_line_per_event() {
    let scrub = ScrubContext {
        repo_root: "/work/demo".into(),
        host_name: "buildhost42".into(),
        env_values: vec!["s3cr3t-value-xyz".into()],
    };
    let head = "0123456789abcdef0123456789abcdef01234567";
    let rows: Vec<(&str, Vec<MootEvent>, Option<&str>, &str)> = vec![
        ("no events", vec![], Some(head), ""),
        (
            "at the commit in full, a path from the top",
            vec![event("unit", Some("fast"), "flaky: t at /work/demo/src/a.rs:3")],
            Some(head),
            "unit (fast) at 0123456789abcdef0123456789abcdef01234567: flaky: t at src/a.rs:3",
        ),
        (
            "no commit, no level, no host name",
            vec![event("unit", None, "broken: out of memory on buildhost42")],
            None,
            "unit (no level): broken: out of memory on [host]",
        ),
        (
            "one line each, no environment value, no outside path",
            vec![
                event("a", Some("l"), "broken: token s3cr3t-value-xyz leaked"),
                event("b", Some("l"), "hung: /etc/passwd read"),
            ],
            None,
            "a (l): broken: token [env] leaked\nb (l): hung: [path] read",
        ),
    ];
    for (name, events, commit, content) in rows {
        assert_eq!(event_content(&events, commit, &scrub), content, "row: {name}");
    }
}
