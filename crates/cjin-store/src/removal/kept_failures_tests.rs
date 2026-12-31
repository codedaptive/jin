// codechi:test zut
use super::*;
use crate::RecordTime::{At, Unreadable};

#[test]
fn an_unknown_flag_is_kept_as_the_newest_failure_and_displaces_nothing() {
    let serials = std::cell::Cell::new(1);
    let row = |id: &str, key: &str, outcome: &str, time, unread: Option<&str>| StoredResult {
        serial: serials.replace(serials.get() + 1), id: id.into(), key: key.into(), outcome: outcome.into(), forgotten: false, made: None, time,
        unread: unread.map(String::from),
    };
    let flag = Some("unreadable forgotten flag");
    let versions = Some("unreadable versions");
    let mut failures = Vec::new();
    for (case, rows, disputes, expected) in [
        ("two unknown failures, nothing readable", vec![row("u1", "a", "fail", At(1), flag), row("u2", "a", "fail", At(2), flag)], vec![], vec!["u1", "u2"]),
        ("unknown failure over a known failure and an older pass", vec![row("p", "a", "pass", At(1), None), row("k", "a", "fail", At(2), None), row("u", "a", "fail", At(3), flag)], vec![], vec!["k", "u"]),
        ("two unknown failures over a known failure", vec![row("k", "a", "fail", At(1), None), row("u1", "a", "fail", At(2), flag), row("u2", "a", "fail", At(3), flag)], vec![], vec!["k", "u1", "u2"]),
        ("unreadable outcome", vec![row("u1", "a", "fail", At(1), flag), row("u2", "a", "fail", At(2), flag), row("x", "a", "bogus", At(3), flag)], vec![], vec!["u1", "u2"]),
        ("unknown pass over an unknown failure on its code", vec![row("f", "a", "fail", At(1), flag), row("u", "a", "pass", At(2), flag)], vec![], vec!["f"]),
        ("unknown error over a failure", vec![row("f", "a", "fail", At(1), None), row("u", "b", "error", At(2), flag)], vec![], vec!["f", "u"]),
        ("unknown pass over a failure", vec![row("f", "a", "fail", At(1), None), row("u", "b", "pass", At(2), flag)], vec![], vec!["f"]),
        ("unknown pass over a failure on its code", vec![row("f", "a", "fail", At(1), None), row("u", "a", "pass", At(2), flag)], vec![], vec!["f"]),
        ("unknown error under a pass", vec![row("u", "a", "error", At(1), flag), row("p", "a", "pass", At(2), None)], vec![], vec![]),
        ("unread error over a failure", vec![row("f", "a", "fail", At(1), None), row("u", "b", "error", At(2), versions)], vec![], vec!["u"]),
        ("unread pass on a disputed code", vec![row("f", "a", "fail", At(1), None), row("u", "a", "pass", At(2), versions)], vec!["a"], vec!["u"]),
        ("unreadable time", vec![row("f", "a", "fail", At(1), None), row("u", "b", "error", Unreadable, versions)], vec![], vec!["f"]),
        ("unknown outcome", vec![row("f", "a", "fail", At(1), None), row("u", "b", "bogus", At(2), versions)], vec![], vec!["f"]),
    ] {
        let disputes: Vec<String> = disputes.into_iter().map(String::from).collect();
        let answer = kept_failures(&RunnerKinds::new(), "a", &rows, &disputes.iter().collect(), &|_| Ok::<_, std::convert::Infallible>(Ok(None))).unwrap();
        let named: Vec<_> = rows.iter().filter(|r| answer.contains(&std::ptr::from_ref(*r))).map(|r| r.id.as_str()).collect();
        if named != expected {
            failures.push(format!("{case}: got {named:?}, expected {expected:?}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
