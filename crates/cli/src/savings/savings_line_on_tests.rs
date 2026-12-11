use super::savings_line_on;

/// One case: the file's value, CCJIN_TOKENS_SAVED, the session, and whether the line prints.
type Row<'a> = (Option<bool>, Option<&'a str>, Option<&'a str>, bool);

#[test]
fn wo_cli_144_savings_line_on() {
    let rows: [Row; 14] = [
        (None, None, None, false),
        (Some(true), None, None, true),
        (Some(false), None, None, false),
        (None, Some("1"), None, true),
        (Some(false), Some("1"), None, true),
        (None, Some("0"), None, false),
        (Some(true), Some("0"), Some("s1"), false),
        (None, Some("0"), Some("s1"), false),
        (None, None, Some("s1"), true),
        (Some(false), None, Some("s1"), false),
        (None, None, Some(""), false),
        (None, Some("yes"), None, false),
        (Some(true), Some("2"), None, true),
        (None, Some(""), Some("s1"), true),
    ];
    for (file, var, session, expected) in rows {
        assert_eq!(savings_line_on(file, var, session), expected, "{file:?} {var:?} {session:?}");
    }
}
