// codechi:test zut
use super::*;
use crate::RecordTime::{self, At, Unreadable};
use crate::UNREADABLE_KEY;

#[test]
fn only_the_newest_results_that_fail_or_are_disputed_are_named() {
    let serials = std::cell::Cell::new(1);
    let row = |id: &str, outcome: &str, forgotten, time: RecordTime, disputed| (StoredResult {
        serial: serials.replace(serials.get() + 1), id: id.into(), key: "a".into(), outcome: outcome.into(), forgotten, made: None, time, unread: None,
    }, disputed);
    let keyless = |id: &str, outcome: &str, time| (StoredResult {
        key: String::new(), unread: Some(UNREADABLE_KEY.into()), ..row(id, outcome, false, time, false).0
    }, false);
    let unknown = |id: &str, outcome: &str, time| (StoredResult {
        unread: Some(crate::UNREADABLE_FORGOTTEN.into()), ..row(id, outcome, false, time, false).0
    }, false);
    let mut failures = Vec::new();
    for (case, rows, expected) in [
        ("unknown pass over a known failure", vec![row("f", "fail", false, At(1), false), unknown("u", "pass", At(2))], vec!["f"]),
        ("older failure", vec![row("f", "fail", false, At(1), false), row("p", "pass", false, At(2), false)], vec![]),
        ("newest failure alone", vec![row("e", "error", false, At(1), false), row("f", "fail", false, At(2), false)], vec!["f"]),
        ("tie", vec![row("e", "error", false, At(2), false), row("f", "fail", false, At(2), false), row("p", "pass", false, At(2), false)], vec!["e", "f"]),
        ("disputed pass", vec![row("p", "pass", false, At(2), true)], vec!["p"]),
        ("newer skips", vec![row("f", "fail", false, At(1), false), row("s", "skipped", false, At(2), false), row("legacy", "error", false, At(3), false)], vec!["f"]),
        ("newer cleared", vec![row("f", "fail", false, At(1), false), row("x", "error", true, At(2), false)], vec!["f"]),
        ("unreadable time is newest", vec![row("f", "fail", false, Unreadable, false), row("p", "pass", false, At(i64::MAX), false)], vec!["f"]),
        ("keyless error newest", vec![row("p", "pass", false, At(1), false), keyless("u", "error", At(2))], vec!["u"]),
        ("keyless pass newest", vec![row("f", "fail", false, At(1), false), keyless("u", "pass", At(2))], vec![]),
        ("disputed keyless pass newest", vec![row("f", "fail", false, At(1), false), {
            let mut disputed = keyless("u", "pass", At(2));
            disputed.1 = true;
            disputed
        }], vec!["u"]),
        ("two records without an id", vec![row("", "error", false, At(1), false), row("p", "pass", false, At(2), false), row("", "error", false, At(3), false)], vec![""]),
        ("keyless error older than a failure", vec![keyless("u", "error", At(1)), row("f", "fail", false, At(2), false)], vec!["f"]),
    ] {
        let answer = newest_failures(&RunnerKinds::new(), "a", rows.iter().map(|(r, disputed)| (r, *disputed)), &|serial| {
            let legacy = rows.iter().any(|(r, _)| r.serial == serial && r.id == "legacy");
            Ok::<_, std::convert::Infallible>(Ok(legacy.then(|| "the runner did not run exactly one test: 1 skipped".into())))
        }).unwrap();
        let named: Vec<_> = rows.iter().map(|(r, _)| r).filter(|r| answer.contains(&std::ptr::from_ref(*r))).map(|r| r.id.as_str()).collect();
        if named != expected {
            failures.push(format!("{case}: got {named:?}, expected {expected:?}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
