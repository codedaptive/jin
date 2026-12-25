// codechi:test zut
use super::*;
use crate::RecordTime::{self, At, Unreadable};

#[test]
fn only_the_newest_results_that_fail_or_are_disputed_are_named() {
    let row = |id: &str, outcome: &str, forgotten, time: RecordTime, disputed| (StoredResult {
        id: id.into(), key: "a".into(), outcome: outcome.into(), forgotten, made: None, time, unread: None,
    }, disputed);
    for (case, rows, expected) in [
        ("older failure", vec![row("f", "fail", false, At(1), false), row("p", "pass", false, At(2), false)], vec![]),
        ("newest failure alone", vec![row("e", "error", false, At(1), false), row("f", "fail", false, At(2), false)], vec!["f"]),
        ("tie", vec![row("e", "error", false, At(2), false), row("f", "fail", false, At(2), false), row("p", "pass", false, At(2), false)], vec!["e", "f"]),
        ("disputed pass", vec![row("p", "pass", false, At(2), true)], vec!["p"]),
        ("newer skips", vec![row("f", "fail", false, At(1), false), row("s", "skipped", false, At(2), false), row("legacy", "error", false, At(3), false)], vec!["f"]),
        ("newer cleared", vec![row("f", "fail", false, At(1), false), row("x", "error", true, At(2), false)], vec!["f"]),
        ("unreadable time is newest", vec![row("f", "fail", false, Unreadable, false), row("p", "pass", false, At(i64::MAX), false)], vec!["f"]),
    ] {
        let answer = newest_failures(rows.iter().map(|(r, disputed)| (r, *disputed)), &|id| {
            Ok::<_, std::convert::Infallible>(Ok((id == "legacy").then(|| "the test was skipped when run".into())))
        }).unwrap();
        assert_eq!(answer.into_iter().map(String::as_str).collect::<Vec<_>>(), expected, "{case}");
    }
}
