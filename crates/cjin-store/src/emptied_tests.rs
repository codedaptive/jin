// codechi:test zut
use super::*;
use crate::RecordTime::{At, Unreadable};

#[test]
fn empties_all_but_the_newest_pass_and_skip_by_time() {
    let serials = std::cell::Cell::new(1);
    let row = |id: &str, key: &str, outcome: &str, forgotten, time| StoredResult {
        serial: serials.replace(serials.get() + 1), id: id.into(), key: key.into(), outcome: outcome.into(), forgotten, made: None, time, unread: None,
    };
    for (case, rows, failing, expected) in [
        ("older pass", vec![row("p1", "a", "pass", false, At(1)), row("p3", "c", "pass", false, At(3))], vec![], vec!["p1"]),
        ("older pass on the same code", vec![row("p1", "c", "pass", false, At(1)), row("p2", "c", "pass", false, At(2))], vec![], vec!["p1"]),
        ("a tie at the newest time keeps both", vec![row("p1", "a", "pass", false, At(1)), row("p2", "b", "pass", false, At(2)), row("p3", "c", "pass", false, At(2))], vec![], vec!["p1"]),
        ("pass on a failing code", vec![row("p1", "a", "pass", false, At(1)), row("p3", "c", "pass", false, At(3))], vec!["a"], vec![]),
        ("a forgotten pass is never the newest", vec![row("p1", "a", "pass", false, At(1)), row("x3", "c", "pass", true, At(3))], vec![], vec!["x3"]),
        ("older skip", vec![row("s1", "a", "skipped", false, At(1)), row("s2", "a", "skipped", false, At(2))], vec![], vec!["s1"]),
        ("a skip tie keeps both", vec![row("s1", "a", "skipped", false, At(2)), row("s2", "b", "skipped", false, At(2))], vec![], vec![]),
        ("failure and error", vec![row("f1", "a", "fail", false, At(1)), row("e2", "b", "error", false, At(2)), row("p3", "c", "pass", false, At(3))], vec![], vec![]),
        ("unreadable newest pass", vec![row("p1", "a", "pass", false, At(i64::MAX)), row("p2", "b", "pass", false, Unreadable)], vec![], vec!["p1"]),
        ("unreadable pass tie", vec![row("p1", "a", "pass", false, Unreadable), row("p2", "b", "pass", false, Unreadable)], vec![], vec![]),
        ("unreadable newest skip", vec![row("s1", "a", "skipped", false, At(i64::MAX)), row("s2", "b", "skipped", false, Unreadable)], vec![], vec!["s1"]),
    ] {
        let kept: Vec<_> = rows.iter().collect();
        let failing: Vec<String> = failing.into_iter().map(String::from).collect();
        let answer = emptied(&kept, &failing.iter().collect(), |r| r.time);
        let expected: BTreeSet<i64> = expected.into_iter()
            .map(|id| rows.iter().find(|row| row.id == id).unwrap().serial).collect();
        assert_eq!(answer, expected, "{case}");
    }
}
