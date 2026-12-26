// codechi:test zut
use crate::name_stopped_root::name_stopped_root;
use cjin_runner::StopKind;

#[test]
fn name_stopped_root_rows() {
    let rows: [(&str, Option<&str>, Option<(&str, &str)>, &[&str], &[&str]); 5] = [
        ("both some", Some("1:a does not compile"), Some(("py:c", "c was stopped")), &[], &["py:c: c was stopped"]),
        ("gone none", None, Some(("py:c", "c was stopped")), &["py:b: b"], &["py:b: b"]),
        ("stopped none", Some("1:a does not compile"), None, &["py:b: b"], &["py:b: b"]),
        (
            "already present",
            Some("1:a does not compile"),
            Some(("py:c", "c was stopped")),
            &["py:c: c was stopped", "py:b: b"],
            &["py:c: c was stopped", "py:b: b"],
        ),
        (
            "appended after the existing findings",
            Some("1:a does not compile"),
            Some(("py:c", "c was stopped")),
            &["py:b: 1:b does not compile", "a/test_a.py is gone"],
            &["py:b: 1:b does not compile", "a/test_a.py is gone", "py:c: c was stopped"],
        ),
    ];
    for (name, gone, stopped, before, expected) in rows {
        let stopped = stopped.map(|(root, stop)| (root.to_string(), stop.to_string(), StopKind::Ended));
        let mut findings: Vec<String> = before.iter().map(|line| line.to_string()).collect();
        name_stopped_root(gone, stopped.as_ref(), &mut findings);
        assert_eq!(findings, expected, "{name}");
    }
}
