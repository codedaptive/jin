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
    assert_eq!(err, Err("unknown option -- for tn status".to_string()));
}

#[test]
fn here_max_age_and_trust_anywhere_and_the_last_max_age_wins() {
    let unit = || strings(&["unit"]);
    let rows: [(&[&str], Result<StatusArgs, UsageError>); 8] = [
        (&["unit", "--here"], Ok(StatusArgs { selectors: unit(), here: true, ..StatusArgs::default() })),
        (
            &["--max-age", "30m", "unit"],
            Ok(StatusArgs { selectors: unit(), max_age_ms: Some(1_800_000), ..StatusArgs::default() }),
        ),
        (&["--max-age=2d"], Ok(StatusArgs { max_age_ms: Some(172_800_000), ..StatusArgs::default() })),
        (
            &["--max-age=1h", "--here", "unit", "--max-age", "90s"],
            Ok(StatusArgs { selectors: unit(), here: true, max_age_ms: Some(90_000), ..StatusArgs::default() }),
        ),
        (
            &["--max-age"],
            Err(UsageError { what: "--max-age needs a value".to_string(), fix: "tn status --max-age 1h".to_string() }),
        ),
        (
            &["unit", "--trust", "release"],
            Ok(StatusArgs { selectors: unit(), trust: Some("release".to_string()), ..StatusArgs::default() }),
        ),
        (
            &["--trust=v1", "--here"],
            Ok(StatusArgs { here: true, trust: Some("v1".to_string()), ..StatusArgs::default() }),
        ),
        (
            &["--trust", "--json"],
            Err(UsageError { what: "--trust needs a value".to_string(), fix: "tn status --trust <ref>".to_string() }),
        ),
    ];
    for (words, expected) in rows {
        assert_eq!(parse_status(&strings(words)), expected, "{words:?}");
    }
}
