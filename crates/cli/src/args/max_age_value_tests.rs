use super::max_age_value::max_age_value;
use super::UsageError;

fn strings(words: &[&str]) -> Vec<String> {
    words.iter().map(|w| w.to_string()).collect()
}

fn refused(what: &str, verb: &str) -> Result<u64, UsageError> {
    Err(UsageError { what: what.to_string(), fix: format!("ccjin {verb} --max-age 1h") })
}

fn not_a_time(value: &str) -> String {
    format!("--max-age takes a number and a unit (s, m, h or d), not {value}")
}

/// The word, the words after it, the verb, and the answer.
type Row = (&'static str, &'static [&'static str], &'static str, Result<u64, UsageError>);

#[test]
fn max_age_value_reads_a_number_and_a_unit() {
    let rows: [Row; 15] = [
        ("--max-age", &["90s"], "status", Ok(90_000)),
        ("--max-age", &["30m"], "status", Ok(1_800_000)),
        ("--max-age", &["1h"], "proven", Ok(3_600_000)),
        ("--max-age", &["2d"], "status", Ok(172_800_000)),
        ("--max-age=1h", &[], "status", Ok(3_600_000)),
        ("--max-age", &[], "status", refused("--max-age needs a value", "status")),
        ("--max-age", &["--json"], "proven", refused("--max-age needs a value", "proven")),
        ("--max-age", &["soon"], "status", refused(&not_a_time("soon"), "status")),
        ("--max-age", &["1"], "status", refused(&not_a_time("1"), "status")),
        ("--max-age", &["0h"], "status", refused(&not_a_time("0h"), "status")),
        ("--max-age", &["h"], "status", refused(&not_a_time("h"), "status")),
        ("--max-age", &["1.5h"], "status", refused(&not_a_time("1.5h"), "status")),
        ("--max-age", &["1w"], "proven", refused(&not_a_time("1w"), "proven")),
        ("--max-age", &["+1h"], "status", refused(&not_a_time("+1h"), "status")),
        ("--max-age", &["99999999999999999999d"], "status", refused(&not_a_time("99999999999999999999d"), "status")),
    ];
    for (word, rest, verb, expected) in rows {
        let rest = strings(rest);
        assert_eq!(max_age_value(word, &mut rest.iter(), verb), expected, "{word} {rest:?}");
    }
}
