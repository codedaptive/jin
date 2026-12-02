use super::{time_value::time_value, UsageError};

#[test]
fn wo_cli_67_time_value() {
    let rows = [
        ("--max-age", "--max-age", Some("90s"), "status", Ok(90_000)),
        ("--max-age", "--max-age", Some("30m"), "status", Ok(1_800_000)),
        ("--max-age", "--max-age", Some("1h"), "proven", Ok(3_600_000)),
        ("--max-age", "--max-age", Some("2d"), "status", Ok(172_800_000)),
        ("--max-age", "--max-age=1h", None, "status", Ok(3_600_000)),
        ("--since", "--since", Some("1s"), "stats", Ok(1_000)),
        ("--since", "--since", Some("30m"), "stats", Ok(1_800_000)),
        ("--since", "--since", Some("1h"), "stats", Ok(3_600_000)),
        ("--since", "--since=2d", None, "stats", Ok(172_800_000)),
    ];
    for (flag, word, next, verb, expected) in rows {
        let rest: Vec<String> = next.into_iter().map(str::to_owned).collect();
        assert_eq!(time_value(flag, word, &mut rest.iter(), verb), expected, "{word} {rest:?}");
    }
    for (flag, next, verb) in [("--max-age", None, "status"), ("--max-age", Some("--json"), "proven"), ("--since", None, "stats"), ("--since", Some("--json"), "stats")] {
        let rest: Vec<String> = next.into_iter().map(str::to_owned).collect();
        assert_eq!(time_value(flag, flag, &mut rest.iter(), verb), Err(UsageError { what: format!("{flag} needs a value"), fix: format!("ccjin {verb} {flag} 1h") }), "{flag} {rest:?}");
    }
    for (flag, value, verb) in [("--max-age", "soon", "status"), ("--max-age", "1", "status"), ("--max-age", "0h", "status"), ("--max-age", "h", "status"), ("--max-age", "1.5h", "status"), ("--max-age", "1w", "proven"), ("--max-age", "+1h", "status"), ("--max-age", "99999999999999999999d", "status"), ("--since", "0", "stats"), ("--since", "7x", "stats")] {
        let rest = [value.to_owned()];
        assert_eq!(time_value(flag, flag, &mut rest.iter(), verb), Err(UsageError { what: format!("{flag} takes a number and a unit (s, m, h or d), not {value}"), fix: format!("ccjin {verb} {flag} 1h") }), "{flag} {value}");
    }
}
