use super::is_long_mixed_run;

#[test]
fn is_long_mixed_run_takes_long_runs_of_letters_and_digits_for_keys() {
    let rows: [(&str, &str, bool); 9] = [
        // 32 characters: a1 sixteen times.
        ("32 mixed characters", "a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1", true),
        ("31 mixed characters", "a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a", false),
        ("40 letters alone", "abcdefghijabcdefghijabcdefghijabcdefghij", false),
        ("40 digits alone", "1234567890123456789012345678901234567890", false),
        // 40 hex characters: a SHA-1.
        ("a sha-1 in hex", "da39a3ee5e6b4b0d3255bfef95601890afd80709", true),
        // 42 base64 characters, mixed case with `+`, `/` and `=`.
        ("base64 with + / =", "U2VjcmV0S2V5+Zm9v/YmFyQmF6MTIzNDU2Nzg5MA==", true),
        ("a snake_case test name", "the_table_holds_the_seven_launchers_of_spec_s10_in_order", false),
        // The accepted limit: 41 characters, all lower case, segments of 10, 10, 10 and 8 read as an identifier.
        ("lower-case key in short segments", "a1b2c3d4e5_f6a7b8c9d0_e1f2a3b4c5_d6e7f8a9", false),
        // One segment of 16 or more characters is taken for a key: the 40 hex characters after `case_`.
        ("a long segment after case_", "case_da39a3ee5e6b4b0d3255bfef95601890afd80709", true),
    ];
    for (case, run, expected) in rows {
        assert_eq!(is_long_mixed_run(run), expected, "{case}: {run}");
    }
}
