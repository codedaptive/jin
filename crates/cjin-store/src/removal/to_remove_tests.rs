// codechi:test zut
use super::*;

#[test]
fn removal_distinguishes_the_ignored_test_name() {
    let codes: Vec<_> = ["a", "b", "c", "d", "e", "f"].into_iter().zip(1..=6)
        .map(|(key, time)| (key.into(), RecordTime::At(time))).collect();
    let results: Vec<_> = [("p", "pass"), ("s", "error")].into_iter().zip(1..=2)
        .map(|((id, outcome), serial)| StoredResult {
            serial, id: id.into(), key: "a".into(), outcome: outcome.into(), forgotten: false,
            made: Some((("rs".into(), "b".into()), 1)), time: RecordTime::At(serial), unread: None,
        }).collect();
    let current = BTreeMap::from([(("cargo".into(), "b".into()), 2)]);
    for (name, removed) in [
        ("rs:pkg/test/target::other", BTreeSet::from([2])),
        ("rs:pkg/test/target::m::t", BTreeSet::new()),
    ] {
        let actual = to_remove(
            RemovalJudge { kinds: &RunnerKinds::from([("rs".into(), "cargo".into())]), current: &current },
            name, &codes, &results,
            Standing { held: &BTreeSet::from(["p".into()]), live: &BTreeSet::new(), open: &BTreeSet::new() },
            |serial| Ok::<_, std::convert::Infallible>(Ok((serial == 2).then(|| "test other ... ignored".into()))),
        ).unwrap();
        assert_eq!(actual, (removed, BTreeSet::from(["b".into(), "c".into(), "d".into()]), BTreeSet::new()), "{name}");
    }
}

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
    let old = ("o", "f", "pass", false, Some((("cargo", "b"), 1)));
    let newest_pass = ("np", "f", "pass", false, Some((("cargo", "b"), 1)));
    let newest_fail = ("nf", "f", "fail", false, Some((("cargo", "b"), 1)));
    let newest_error = ("ne", "f", "error", false, Some((("cargo", "b"), 1)));
    let newest_unreadable = ("nuf", "f", "fail", false, Some((("cargo", "b"), 1)));
    let newest_forgotten = ("nfx", "f", "fail", true, Some((("cargo", "b"), 1)));
    let newest = ("n", "f", "pass", false, Some((("cargo", "b"), 2)));
    let absent = ("r", "f", "pass", false, Some((("pytest", "b"), 1)));
    let unknown = ("u", "f", "pass", false, None);
    let current = BTreeMap::from([(("cargo".into(), "b".into()), 2)]);
    let set = |ids: Vec<&str>| ids.into_iter().map(String::from).collect::<BTreeSet<_>>();
    let other_forgotten = ("y", "a", "error", true, None);
    for (open, (case, times, rows, held, live, ids, keys, emptied)) in [
        ("legacy skip error after two results", normal, vec![pass, ("pb", "b", "pass", false, None), ("pc", "c", "pass", false, None), ("pd", "d", "pass", false, None), ("pe", "e", "pass", false, None), ("s", "f", "error", false, None)], vec![], vec![], vec!["p", "pb", "pc"], vec!["a", "b", "c"], vec!["pd"]),
        ("oldest", normal, vec![pass, newest], vec![], vec![], vec!["p"], vec!["a", "b", "c", "d"], vec![]),
        ("failure", normal, vec![fail, newest], vec![], vec![], vec!["f"], vec!["a", "b", "c", "d"], vec![]),
        ("error", normal, vec![error, newest], vec![], vec![], vec!["e"], vec!["a", "b", "c", "d"], vec![]),
        ("older version", normal, vec![old], vec![], vec![], vec!["o"], vec!["a", "b", "c", "f"], vec![]),
        ("newest failure, older version", normal, vec![newest_fail], vec![], vec![], vec![], vec!["a", "b", "c"], vec![]),
        ("newest error, older version", normal, vec![newest_error], vec![], vec![], vec![], vec!["a", "b", "c"], vec![]),
        ("newest dispute, older version", normal, vec![newest_pass, newest_fail], vec![], vec![], vec![], vec!["a", "b", "c"], vec![]),
        ("newest unreadable failure, older version", normal, vec![newest_pass, newest_unreadable], vec![], vec![], vec!["np"], vec!["a", "b", "c"], vec![]),
        ("newest forgotten failure, older version", normal, vec![newest_forgotten], vec![], vec![], vec!["nfx"], vec!["a", "b", "c", "f"], vec![]),
        ("newer skip over older failure", normal, vec![fail, ("sk", "f", "skipped", false, None)], vec![], vec![], vec![], vec!["b", "c"], vec![]),
        ("unreadable skip is not a result", normal, vec![("usk", "f", "skipped", false, Some((("cargo", "b"), 1)))], vec![], vec![], vec!["usk"], vec!["a", "b", "c", "f"], vec![]),
        ("forgotten newest over older failure", normal, vec![fail, newest_forgotten, ("sk", "f", "skipped", false, None)], vec![], vec![], vec!["nfx"], vec!["b", "c"], vec![]),
        ("forgotten on recent code", normal, vec![("xf", "f", "error", true, None)], vec![], vec![], vec!["xf"], vec!["a", "b", "c", "f"], vec![]),
        ("mixed versions", normal, vec![old, newest], vec![], vec![], vec!["o"], vec!["a", "b", "c", "d"], vec![]),
        ("older only does not count", normal, vec![old, pass], vec![], vec![], vec!["o", "p"], vec!["a", "b", "c", "f"], vec![]),
        ("runner absent", normal, vec![absent], vec![], vec![], vec![], vec!["a", "b", "c", "d"], vec![]),
        ("other root", normal, vec![("other", "f", "pass", false, Some((("cargo", "a"), 1)))], vec![], vec![], vec![], vec!["a", "b", "c", "d"], vec![]),
        ("unknown version", normal, vec![unknown], vec![], vec![], vec![], vec!["a", "b", "c", "d"], vec![]),
        ("held", normal, vec![forgotten], vec!["x"], vec![], vec!["x"], vec!["a", "b", "c", "d"], vec![]),
        ("live", normal, vec![old], vec![], vec!["o"], vec![], vec!["a", "b", "c"], vec![]),
        ("live forgotten", normal, vec![forgotten], vec![], vec!["x"], vec!["x"], vec!["a", "b", "c", "d"], vec![]),
        ("kept dispute", normal, vec![pass, fail, forgotten], vec!["f"], vec![], vec!["x"], vec!["b", "c", "d"], vec![]),
        ("expired dispute", normal, vec![pass, fail, newest], vec![], vec![], vec!["p", "f"], vec!["a", "b", "c", "d"], vec![]),
        ("error dispute", normal, vec![pass, error], vec![], vec!["p"], vec![], vec!["b", "c", "d"], vec![]),
        ("unreadable error", normal, vec![pass, unreadable_error, newest], vec!["p"], vec![], vec!["ue"], vec!["b", "c", "d"], vec!["p"]),
        ("unreadable fail", normal, vec![pass, unreadable_fail, newest], vec!["p"], vec![], vec!["uf"], vec!["b", "c", "d"], vec!["p"]),
        ("skip error", normal, vec![pass, skipped], vec!["p"], vec![], vec!["s"], vec!["b", "c", "d"], vec![]),
        ("forgotten error", normal, vec![pass, forgotten], vec!["p"], vec![], vec!["x"], vec!["b", "c", "d"], vec![]),
        ("newest tie", tied, vec![error], vec![], vec![], vec![], vec![], vec![]),
        ("readable maximum tie", [1, i64::MAX, 3, 4, 5, i64::MAX], vec![error], vec![], vec![], vec![], vec![], vec![]),
        ("newest tie, held forgotten", tied, vec![error, forgotten], vec!["x"], vec![], vec!["x"], vec![], vec![]),
        ("newest result tie removes forgotten only", [1, 2, 3, 5, 5, 6], vec![forgotten, ("op", "a", "pass", false, Some((("cargo", "b"), 1))), ("pd", "d", "pass", false, None), ("pe", "e", "pass", false, None), ("sk", "f", "skipped", false, None)], vec![], vec![], vec!["x"], vec![], vec!["op", "pd"]),
        ("boundary tie", [1, 2, 3, 5, 5, 6], vec![pass], vec![], vec![], vec!["p"], vec!["a", "b", "c"], vec![]),
        ("second-place tie empties both passes", [1, 2, 3, 5, 5, 6], vec![("pd", "d", "pass", false, None), ("pe", "e", "pass", false, None), newest], vec![], vec![], vec![], vec!["a", "b", "c"], vec!["pd", "pe"]),
        ("second-place tie keeps the newest pass by time", [1, 2, 3, 5, 5, 6], vec![("pd", "d", "pass", false, None), newest, ("pe", "e", "pass", false, None)], vec![], vec![], vec![], vec!["a", "b", "c"], vec!["pd", "n"]),
        ("no code", normal, vec![("z", "g", "pass", false, None)], vec![], vec![], vec!["z"], vec!["a", "b", "c", "d", "g"], vec![]),
        ("older kept pass and newest pass", normal, vec![("p2", "e", "pass", false, None), newest], vec![], vec![], vec![], vec!["a", "b", "c", "d"], vec!["p2"]),
        ("dispute pass remains whole", normal, vec![("p2", "e", "pass", false, None), ("f2", "e", "fail", false, None), newest], vec![], vec![], vec![], vec!["a", "b", "c", "d"], vec![]),
        ("held older pass empties", normal, vec![pass, newest], vec!["p"], vec![], vec![], vec!["b", "c", "d"], vec!["p"]),
        ("live older pass empties", normal, vec![pass, newest], vec![], vec!["p"], vec![], vec!["b", "c", "d"], vec!["p"]),
        ("legacy skip error remains whole", normal, vec![("s", "e", "error", false, None), newest], vec![], vec![], vec![], vec!["a", "b", "c"], vec![]),
        ("kept failures remain whole", normal, vec![("f2", "e", "fail", false, None), ("e2", "e", "error", false, None), newest], vec![], vec![], vec![], vec!["a", "b", "c", "d"], vec![]),
        ("older skip empties, newest skip keeps", normal, vec![("s1", "e", "skipped", false, None), ("s2", "f", "skipped", false, None), newest], vec![], vec![], vec![], vec!["a", "b", "c"], vec!["s1"]),
        ("newest tie empties the older pass, keeps the newest", tied, vec![pass, newest], vec!["p"], vec![], vec![], vec![], vec!["p"]),
        ("older pass on the newest code empties", normal, vec![("n1", "f", "pass", false, None), ("n2", "f", "pass", false, None)], vec![], vec![], vec![], vec!["a", "b", "c", "d"], vec!["n1"]),
        ("older skip on the newest skip code empties", normal, vec![("s1", "f", "skipped", false, None), ("s2", "f", "skipped", false, None)], vec![], vec![], vec![], vec!["a", "b", "c"], vec!["s1"]),
    ].map(|row| (vec![], row)).into_iter().chain([
        (vec!["x"], ("open forgotten", normal, vec![forgotten], vec![], vec![], vec![], vec!["b", "c", "d"], vec![])),
        (vec!["o"], ("open older version", normal, vec![old], vec![], vec![], vec![], vec!["a", "b", "c"], vec![])),
        (vec!["x"], ("newest tie, open forgotten", tied, vec![error, forgotten, other_forgotten], vec![], vec![], vec!["y"], vec![], vec![])),
        (vec!["x"], ("kept dispute, open forgotten", normal, vec![pass, fail, forgotten, other_forgotten], vec!["f"], vec![], vec!["y"], vec!["b", "c", "d"], vec![])),
    ]) {
        let codes: Vec<_> = ["a", "b", "c", "d", "e", "f"].map(String::from).into_iter().zip(times.map(RecordTime::At)).collect();
        let results: Vec<_> = rows.into_iter().zip((1..).map(RecordTime::At)).enumerate().map(|(index, ((id, key, outcome, forgotten, made), time))| StoredResult {
            serial: i64::try_from(index + 1).unwrap(), id: id.into(), key: key.into(), outcome: outcome.into(), forgotten,
            made: made.map(|((runner, root), first)| ((runner.into(), root.into()), first)), time, unread: None,
        }).collect();
        let answer = to_remove(
            RemovalJudge { kinds: &RunnerKinds::new(), current: &current }, "a", &codes, &results,
            Standing { held: &set(held), live: &set(live), open: &set(open) }, |serial| {
                let id = results.iter().find(|row| row.serial == serial).unwrap().id.as_str();
                Ok::<_, std::convert::Infallible>(if id == "ue" || id == "uf" || id == "nuf" || id == "usk" {
                    Err("unreadable".to_string())
                } else {
                    Ok((id == "s").then(|| "the runner did not run exactly one test: 1 skipped".into()))
                })
            },
        );
        let serials: BTreeSet<i64> = ids.into_iter().map(|id| results.iter().find(|row| row.id == id).unwrap().serial).collect();
        let emptied_serials: BTreeSet<i64> = emptied.into_iter().map(|id| results.iter().find(|row| row.id == id).unwrap().serial).collect();
        assert_eq!(answer.unwrap(), (serials, set(keys), emptied_serials), "{case}");
    }
}

