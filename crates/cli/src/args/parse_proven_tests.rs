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
    assert_eq!(err, Err("unknown option --level for tn proven".to_string()));
}

#[test]
fn three_commits_are_refused() {
    let err = parse_proven(&strings(&["a", "b", "c"])).map_err(|e| (e.what, e.fix));
    assert_eq!(err, Err(("tn proven takes one commit".to_string(), "tn proven <commit>".to_string())));
}

#[test]
fn here_max_age_and_trust_anywhere_and_the_last_max_age_wins() {
    let hour = || ProvenArgs { commit: "HEAD".to_string(), max_age_ms: Some(3_600_000), ..ProvenArgs::default() };
    let trusting = |reference: &str| ProvenArgs {
        commit: "HEAD".to_string(),
        trust: Some(reference.to_string()),
        ..ProvenArgs::default()
    };
    let rows: [(&[&str], Result<ProvenArgs, UsageError>); 8] = [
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
                fix: "tn proven --max-age 1h".to_string(),
            }),
        ),
        (&["HEAD", "--trust", "release"], Ok(trusting("release"))),
        (&["--trust=origin/main", "HEAD", "--here"], Ok(ProvenArgs { here: true, ..trusting("origin/main") })),
        (
            &["HEAD", "--trust"],
            Err(UsageError { what: "--trust needs a value".to_string(), fix: "tn proven --trust <ref>".to_string() }),
        ),
    ];
    for (words, expected) in rows {
        assert_eq!(parse_proven(&strings(words)), expected, "{words:?}");
    }
}
