use crate::parse_utf8_paths::parse_utf8_paths;
use crate::VcsError;

/// A row: its name, the NUL-separated output, the expected parse.
type Row = (&'static str, &'static [u8], Result<Vec<String>, VcsError>);

#[test]
fn parse_utf8_paths_splits_on_nul_keeping_order_and_repeats() {
    let rows: Vec<Row> = vec![
        ("empty input", b"", Ok(vec![])),
        ("no trailing NUL", b"a\0b", Ok(vec!["a".into(), "b".into()])),
        (
            "order and repeats kept, empty pieces dropped",
            b"b\0\0a/x\0nested/\0b\0",
            Ok(vec!["b".into(), "a/x".into(), "nested/".into(), "b".into()]),
        ),
        ("not UTF-8", b"ok\0caf\xe9\0", Err(VcsError::Failed("the path caf\u{fffd} is not UTF-8".into()))),
    ];
    for (name, input, expected) in rows {
        assert_eq!(parse_utf8_paths(input), expected, "{name}");
    }
}