#[test]
fn ranking_and_unreadable_retention() {
    let row = |id: &str, key: &str, outcome: &str, forgotten, time, unread: Option<&str>| StoredResult {
        serial: 0, id: id.into(), key: key.into(), outcome: outcome.into(), forgotten, made: None,
        time: RecordTime::At(time), unread: unread.map(String::from),
    };
    for (case, codes, mut rows, live, target, removed) in [
        ("newest error without registration", vec![("a", 1), ("b", 2), ("c", 3)],
            vec![row("a", "a", "pass", false, 1, None), row("b", "b", "pass", false, 2, None),
                 row("c", "c", "pass", false, 3, None), row("orphan", "orphan", "error", false, 4, None)], vec![], "orphan", false),
        ("cleared newest error leaves older failure", vec![("a", 4), ("b", 1), ("c", 2), ("d", 5)],
            vec![StoredResult { made: Some((("cargo".into(), "root".into()), 1)), ..row("fail", "a", "fail", false, 4, None) },
                 row("b", "b", "pass", false, 1, None), row("c", "c", "pass", false, 2, None),
                 row("cleared", "d", "error", true, 5, None)], vec![], "fail", false),
        ("cleared result cannot rank its code", vec![("a", 5), ("b", 2), ("c", 3)],
            vec![row("a", "a", "pass", false, 1, None), row("b", "b", "pass", false, 2, None),
                 row("c", "c", "pass", false, 3, None), row("cleared", "a", "error", true, 5, None)], vec![], "a", true),
        ("keyless newer than kept result", vec![("a", 1), ("b", 2), ("c", 3)],
            vec![row("a", "a", "pass", false, 1, None), row("b", "b", "pass", false, 2, None),
                 row("c", "c", "pass", false, 3, None), row("unread", "", "pass", false, 4, Some("unreadable key"))], vec!["a"], "unread", false),
        ("keyless older than kept results", vec![("a", 1), ("b", 2), ("c", 3)],
            vec![row("a", "a", "pass", false, 1, None), row("b", "b", "pass", false, 2, None),
                 row("c", "c", "pass", false, 3, None), row("unread", "", "pass", false, 0, Some("unreadable key"))], vec![], "unread", true),
        ("unreadable outcome with live result", vec![("a", 4), ("b", 5), ("c", 6)],
            vec![row("a", "a", "fail", false, 1, None), row("unread", "a", "bogus", false, 4, Some("unknown outcome")),
                 row("b", "b", "pass", false, 5, None), row("c", "c", "pass", false, 6, None)], vec!["a"], "unread", false),
        ("unreadable outcome without kept result", vec![("a", 4), ("b", 5), ("c", 6)],
            vec![row("a", "a", "fail", false, 1, None), row("unread", "a", "bogus", false, 4, Some("unknown outcome")),
                 row("b", "b", "pass", false, 5, None), row("c", "c", "pass", false, 6, None)], vec![], "unread", true),
        ("keyless newest error after expired passes", vec![("a", 1), ("b", 2), ("registered", 3)],
            vec![StoredResult { made: Some((("cargo".into(), "root".into()), 1)), ..row("a", "a", "pass", false, 1, None) },
                 StoredResult { made: Some((("cargo".into(), "root".into()), 1)), ..row("b", "b", "pass", false, 2, None) },
                 row("unread", "", "error", false, 4, Some(crate::UNREADABLE_KEY))], vec![], "unread", false),
        ("keyless newest error alone", vec![("registered", 1)],
            vec![row("unread", "", "error", false, 2, Some(crate::UNREADABLE_KEY))], vec![], "unread", false),
        ("keyless newest pass alone", vec![("registered", 1)],
            vec![row("unread", "", "pass", false, 2, Some(crate::UNREADABLE_KEY))], vec![], "unread", true),
        ("keyless error older than kept failure", vec![("a", 2), ("b", 4)],
            vec![row("unread", "", "error", false, 1, Some(crate::UNREADABLE_KEY)),
                 row("a", "a", "pass", false, 2, None), row("b", "b", "fail", false, 4, None)], vec![], "unread", true),
        ("newest error with unreadable versions", vec![("a", 1)],
            vec![row("unread", "a", "error", false, 2, Some("unreadable versions"))], vec![], "unread", false),
        ("newest error with unreadable build", vec![("a", 1)],
            vec![row("unread", "a", "error", false, 2, Some("unreadable build"))], vec![], "unread", false),
        ("newest unreadable outcome hides nothing", vec![("a", 1)],
            vec![row("unread", "a", "", false, 2, Some("unreadable outcome"))], vec![], "unread", true),
        ("unreadable time hides nothing", vec![("a", 1)],
            vec![StoredResult { time: RecordTime::Unreadable, ..row("unread", "a", "error", false, 2, Some("unreadable time")) }], vec![], "unread", true),
        ("unreadable versions keep disputed pass", vec![("a", 1), ("b", 2), ("c", 3), ("d", 4)],
            vec![row("a", "a", "pass", false, 1, None), row("b", "b", "pass", false, 2, None),
                 row("c", "c", "pass", false, 3, None), row("d", "d", "pass", false, 4, None),
                 row("unread", "a", "error", false, 5, Some("unreadable versions"))], vec![], "a", false),
        ("unreadable versions keep disputed error", vec![("a", 1), ("b", 2), ("c", 3), ("d", 4)],
            vec![row("a", "a", "pass", false, 1, None), row("b", "b", "pass", false, 2, None),
                 row("c", "c", "pass", false, 3, None), row("d", "d", "pass", false, 4, None),
                 row("unread", "a", "error", false, 5, Some("unreadable versions"))], vec![], "unread", false),
        ("unreadable time keeps disputed pass", vec![("a", 1), ("b", 2), ("c", 3), ("d", 4)],
            vec![row("a", "a", "pass", false, 1, None), row("b", "b", "pass", false, 2, None),
                 row("c", "c", "pass", false, 3, None), row("d", "d", "pass", false, 4, None),
                 StoredResult { time: RecordTime::Unreadable, ..row("unread", "a", "error", false, 5, Some("unreadable time")) }], vec![], "a", false),
        ("unknown flag cannot establish dispute", vec![("a", 1), ("b", 2), ("c", 3), ("d", 4)],
            vec![row("a", "a", "pass", false, 1, None), row("b", "b", "pass", false, 2, None),
                 row("c", "c", "pass", false, 3, None), row("d", "d", "pass", false, 4, None),
                 row("unread", "a", "error", false, 5, Some(crate::UNREADABLE_FORGOTTEN))], vec![], "a", true),
        ("unreadable id displaces older failure", vec![("a", 1), ("b", 2), ("c", 3), ("d", 4)],
            vec![row("a", "a", "fail", false, 1, None), row("b", "b", "pass", false, 2, None),
                 row("c", "c", "pass", false, 3, None), row("d", "d", "pass", false, 4, None),
                 row("", "x", "error", false, 5, Some("unreadable id"))], vec![], "a", true),
        ("newest error with unreadable id is kept", vec![("a", 1), ("b", 2), ("c", 3), ("d", 4)],
            vec![row("a", "a", "fail", false, 1, None), row("b", "b", "pass", false, 2, None),
                 row("c", "c", "pass", false, 3, None), row("d", "d", "pass", false, 4, None),
                 row("", "x", "error", false, 5, Some("unreadable id"))], vec![], "", false),
        ("older error without an id is not the newest", vec![("a", 1), ("b", 2), ("c", 3), ("d", 4)],
            vec![row("", "a", "fail", false, 1, Some("unreadable id")), row("b", "b", "pass", false, 2, None),
                 row("c", "c", "pass", false, 3, None), row("d", "d", "pass", false, 4, None),
                 row("", "x", "error", false, 5, Some("unreadable id"))], vec![], "", true),
        ("same unreadable id removes only the older serial", vec![("a", 1), ("b", 2), ("c", 3)],
            vec![row("", "a", "fail", false, 1, Some("unreadable id")), row("b", "b", "pass", false, 2, None),
                 row("c", "c", "pass", false, 3, None),
                 row("", "x", "error", false, 5, Some("unreadable id"))], vec![], "", true),
        ("unknown flag does not displace older failure", vec![("a", 1), ("b", 2), ("c", 3), ("d", 4)],
            vec![row("a", "a", "fail", false, 5, None), row("b", "b", "pass", false, 2, None),
                 row("c", "c", "pass", false, 3, None), row("d", "d", "pass", false, 4, None),
                 row("unread", "x", "error", false, 6, Some(crate::UNREADABLE_FORGOTTEN))], vec![], "a", false),
        ("newest error with unknown flag is kept", vec![("a", 1), ("b", 2), ("c", 3), ("d", 4)],
            vec![row("a", "a", "fail", false, 1, None), row("b", "b", "pass", false, 2, None),
                 row("c", "c", "pass", false, 3, None), row("d", "d", "pass", false, 4, None),
                 row("unread", "x", "error", false, 5, Some(crate::UNREADABLE_FORGOTTEN))], vec![], "unread", false),
        ("unknown flag cannot rank its code", vec![("a", 5), ("b", 2), ("c", 3)],
            vec![row("a", "a", "pass", false, 1, None), row("b", "b", "pass", false, 2, None),
                 row("c", "c", "pass", false, 3, None),
                 row("unread", "a", "error", false, 5, Some(crate::UNREADABLE_FORGOTTEN))], vec![], "a", true),
    ] {
        for (index, row) in rows.iter_mut().enumerate() { row.serial = i64::try_from(index + 1).unwrap(); }
        let target_serial = rows.iter().find(|row| row.id == target).unwrap().serial;
        let codes = codes.into_iter().map(|(key, time)| (key.into(), RecordTime::At(time))).collect::<Vec<_>>();
        let live = live.into_iter().map(String::from).collect();
        let current = BTreeMap::from([(("cargo".into(), "root".into()), 2)]);
        let answer = to_remove(
            RemovalJudge { kinds: &RunnerKinds::new(), current: &current }, "a", &codes, &rows,
            Standing { held: &BTreeSet::new(), live: &live, open: &BTreeSet::new() },
            |_| Ok::<_, std::convert::Infallible>(Ok(None)),
        ).unwrap();
        assert_eq!(answer.0.contains(&target_serial), removed, "{case}");
        if case == "same unreadable id removes only the older serial" { assert_eq!(answer.0, BTreeSet::from([1])); }
    }
}

