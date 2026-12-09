use super::parse_proven::parse_proven;
use super::{ProvenArgs, UsageError};

fn strings(words: &[&str]) -> Vec<String> {
    words.iter().map(|w| w.to_string()).collect()
}

#[test]
fn one_commit_alone() {
    let expected = ProvenArgs { commit: "HEAD~1".to_string(), ..ProvenArgs::default() };
    assert_eq!(parse_proven(&strings(&["HEAD~1"])), Ok(expected));
}

#[test]
fn level_is_not_an_option_of_proven() {
    let err = parse_proven(&strings(&["HEAD", "--level", "x"])).map_err(|e| e.what);
    assert_eq!(err, Err("unknown option --level for ccjin proven".to_string()));
}

#[test]
fn three_commits_are_refused() {
    let err = parse_proven(&strings(&["a", "b", "c"])).map_err(|e| (e.what, e.fix));
    assert_eq!(err, Err(("ccjin proven takes one commit".to_string(), "ccjin proven <commit>".to_string())));
}

#[test]
fn here_flaky_ok_and_max_age_anywhere_and_the_last_max_age_wins() {
    let hour = || ProvenArgs { commit: "HEAD".to_string(), max_age_ms: Some(3_600_000), ..ProvenArgs::default() };
    let rows: [(&[&str], Result<ProvenArgs, UsageError>); 7] = [
        (&["HEAD", "--flaky-ok"], Ok(ProvenArgs { commit: "HEAD".to_string(), flaky_ok: true, ..ProvenArgs::default() })),
        (&["--flaky-ok", "--here", "HEAD"], Ok(ProvenArgs { commit: "HEAD".to_string(), here: true, flaky_ok: true, ..ProvenArgs::default() })),
        (&["--here", "HEAD"], Ok(ProvenArgs { commit: "HEAD".to_string(), here: true, ..ProvenArgs::default() })),
        (&["HEAD", "--max-age", "1h"], Ok(hour())),
        (&["--max-age=1h", "HEAD"], Ok(hour())),
        (
            &["--max-age", "2d", "HEAD", "--here", "--max-age=90s"],
            Ok(ProvenArgs { here: true, max_age_ms: Some(90_000), ..hour() }),
        ),
        (
            &["HEAD", "--max-age", "soon"],
            Err(UsageError {
                what: "--max-age takes a number and a unit (s, m, h or d), not soon".to_string(),
                fix: "ccjin proven --max-age 1h".to_string(),
            }),
        ),
    ];
    for (words, expected) in rows {
        assert_eq!(parse_proven(&strings(words)), expected, "{words:?}");
    }
}
