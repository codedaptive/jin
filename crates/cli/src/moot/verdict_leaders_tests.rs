use super::verdict_leaders;

// (case, top, verdict, expected (check id, runs) leaders)
type Row<'a> = (&'a str, &'a str, &'a str, Vec<(&'a str, u64)>);

/// 2024-01-01T00:00:00Z and 2024-01-02T00:00:00Z.
const FROM: u64 = 1_704_067_200;
const UNTIL: u64 = 1_704_153_600;

fn line(time: &str, top: &str, checks: &[(&str, bool, &str)]) -> String {
    let checks: Vec<String> = checks
        .iter()
        .map(|(id, answered, verdict)| format!("{{\"id\":\"{id}\",\"answered\":{answered},\"verdict\":\"{verdict}\"}}"))
        .collect();
    format!("{{\"time\":\"{time}\",\"top\":\"{top}\",\"checks\":[{}]}}\n", checks.join(","))
}

#[test]
fn verdict_leaders_count_the_runs_of_a_verdict_by_check() {
    let log = [
        line("2024-01-01T01:00:00Z", "/r", &[
            ("a", false, "failed"),
            ("b", false, "failed"),
            ("c", true, "failed"),
            ("d", false, "flaky"),
        ]),
        line("2024-01-01T02:00:00Z", "/r", &[
            ("b", false, "failed"),
            ("e", false, "failed"),
            ("f", false, "failed"),
            ("a", false, "proven"),
        ]),
        line("2024-01-01T03:00:00Z", "/r", &[("b", false, "failed"), ("g", false, "failed")]),
        line("2024-01-01T04:00:00Z", "/other", &[("z", false, "failed"), ("z", false, "broken")]),
        line("2024-01-02T00:00:00Z", "/r", &[("z", false, "failed")]),
        line("2023-12-31T23:59:59Z", "/r", &[("y", false, "failed")]),
        line("2024-01-01T00:00:00Z", "/r", &[("h", false, "broken"), ("n", false, "no tests")]),
        "not json\n".to_owned(),
    ]
    .concat();
    let rows: Vec<Row> = vec![
        ("most first, then by id, at most 3, answers and other windows and tops left out", "/r", "failed", vec![
            ("b", 3),
            ("a", 1),
            ("e", 1),
        ]),
        ("one flaky", "/r", "flaky", vec![("d", 1)]),
        ("a line at the window's start counts", "/r", "broken", vec![("h", 1)]),
        ("a verdict of two words", "/r", "no tests", vec![("n", 1)]),
        ("none", "/r", "hung", vec![]),
        ("another top", "/other", "broken", vec![("z", 1)]),
    ];
    for (name, top, verdict, leaders) in rows {
        let expected: Vec<(String, u64)> = leaders.into_iter().map(|(id, n)| (id.to_owned(), n)).collect();
        assert_eq!(verdict_leaders(&log, top, FROM, UNTIL, verdict), expected, "row: {name}");
    }
}
