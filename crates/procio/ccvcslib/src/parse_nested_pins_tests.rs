use crate::parse_nested_pins::parse_nested_pins;
use crate::{NestedPin, Revision, VcsError};

/// A row: its name, the `ls-files -z -s` output, the expected parse.
type Row = (&'static str, &'static [u8], Result<Vec<NestedPin>, VcsError>);

fn pin(path: &str, object: &str) -> NestedPin {
    NestedPin { path: path.to_string(), revision: Revision(object.to_string()) }
}

fn failed(message: &str) -> Result<Vec<NestedPin>, VcsError> {
    Err(VcsError::Failed(message.to_string()))
}

#[test]
fn parse_nested_pins_reads_gitlinks_from_staged_listing() {
    let rows: Vec<Row> = vec![
        ("empty input", b"", Ok(vec![])),
        ("files are skipped", b"100644 aaaa 0\tREADME.md\x00120000 bbbb 0\tlink\x00", Ok(vec![])),
        (
            "gitlinks sorted by path",
            b"160000 cccc 0\tz/sub\x00100644 aaaa 0\tREADME.md\x00160000 dddd 0\ta/sub\x00",
            Ok(vec![pin("a/sub", "dddd"), pin("z/sub", "cccc")]),
        ),
        ("unmerged keeps the lowest stage", b"160000 3333 3\tm\x00160000 2222 2\tm\x00", Ok(vec![pin("m", "2222")])),
        ("stage 0 wins", b"160000 1111 1\tm\x00160000 0000 0\tm\x00", Ok(vec![pin("m", "0000")])),
        ("lowest stage listed first", b"160000 2222 2\tm\x00160000 3333 3\tm\x00", Ok(vec![pin("m", "2222")])),
        ("stage 0 listed first", b"160000 0000 0\tm\x00160000 1111 1\tm\x00", Ok(vec![pin("m", "0000")])),
        ("record without a tab", b"160000 cccc 0 sub\x00", failed("the index record 160000 cccc 0 sub has no tab")),
        (
            "record without three fields",
            b"160000 cccc\tsub\x00",
            failed("the index record 160000 cccc\tsub does not have a mode, object and stage"),
        ),
        (
            "gitlink path not UTF-8",
            b"160000 cccc 0\tcaf\xe9\x00",
            failed("the index record 160000 cccc 0\tcaf\u{fffd} has a path that is not UTF-8"),
        ),
    ];
    for (name, input, expected) in rows {
        assert_eq!(parse_nested_pins(input), expected, "{name}");
    }
}
