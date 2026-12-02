use super::tolerance_value::tolerance_value;
use super::UsageError;

fn strings(words: &[&str]) -> Vec<String> {
    words.iter().map(|w| w.to_string()).collect()
}

fn refused(what: &str) -> Result<f64, UsageError> {
    Err(UsageError { what: what.to_string(), fix: "ccjin reproduce <receipt> --tolerance <p>%".to_string() })
}

fn not_a_percentage(value: &str) -> String {
    format!("--tolerance takes a percentage such as 60%, not {value}")
}

/// The word, the words after it, and the answer.
type Row = (&'static str, &'static [&'static str], Result<f64, UsageError>);

#[test]
fn tolerance_value_reads_a_percentage_as_a_fraction() {
    let rows: [Row; 11] = [
        ("--tolerance", &["60%"], Ok(0.6)),
        ("--tolerance", &["10%"], Ok(0.1)),
        ("--tolerance", &["0%"], Ok(0.0)),
        ("--tolerance", &["2.5%"], Ok(0.025)),
        ("--tolerance=60%", &[], Ok(0.6)),
        ("--tolerance", &["60"], refused(&not_a_percentage("60"))),
        ("--tolerance", &["-5%"], refused(&not_a_percentage("-5%"))),
        ("--tolerance", &["x%"], refused(&not_a_percentage("x%"))),
        ("--tolerance", &[], refused("--tolerance needs a value")),
        ("--tolerance=", &[], refused("--tolerance needs a value")),
        ("--tolerance", &["--json"], refused("--tolerance needs a value")),
    ];
    for (word, rest, expected) in rows {
        let rest = strings(rest);
        assert_eq!(tolerance_value(word, &mut rest.iter().peekable()), expected, "{word} {rest:?}");
    }
}

#[test]
fn tolerance_value_leaves_the_next_word_after_its_value() {
    let rest = strings(&["60%", "abc"]);
    let mut iter = rest.iter().peekable();
    assert_eq!(tolerance_value("--tolerance", &mut iter), Ok(0.6));
    assert_eq!(iter.next().map(String::as_str), Some("abc"));
    let rest = strings(&["--json"]);
    let mut iter = rest.iter().peekable();
    assert_eq!(tolerance_value("--tolerance", &mut iter), refused("--tolerance needs a value"));
    assert_eq!(iter.next().map(String::as_str), Some("--json"));
}
