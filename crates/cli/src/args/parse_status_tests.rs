use super::parse_status::parse_status;
use super::{StatusArgs, UsageError};

fn strings(words: &[&str]) -> Vec<String> {
    words.iter().map(|w| w.to_string()).collect()
}

#[test]
fn no_words_select_every_check() {
    assert_eq!(parse_status(&[]), Ok(StatusArgs::default()));
}

#[test]
fn the_last_level_given_wins() {
    let expected = StatusArgs { level: Some("b".to_string()), ..StatusArgs::default() };
    assert_eq!(parse_status(&strings(&["--level", "a", "--level=b"])), Ok(expected));
}

#[test]
fn double_dash_is_an_unknown_option() {
    let err = parse_status(&strings(&["--", "make"])).map_err(|e| e.what);
    assert_eq!(err, Err("unknown option -- for ccjin status".to_string()));
}

#[test]
fn here_changes_nothing_and_anywhere_flaky_ok_and_the_last_max_age_wins() {
    let unit = || strings(&["unit"]);
    let rows: [(&[&str], Result<StatusArgs, UsageError>); 8] = [
        (&["unit", "--here"], Ok(StatusArgs { selectors: unit(), ..StatusArgs::default() })),
        (&["--anywhere", "unit"], Ok(StatusArgs { selectors: unit(), anywhere: true, ..StatusArgs::default() })),
        (&["unit", "--flaky-ok"], Ok(StatusArgs { selectors: unit(), flaky_ok: true, ..StatusArgs::default() })),
        (
            &["--flaky-ok", "--here", "--anywhere"],
            Ok(StatusArgs { anywhere: true, flaky_ok: true, ..StatusArgs::default() }),
        ),
        (
            &["--max-age", "30m", "unit"],
            Ok(StatusArgs { selectors: unit(), max_age_ms: Some(1_800_000), ..StatusArgs::default() }),
        ),
        (&["--max-age=2d"], Ok(StatusArgs { max_age_ms: Some(172_800_000), ..StatusArgs::default() })),
        (
            &["--max-age=1h", "--here", "unit", "--max-age", "90s"],
            Ok(StatusArgs { selectors: unit(), max_age_ms: Some(90_000), ..StatusArgs::default() }),
        ),
        (
            &["--max-age"],
            Err(UsageError { what: "--max-age needs a value".to_string(), fix: "ccjin status --max-age 1h".to_string() }),
        ),
    ];
    for (words, expected) in rows {
        assert_eq!(parse_status(&strings(words)), expected, "{words:?}");
    }
}
