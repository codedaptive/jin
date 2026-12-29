// codechi:test zut
use super::*;

#[test]
fn an_unread_record_disputes_only_its_own_code() {
    let serials = std::cell::Cell::new(1);
    let row = |key: &str, outcome: &str, unread: Option<&str>| StoredResult {
        serial: serials.replace(serials.get() + 1), id: format!("{key}-{outcome}"), key: key.into(), outcome: outcome.into(), forgotten: false, made: None,
        time: crate::RecordTime::At(1), unread: unread.map(String::from),
    };
    let versions = Some("unreadable versions");
    for (case, rows, expected) in [
        ("unread error beside a pass", vec![row("a", "pass", None), row("a", "error", versions)], vec!["a"]),
        ("unread pass beside a failure", vec![row("a", "fail", None), row("a", "pass", versions)], vec!["a"]),
        ("two unread records", vec![row("a", "pass", versions), row("a", "error", versions)], vec!["a"]),
        ("another code", vec![row("a", "pass", None), row("b", "error", versions)], vec![]),
        ("unread skip", vec![row("a", "pass", None), row("a", "skipped", versions)], vec![]),
        ("unknown flag", vec![row("a", "pass", None), row("a", "error", Some("unreadable forgotten flag"))], vec![]),
    ] {
        let answer = unread_disputes(&RunnerKinds::new(), "a", &rows, &|_| Ok::<_, std::convert::Infallible>(Ok(None))).unwrap();
        assert_eq!(answer.into_iter().map(String::as_str).collect::<Vec<_>>(), expected, "{case}");
    }
}
