use super::trust_value::trust_value;
use super::UsageError;

/// The word, the words after it, the verb, the expected answer, and the word left next.
type Row<'a> = (&'a str, &'a [&'a str], &'a str, Result<String, UsageError>, Option<&'a str>);

fn strings(words: &[&str]) -> Vec<String> {
    words.iter().map(|w| w.to_string()).collect()
}

#[test]
fn takes_the_ref_spaced_or_inline_and_refuses_a_missing_one() {
    let missing = |verb: &str| {
        Err(UsageError { what: "--trust needs a value".to_string(), fix: format!("tn {verb} --trust <ref>") })
    };
    let rows: [Row; 5] = [
        ("--trust", &["release", "unit"], "status", Ok("release".to_string()), Some("unit")),
        ("--trust=origin/main", &["HEAD"], "proven", Ok("origin/main".to_string()), Some("HEAD")),
        ("--trust", &[], "status", missing("status"), None),
        ("--trust", &["--json"], "proven", missing("proven"), None),
        ("--trust=", &[], "status", missing("status"), None),
    ];
    for (word, after, verb, expected, left) in rows {
        let after = strings(after);
        let mut rest = after.iter();
        assert_eq!(trust_value(word, &mut rest, verb), expected, "{word} {after:?}");
        assert_eq!(rest.next().map(String::as_str), left, "{word} {after:?}");
    }
}
