// codechi:test zut
use crate::Refused;

#[test]
fn not_kept_rows() {
    let rows = [
        (
            "stopped source",
            Refused {
                visited: vec!["py:a".into()],
                stopped: Some(("py:a".into(), "stopped".into(), cjin_runner::StopKind::Ended)),
                ..Default::default()
            },
            "py:a", "pytest", true,
        ),
        (
            "swift failed and seen",
            Refused {
                visited: vec!["swift:a".into()],
                failed: vec!["swift:a".into()],
                seen: vec!["swift:a".into()],
                ..Default::default()
            },
            "swift:a", "swift", true,
        ),
        (
            "pytest failed unseen",
            Refused {
                visited: vec!["py:a".into()],
                failed: vec!["py:a".into()],
                ..Default::default()
            },
            "py:a", "pytest", true,
        ),
        (
            "cargo failed and seen",
            Refused {
                visited: vec!["cargo:a".into()],
                failed: vec!["cargo:a".into()],
                seen: vec!["cargo:a".into()],
                ..Default::default()
            },
            "cargo:a", "cargo", false,
        ),
        (
            "visited plain pytest",
            Refused { visited: vec!["py:a".into()], ..Default::default() },
            "py:a", "pytest", false,
        ),
        ("not visited", Refused { ..Default::default() }, "py:a", "pytest", true),
        (
            "unkept root",
            Refused {
                visited: vec!["py:a".into()],
                unkept: vec![("py:a".into(), "reason".into(), vec![])],
                ..Default::default()
            },
            "py:a", "pytest", true,
        ),
        (
            "faulted source",
            Refused {
                visited: vec!["py:a".into()],
                faulted: vec![("py:a".into(), "reason".into())],
                ..Default::default()
            },
            "py:a", "pytest", true,
        ),
        (
            "tracer faulted source",
            Refused {
                visited: vec!["py:a".into()],
                tracer_faulted: vec!["py:a".into()],
                ..Default::default()
            },
            "py:a", "pytest", true,
        ),
        (
            "stopped other source",
            Refused {
                visited: vec!["py:a".into()],
                stopped: Some(("py:b".into(), "stopped".into(), cjin_runner::StopKind::Ended)),
                ..Default::default()
            },
            "py:a", "pytest", false,
        ),
        (
            "other sources failed or faulted",
            Refused {
                visited: vec!["py:a".into()],
                failed: vec!["py:b".into()],
                faulted: vec![("py:b".into(), "reason".into())],
                tracer_faulted: vec!["py:b".into()],
                unkept: vec![("py:ab".into(), "reason".into(), vec![])],
                ..Default::default()
            },
            "py:a", "swift", false,
        ),
    ];
    let mut failures = Vec::new();
    for (name, refused, source, kind, expected) in rows {
        let actual = refused.not_kept(source, kind);
        if actual != expected {
            failures.push(format!("{name}: expected {expected:?}, got {actual:?}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
