use super::{parse_stats::parse_stats, StatsArgs, UsageError};

#[test]
fn wo_cli_67_parse_stats() {
    let rows: &[(&[&str], Result<StatsArgs, UsageError>)] = &[
        (&[], Ok(StatsArgs { since_ms: None, json: false })),
        (&["--json"], Ok(StatsArgs { since_ms: None, json: true })),
        (&["--since", "30m"], Ok(StatsArgs { since_ms: Some(1_800_000), json: false })),
        (&["--since=2d"], Ok(StatsArgs { since_ms: Some(172_800_000), json: false })),
        (&["--since=2d", "--since", "30m"], Ok(StatsArgs { since_ms: Some(1_800_000), json: false })),
        (&["unit"], Err(UsageError { what: "ccjin stats takes no check or path, not unit".into(), fix: "ccjin stats".into() })),
        (&["--quick"], Err(UsageError { what: "unknown option --quick for ccjin stats".into(), fix: "ccjin help".into() })),
        (&["--since", "7x"], Err(UsageError { what: "--since takes a number and a unit (s, m, h or d), not 7x".into(), fix: "ccjin stats --since 1h".into() })),
    ];
    for (words, expected) in rows {
        let words: Vec<String> = words.iter().map(|w| (*w).to_owned()).collect();
        assert_eq!(&parse_stats(&words), expected, "{words:?}");
    }
}
