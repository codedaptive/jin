use super::parse_learn::parse_learn;
use super::{LearnArgs, UsageError};

#[test]
fn parse_learn_selectors_and_options() {
    let rows: &[(&str, &[&str], Result<LearnArgs, UsageError>)] = &[
        ("all", &[], Ok(LearnArgs { selectors: vec![], json: false })),
        ("ordered", &["unit", "--json", "crates/cli"], Ok(LearnArgs { selectors: vec!["unit".into(), "crates/cli".into()], json: true })),
        ("unknown", &["--fresh"], Err(UsageError { what: "unknown option --fresh for ccjin learn".into(), fix: "ccjin help".into() })),
    ];
    for (name, words, expected) in rows {
        let words: Vec<String> = words.iter().map(|w| w.to_string()).collect();
        assert_eq!(&parse_learn(&words), expected, "{name}");
    }
}
