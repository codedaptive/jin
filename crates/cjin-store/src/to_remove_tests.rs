// codechi:test zut
use super::*;

#[test]
fn removes_only_expired_results_and_unused_codes() {
    let normal = [1, 2, 3, 4, 5, 6];
    let tied = [1, 6, 3, 4, 5, 6];
    let pass = ("p", "a", "pass", false, None);
    let fail = ("f", "a", "fail", false, None);
    let error = ("e", "a", "error", false, None);
    let skipped = ("s", "a", "error", false, None);
    let forgotten = ("x", "a", "error", true, None);
    let unreadable_error = ("ue", "a", "error", false, None);
    let unreadable_fail = ("uf", "a", "fail", false, None);
    let old = ("o", "f", "pass", false, Some(("cargo", 1)));
    let newest_pass = ("np", "f", "pass", false, Some(("cargo", 1)));
    let newest_fail = ("nf", "f", "fail", false, Some(("cargo", 1)));
    let newest_error = ("ne", "f", "error", false, Some(("cargo", 1)));
    let newest_unreadable = ("nuf", "f", "fail", false, Some(("cargo", 1)));
    let newest_forgotten = ("nfx", "f", "fail", true, Some(("cargo", 1)));
    let newest = ("n", "f", "pass", false, Some(("cargo", 2)));
    let absent = ("r", "f", "pass", false, Some(("pytest", 1)));
    let unknown = ("u", "f", "pass", false, None);
    let current = BTreeMap::from([("cargo".into(), 2)]);
    let set = |ids: Vec<&str>| ids.into_iter().map(String::from).collect::<BTreeSet<_>>();
    for (case, times, rows, held, live, ids, keys) in [
        ("legacy skip error after five results", normal, vec![pass, ("pb", "b", "pass", false, None), ("pc", "c", "pass", false, None), ("pd", "d", "pass", false, None), ("pe", "e", "pass", false, None), ("s", "f", "error", false, None)], vec![], vec![], vec![], vec![]),
        ("oldest", normal, vec![pass, newest], vec![], vec![], vec!["p"], vec!["a"]),
        ("failure", normal, vec![fail, newest], vec![], vec![], vec!["f"], vec!["a"]),
        ("error", normal, vec![error, newest], vec![], vec![], vec!["e"], vec!["a"]),
        ("older version", normal, vec![old], vec![], vec![], vec!["o"], vec!["f"]),
        ("newest failure, older version", normal, vec![newest_fail], vec![], vec![], vec![], vec![]),
        ("newest error, older version", normal, vec![newest_error], vec![], vec![], vec![], vec![]),
        ("newest dispute, older version", normal, vec![newest_pass, newest_fail], vec![], vec![], vec![], vec![]),
        ("newest unreadable failure, older version", normal, vec![newest_pass, newest_unreadable], vec![], vec![], vec![], vec![]),
        ("newest forgotten failure, older version", normal, vec![newest_forgotten], vec![], vec![], vec!["nfx"], vec!["f"]),
        ("newer skip over older failure", normal, vec![fail, ("sk", "f", "skipped", false, None)], vec![], vec![], vec![], vec![]),
        ("unreadable skip is not a result", normal, vec![("usk", "f", "skipped", false, Some(("cargo", 1)))], vec![], vec![], vec!["usk"], vec!["f"]),
        ("forgotten newest over older failure", normal, vec![fail, newest_forgotten, ("sk", "f", "skipped", false, None)], vec![], vec![], vec!["nfx"], vec![]),
        ("forgotten on recent code", normal, vec![("xf", "f", "error", true, None)], vec![], vec![], vec!["xf"], vec!["a"]),
        ("mixed versions", normal, vec![old, newest], vec![], vec![], vec!["o"], vec!["a"]),
        ("older only does not count", normal, vec![old, pass], vec![], vec![], vec!["o"], vec!["f"]),
        ("runner absent", normal, vec![absent], vec![], vec![], vec![], vec!["a"]),
        ("unknown version", normal, vec![unknown], vec![], vec![], vec![], vec!["a"]),
        ("held", normal, vec![forgotten], vec!["x"], vec![], vec!["x"], vec!["a"]),
        ("live", normal, vec![old], vec![], vec!["o"], vec![], vec![]),
        ("live forgotten", normal, vec![forgotten], vec![], vec!["x"], vec!["x"], vec!["a"]),
        ("kept dispute", normal, vec![pass, fail, forgotten], vec!["f"], vec![], vec!["x"], vec![]),
        ("expired dispute", normal, vec![pass, fail, newest], vec![], vec![], vec!["p", "f"], vec!["a"]),
        ("error dispute", normal, vec![pass, error], vec![], vec!["p"], vec![], vec![]),
        ("unreadable error", normal, vec![pass, unreadable_error, newest], vec!["p"], vec![], vec!["ue"], vec![]),
        ("unreadable fail", normal, vec![pass, unreadable_fail, newest], vec!["p"], vec![], vec!["uf"], vec![]),
        ("skip error", normal, vec![pass, skipped], vec!["p"], vec![], vec!["s"], vec![]),
        ("forgotten error", normal, vec![pass, forgotten], vec!["p"], vec![], vec!["x"], vec![]),
        ("newest tie", tied, vec![error], vec![], vec![], vec![], vec![]),
        ("newest tie, held forgotten", tied, vec![error, forgotten], vec!["x"], vec![], vec!["x"], vec![]),
        ("newest result tie removes forgotten only", [1, 2, 3, 5, 5, 6], vec![forgotten, ("op", "a", "pass", false, Some(("cargo", 1))), ("pd", "d", "pass", false, None), ("pe", "e", "pass", false, None), ("sk", "f", "skipped", false, None)], vec![], vec![], vec!["x"], vec![]),
        ("boundary tie", [2, 2, 3, 4, 5, 6], vec![pass], vec![], vec![], vec![], vec![]),
        ("no code", normal, vec![("z", "g", "pass", false, None)], vec![], vec![], vec!["z"], vec!["a", "g"]),
    ] {
        let codes: Vec<_> = ["a", "b", "c", "d", "e", "f"].map(String::from).into_iter().zip(times).collect();
        let results: Vec<_> = rows.into_iter().map(|(id, key, outcome, forgotten, made)| StoredResult {
            id: id.into(), key: key.into(), outcome: outcome.into(), forgotten,
            made: made.map(|(runner, first)| (runner.into(), first)),
        }).collect();
        let answer = to_remove(&codes, &results, &current, &set(held), &set(live), |id| {
            assert_ne!(times, tied, "a newest tie must not read output");
            Ok::<_, std::convert::Infallible>(if id == "ue" || id == "uf" || id == "nuf" || id == "usk" {
                Err("unreadable".to_string())
            } else {
                Ok((id == "s").then(|| "the test was skipped when run".into()))
            })
        });
        assert_eq!(answer.unwrap(), (set(ids), set(keys)), "{case}");
    }
}

#[test]
fn skip_retention_keeps_results_and_discards_the_oldest_skip() {
    let codes: Vec<_> = ["a", "b", "c", "d", "e", "f", "g"].map(String::from)
        .into_iter().zip(1..=7).collect();
    let results: Vec<_> = [
        ("s0", "a", "skipped"), ("r1", "b", "pass"), ("r2", "c", "pass"),
        ("r3", "d", "pass"), ("r4", "e", "pass"), ("r5", "f", "pass"),
        ("s1", "g", "skipped"),
    ].into_iter().map(|(id, key, outcome)| StoredResult {
        id: id.into(), key: key.into(), outcome: outcome.into(), forgotten: false, made: None,
    }).collect();
    let answer = to_remove(&codes, &results, &BTreeMap::new(), &BTreeSet::new(), &BTreeSet::new(), |_| {
        Ok::<_, std::convert::Infallible>(Ok(None))
    }).unwrap();
    assert_eq!(answer, (BTreeSet::from(["s0".into()]), BTreeSet::from(["a".into()])));
}