#[test]
fn a_pass_disputed_by_an_unread_error_keeps_its_output() {
    let codes: Vec<_> = ["a", "b", "c", "d"].map(String::from).into_iter().zip((1..).map(RecordTime::At)).collect();
    let results: Vec<_> = [
        ("a", "a", "pass", None), ("b", "b", "pass", None), ("c", "c", "pass", None), ("d", "d", "pass", None),
        ("unread", "a", "error", Some("unreadable versions")),
    ].into_iter().zip((1..).map(RecordTime::At)).enumerate().map(|(index, ((id, key, outcome, unread), time))| StoredResult {
        serial: i64::try_from(index + 1).unwrap(), id: id.into(), key: key.into(), outcome: outcome.into(), forgotten: false, made: None, time,
        unread: unread.map(String::from),
    }).collect();
    let answer = to_remove(
        RemovalJudge { kinds: &RunnerKinds::new(), current: &BTreeMap::new() }, "a", &codes, &results,
        Standing { held: &BTreeSet::new(), live: &BTreeSet::new(), open: &BTreeSet::new() },
        |_| Ok::<_, std::convert::Infallible>(Ok(None)),
    ).unwrap();
    assert_eq!(answer, (BTreeSet::from([2]), BTreeSet::from(["b".into()]), BTreeSet::from([3])));
}

