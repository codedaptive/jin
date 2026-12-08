use std::io::{self, BufReader, Read};

use super::read_as_text::read_as_text;

/// A file whose next read fails.
struct Failing;

impl Read for Failing {
    fn read(&mut self, _: &mut [u8]) -> io::Result<usize> {
        Err(io::Error::other("disk gone"))
    }
}

const NOT_UTF8: &str = "stream did not contain valid UTF-8";

#[test]
fn a_file_reads_through_as_text_or_fails_as_reading_it_whole_would() {
    // A parse error (`<a>` never closed) before the bad bytes does not hide them: the file is read to its end.
    let rows = [
        ("utf-8 text", "<a>caf\u{e9} \u{1f600}</a>".as_bytes(), 8192, Ok(())),
        ("a character cut by each buffer's end", "<a>caf\u{e9} \u{1f600}</a>".as_bytes(), 1, Ok(())),
        ("nothing", &b""[..], 1, Ok(())),
        ("a bad byte after a parse error", &b"<a> \xff </b>"[..], 8192, Err(NOT_UTF8)),
        ("a bad byte a byte at a time", &b"<a> \xff </b>"[..], 1, Err(NOT_UTF8)),
        ("a character cut by the end of the file", &b"<a>caf\xc3"[..], 2, Err(NOT_UTF8)),
        ("a lone continuation byte", &b"\x80<a/>"[..], 3, Err(NOT_UTF8)),
    ];
    for (case, bytes, capacity, want) in rows {
        let got = read_as_text(&mut BufReader::with_capacity(capacity, bytes)).map_err(|error| error.to_string());
        assert_eq!(got, want.map_err(str::to_string), "{case}");
    }
    let mut partway = BufReader::new("<testsuite><testcase name=\"a\"/>".as_bytes().chain(Failing));
    assert_eq!(read_as_text(&mut partway).map_err(|error| error.to_string()), Err("disk gone".to_string()), "partway");
}
