use super::sparse_list_patterns::sparse_list_patterns;

/// A row: its name, the listing, the expected patterns or error.
type Row<'a> = (&'a str, &'a [u8], Result<&'a [&'a str], &'a str>);

#[test]
fn sparse_list_patterns_reads_one_pattern_per_line() {
    #[cfg(windows)]
    let backslash: &[&str] = &["a/b"];
    #[cfg(not(windows))]
    let backslash: &[&str] = &["a\\b"];
    let rows: [Row; 7] = [
        ("the whole repository", b".\n", Ok(&["."])),
        ("nothing checked out", b"", Ok(&[])),
        ("several, last line unterminated", b"src\nlib/x", Ok(&["src", "lib/x"])),
        ("a trailing carriage return", b"src\r\nlib\r\n", Ok(&["src", "lib"])),
        ("empty lines", b"\n\nsrc\n\n", Ok(&["src"])),
        ("a backslash", b"a\\b\n", Ok(backslash)),
        (
            "a line that is not UTF-8",
            b"src\nb\xffd\n",
            Err("jj sparse list printed a pattern that is not UTF-8: b\u{fffd}d"),
        ),
    ];
    for (name, listing, expected) in rows {
        let expected = expected.map(|patterns| patterns.iter().map(|pattern| pattern.to_string()).collect::<Vec<_>>());
        assert_eq!(sparse_list_patterns(listing), expected.map_err(str::to_owned), "row {name}");
    }
}
