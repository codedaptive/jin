use super::RunLog;

#[test]
fn lines_are_the_lines_str_lines_gives() {
    // (case, log, the lines the contract gives: those of `str::lines`)
    let rows: [(&str, &str, &[&str]); 8] = [
        ("empty", "", &[]),
        ("one line, no newline", "a", &["a"]),
        ("one line, newline", "a\n", &["a"]),
        ("crlf", "a\r\nb", &["a", "b"]),
        ("a lone cr is kept", "a\rb\n", &["a\rb"]),
        ("a final cr with no newline is kept", "a\r", &["a\r"]),
        ("empty lines", "\n\n", &["", ""]),
        ("colour is kept", "\x1b[32mok\x1b[0m\n", &["\x1b[32mok\x1b[0m"]),
    ];
    for (case, text, want) in rows {
        let log = RunLog::text(text);
        let got: Vec<String> = log.lines().collect();
        assert_eq!(got, want, "{case}");
        assert_eq!(got, text.lines().collect::<Vec<_>>(), "{case}: as str::lines");
        assert_eq!(log.lines().collect::<Vec<_>>(), want, "{case}: a second pass reads from the start");
    }
}
