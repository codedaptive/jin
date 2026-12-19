// codechi:test zut
use super::*;
use std::cell::Cell;

#[test]
fn tied_newest_codes_do_not_read_output() {
    let called = Cell::new(false);
    let codes = vec![("a".into(), 2), ("b".into(), 2)];
    let results = vec![("r".into(), "a".into(), "error".into(), false)];
    let answer = to_remove(&codes, &results, &BTreeSet::new(), |_| {
        called.set(true);
        Ok::<_, std::convert::Infallible>(Some("boom".into()))
    }).unwrap();
    assert!(!called.get());
    assert_eq!(answer, (BTreeSet::new(), BTreeSet::new()));
}

#[test]
fn removes_only_expired_results_and_unused_codes() {
    let normal = [1, 2, 3, 4, 5, 6];
    let pass = ("p", "a", "pass", false);
    let fail = ("f", "a", "fail", false);
    let newer = ("n", "f", "pass", false);
    let error = ("e", "a", "error", false);
    let forgotten = ("x", "a", "error", true);
    let set = |ids: Vec<&str>| ids.into_iter().map(String::from).collect::<BTreeSet<_>>();
    for (case, times, rows, output, held, ids, keys) in [
        ("oldest", normal, vec![pass, newer], None, vec![], vec!["p"], vec!["a"]),
        ("pass and skip", normal, vec![pass, ("s", "a", SKIPPED, false)], None, vec![], vec!["p", "s"], vec!["a"]),
        ("legacy tie", [1, 6, 3, 4, 5, 6], vec![pass], None, vec![], vec![], vec![]),
        ("boundary tie", [2, 2, 3, 4, 5, 6], vec![pass], None, vec![], vec![], vec![]),
        ("open failure", normal, vec![fail], None, vec![], vec![], vec![]),
        ("resolved", normal, vec![fail, newer], None, vec![], vec!["f"], vec!["a"]),
        ("recent", normal, vec![("r", "b", "fail", false), newer], None, vec![], vec![], vec!["a"]),
        ("error", normal, vec![error, newer], None, vec![], vec![], vec![]),
        ("skip error", normal, vec![("k", "a", "error", false), newer], Some("the test was skipped when run"), vec![], vec!["k"], vec!["a"]),
        ("pytest skip error", normal, vec![("k", "a", "error", false), newer], Some("the runner did not run exactly one test: 1 skipped"), vec![], vec!["k"], vec!["a"]),
        ("real error output", normal, vec![("k", "a", "error", false), newer], Some("boom"), vec![], vec![], vec![]),
        ("forgotten", normal, vec![forgotten], None, vec![], vec!["x"], vec!["a"]),
        ("dispute", normal, vec![fail, pass, forgotten, newer], None, vec![], vec![], vec![]),
        ("held", normal, vec![pass, forgotten], None, vec!["p"], vec!["x"], vec![]),
        ("forgotten pass", normal, vec![fail, ("n", "f", "pass", true)], None, vec![], vec![], vec![]),
        ("no registration", normal, vec![("u", "z", "pass", false)], None, vec![], vec!["u"], vec!["a", "z"]),
    ] {
        let codes = ["a", "b", "c", "d", "e", "f"].map(String::from);
        let results: Vec<_> = rows.into_iter()
            .map(|(id, key, outcome, forgotten)| (id.into(), key.into(), outcome.into(), forgotten))
            .collect();
        let outputs: BTreeMap<_, _> = output.map(|text| ("k", text)).into_iter().collect();
        assert_eq!(
            to_remove(&codes.into_iter().zip(times).collect::<Vec<_>>(), &results, &set(held),
                |id| Ok::<_, std::convert::Infallible>(outputs.get(id).map(|text| (*text).to_string()))).unwrap(),
            (set(ids), set(keys)),
            "{case}"
        );
    }
}
