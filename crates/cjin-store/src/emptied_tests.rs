// codechi:test zut
use super::*;

#[test]
fn empties_all_but_the_newest_pass_and_skip_by_time() {
    let row = |id: &str, key: &str, outcome: &str, forgotten, time| StoredResult {
        id: id.into(), key: key.into(), outcome: outcome.into(), forgotten, made: None, time,
    };
    for (case, rows, failing, expected) in [
        ("older pass", vec![row("p1", "a", "pass", false, 1), row("p3", "c", "pass", false, 3)], vec![], vec!["p1"]),
        ("older pass on the same code", vec![row("p1", "c", "pass", false, 1), row("p2", "c", "pass", false, 2)], vec![], vec!["p1"]),
        ("a tie at the newest time keeps both", vec![row("p1", "a", "pass", false, 1), row("p2", "b", "pass", false, 2), row("p3", "c", "pass", false, 2)], vec![], vec!["p1"]),
        ("pass on a failing code", vec![row("p1", "a", "pass", false, 1), row("p3", "c", "pass", false, 3)], vec!["a"], vec![]),
        ("a forgotten pass is never the newest", vec![row("p1", "a", "pass", false, 1), row("x3", "c", "pass", true, 3)], vec![], vec!["x3"]),
        ("older skip", vec![row("s1", "a", "skipped", false, 1), row("s2", "a", "skipped", false, 2)], vec![], vec!["s1"]),
        ("a skip tie keeps both", vec![row("s1", "a", "skipped", false, 2), row("s2", "b", "skipped", false, 2)], vec![], vec![]),
        ("failure and error", vec![row("f1", "a", "fail", false, 1), row("e2", "b", "error", false, 2), row("p3", "c", "pass", false, 3)], vec![], vec![]),
    ] {
        let kept: Vec<_> = rows.iter().collect();
        let failing: Vec<String> = failing.into_iter().map(String::from).collect();
        let answer = emptied(&kept, &failing.iter().collect());
        assert_eq!(answer, expected.into_iter().map(String::from).collect::<BTreeSet<_>>(), "{case}");
    }
}
