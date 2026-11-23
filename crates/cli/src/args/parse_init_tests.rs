use super::parse_init::parse_init;
use super::{InitArgs, UsageError};

#[test]
fn parse_init_takes_json_only() {
    let usage = |what: &str, fix: &str| Err(UsageError { what: what.to_string(), fix: fix.to_string() });
    let rows: [(&[&str], Result<InitArgs, UsageError>); 5] = [
        (&[], Ok(InitArgs { json: false })),
        (&["--json"], Ok(InitArgs { json: true })),
        (&["--json", "--json"], Ok(InitArgs { json: true })),
        (&["--json", "rust"], usage("tn init takes no argument", "tn init")),
        (&["--force"], usage("unknown option --force for tn init", "tn help")),
    ];
    for (words, expected) in rows {
        let words: Vec<String> = words.iter().map(|w| w.to_string()).collect();
        assert_eq!(parse_init(&words), expected, "{words:?}");
    }
}
