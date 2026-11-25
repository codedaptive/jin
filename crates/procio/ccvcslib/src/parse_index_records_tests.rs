use crate::index_record::IndexRecord;
use crate::parse_index_records::parse_index_records;
use crate::VcsError;

/// A row: its name, the `ls-files -s -z` output, the expected parse.
type Row = (&'static str, &'static [u8], Result<Vec<IndexRecord>, VcsError>);

fn record(mode: &str, object: &str, stage: &str, path: &[u8]) -> IndexRecord {
    IndexRecord { mode: mode.into(), object: object.into(), stage: stage.into(), path: path.to_vec() }
}

fn failed(message: &str) -> Result<Vec<IndexRecord>, VcsError> {
    Err(VcsError::Failed(message.into()))
}

#[test]
fn parse_index_records_reads_ls_files_stage_output() {
    let rows: Vec<Row> = vec![
        ("empty output", b"", Ok(vec![])),
        (
            "several records, last without its NUL",
            b"100644 aaaa 0\tREADME.md\x00100755 bbbb 0\tbin/run.sh\x00120000 cccc 0\tlink",
            Ok(vec![
                record("100644", "aaaa", "0", b"README.md"),
                record("100755", "bbbb", "0", b"bin/run.sh"),
                record("120000", "cccc", "0", b"link"),
            ]),
        ),
        (
            "a path with a space and a tab",
            b"160000 dddd 2\tmy dir/a\tb\x00",
            Ok(vec![record("160000", "dddd", "2", b"my dir/a\tb")]),
        ),
        ("missing TAB", b"100644 aaaa 0 a.txt\x00", failed("the index record 100644 aaaa 0 a.txt has no tab")),
        (
            "short header",
            b"100644 aaaa\ta.txt\x00",
            failed("the index record 100644 aaaa\ta.txt does not have a mode, object and stage"),
        ),
        (
            "an empty header field",
            b"100644  0\ta.txt\x00",
            failed("the index record 100644  0\ta.txt does not have a mode, object and stage"),
        ),
        ("empty path", b"100644 aaaa 0\t\x00", failed("the index record 100644 aaaa 0\t has an empty path")),
    ];
    for (name, input, expected) in rows {
        assert_eq!(parse_index_records(input), expected, "{name}");
    }
}
