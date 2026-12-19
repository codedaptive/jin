// codechi:test zut
use super::*;

#[test]
fn removes_only_expired_results_and_unused_codes() {
    let normal = [1, 2, 3, 4, 5, 6];
    let pass = ("p", "a", "pass", false);
    let fail = ("f", "a", "fail", false);
    let newer = ("n", "f", "pass", false);
    let error = ("e", "a", "error", false);
    let forgotten = ("x", "a", "error", true);
    let set = |ids: Vec<&str>| ids.into_iter().map(String::from).collect::<BTreeSet<_>>();
    for (case, times, rows, held, ids, keys) in [
        ("oldest", normal, vec![pass, newer], vec![], vec!["p"], vec!["a"]),
        ("pass and skip", normal, vec![pass, ("s", "a", SKIPPED, false)], vec![], vec!["p", "s"], vec!["a"]),
        ("legacy tie", [1, 6, 3, 4, 5, 6], vec![pass], vec![], vec![], vec![]),
        ("boundary tie", [2, 2, 3, 4, 5, 6], vec![pass], vec![], vec![], vec![]),
        ("open failure", normal, vec![fail], vec![], vec![], vec![]),
        ("resolved", normal, vec![fail, newer], vec![], vec!["f"], vec!["a"]),
        ("recent", normal, vec![("r", "b", "fail", false), newer], vec![], vec![], vec!["a"]),
        ("error", normal, vec![error, newer], vec![], vec![], vec![]),
        ("forgotten", normal, vec![forgotten], vec![], vec!["x"], vec!["a"]),
        ("dispute", normal, vec![fail, pass, forgotten, newer], vec![], vec![], vec![]),
        ("held", normal, vec![pass, forgotten], vec!["p"], vec!["x"], vec![]),
        ("forgotten pass", normal, vec![fail, ("n", "f", "pass", true)], vec![], vec![], vec![]),
        ("no registration", normal, vec![("u", "z", "pass", false)], vec![], vec!["u"], vec!["a", "z"]),
    ] {
        let codes = ["a", "b", "c", "d", "e", "f"].map(String::from);
        let results: Vec<_> = rows.into_iter()
            .map(|(id, key, outcome, forgotten)| (id.into(), key.into(), outcome.into(), forgotten))
            .collect();
        assert_eq!(
            to_remove(&codes.into_iter().zip(times).collect::<Vec<_>>(), &results, &set(held)),
            (set(ids), set(keys)),
            "{case}"
        );
    }
}