#[test]
fn skip_only_codes_keep_the_two_newest() {
    let codes: Vec<_> = ["a", "b", "c"].map(String::from)
        .into_iter().zip((1..=3).map(RecordTime::At)).collect();
    let results: Vec<_> = [("s1", "a"), ("s2", "b"), ("s3", "c")]
        .into_iter().zip((1..).map(RecordTime::At)).enumerate().map(|(index, ((id, key), time))| StoredResult {
            serial: i64::try_from(index + 1).unwrap(), id: id.into(), key: key.into(), outcome: "skipped".into(), forgotten: false, made: None, time, unread: None,
        }).collect();
    let answer = to_remove(
        RemovalJudge { kinds: &RunnerKinds::new(), current: &BTreeMap::new() }, "a", &codes, &results,
        Standing { held: &BTreeSet::new(), live: &BTreeSet::new(), open: &BTreeSet::new() },
        |_| Ok::<_, std::convert::Infallible>(Ok(None)),
    ).unwrap();
    assert_eq!(answer, (BTreeSet::from([1]), BTreeSet::from(["a".into()]), BTreeSet::from([2])));
}

#[test]
fn skip_retention_keeps_two_results_and_discards_the_oldest_skip() {
    let codes: Vec<_> = ["a", "b", "c", "d", "e"].map(String::from)
        .into_iter().zip((1..=5).map(RecordTime::At)).collect();
    let results: Vec<_> = [
        ("s0", "a", "skipped"), ("r1", "b", "pass"), ("r2", "c", "pass"),
        ("r3", "d", "pass"), ("s1", "e", "skipped"),
    ].into_iter().zip((1..).map(RecordTime::At)).enumerate().map(|(index, ((id, key, outcome), time))| StoredResult {
        serial: i64::try_from(index + 1).unwrap(), id: id.into(), key: key.into(), outcome: outcome.into(), forgotten: false, made: None, time, unread: None,
    }).collect();
    let answer = to_remove(
        RemovalJudge { kinds: &RunnerKinds::new(), current: &BTreeMap::new() }, "a", &codes, &results,
        Standing { held: &BTreeSet::new(), live: &BTreeSet::new(), open: &BTreeSet::new() },
        |_| Ok::<_, std::convert::Infallible>(Ok(None)),
    ).unwrap();
    assert_eq!(answer, (BTreeSet::from([1, 2]), BTreeSet::from(["a".into(), "b".into()]), BTreeSet::from([3])));
}
