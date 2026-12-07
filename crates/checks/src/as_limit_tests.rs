use toml::de::DeTable;

use crate::as_limit::as_limit;
use crate::value_error::ValueError;

fn read(value: &str) -> Result<u64, ValueError> {
    let text = format!("limit = {value}");
    let doc = DeTable::parse(&text).unwrap();
    as_limit(doc.get_ref().get("limit").unwrap(), "limit")
}

#[test]
fn seconds_and_times_are_read_in_seconds() {
    let cases = [
        ("90", 90),
        ("1_000", 1000),
        ("0x10", 16),
        ("\"90s\"", 90),
        ("\"10m\"", 600),
        ("\"2h\"", 7200),
        ("'1s'", 1),
    ];
    for (value, secs) in cases {
        assert_eq!(read(value), Ok(secs), "limit = {value}");
    }
}

#[test]
fn anything_else_is_not_a_time_at_the_value() {
    let expected = ValueError {
        at: 8,
        what: "limit is not a time".to_string(),
        fix: "write seconds, or a time such as \"90s\", \"10m\" or \"2h\"".to_string(),
    };
    let bad = [
        "0",
        "-5",
        "1.5",
        "true",
        "\"\"",
        "\"10\"",
        "\"s\"",
        "\"0m\"",
        "\"+5s\"",
        "\"-5s\"",
        "\"1.5h\"",
        "\"10d\"",
        "\"10 s\"",
        "\"10é\"",
        "\"99999999999999999999h\"",
        "\"9999999999999999999h\"",
        "[90]",
    ];
    for value in bad {
        assert_eq!(read(value), Err(expected.clone()), "limit = {value}");
    }

    // The error names the field it was given.
    let doc = DeTable::parse("idle = 0").unwrap();
    let idle = ValueError {
        at: 7,
        what: "idle is not a time".to_string(),
        fix: "write seconds, or a time such as \"90s\", \"10m\" or \"2h\"".to_string(),
    };
    assert_eq!(as_limit(doc.get_ref().get("idle").unwrap(), "idle"), Err(idle));
}
