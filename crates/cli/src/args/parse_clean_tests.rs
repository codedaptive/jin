use super::{parse_clean::parse_clean, CleanArgs, UsageError};

#[test]
fn wo_cli_77b_parse_clean() {
    let rows: &[(&[&str], Result<CleanArgs, UsageError>)] = &[
        (&[], Ok(CleanArgs { older_than_ms: None, json: false })),
        (&["--json"], Ok(CleanArgs { older_than_ms: None, json: true })),
        (&["--older-than", "7d"], Ok(CleanArgs { older_than_ms: Some(604_800_000), json: false })),
        (&["--older-than=90m", "--json"], Ok(CleanArgs { older_than_ms: Some(5_400_000), json: true })),
        (&["--older-than=2d", "--older-than", "30s"], Ok(CleanArgs { older_than_ms: Some(30_000), json: false })),
        (&["logs"], Err(UsageError { what: "ccjin clean takes no check or path, not logs".into(), fix: "ccjin clean".into() })),
        (&["--quick"], Err(UsageError { what: "unknown option --quick for ccjin clean".into(), fix: "ccjin help".into() })),
        (&["--max-age", "1h"], Err(UsageError { what: "--max-age is not in this build of ccjin".into(), fix: "run without --max-age".into() })),
        (&["--older-than"], Err(UsageError { what: "--older-than needs a value".into(), fix: "ccjin clean --older-than 1h".into() })),
        (&["--older-than", "7x"], Err(UsageError { what: "--older-than takes a number and a unit (s, m, h or d), not 7x".into(), fix: "ccjin clean --older-than 1h".into() })),
    ];
    for (words, expected) in rows {
        let words: Vec<String> = words.iter().map(|w| (*w).to_owned()).collect();
        assert_eq!(&parse_clean(&words), expected, "{words:?}");
    }
}
