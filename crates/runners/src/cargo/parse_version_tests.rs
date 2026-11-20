use super::parse_version;

#[test]
fn reads_a_stable_cargo_version() {
    assert_eq!(parse_version("cargo 1.82.0 (8f40fc59f 2024-08-21)\n"), Some("1.82.0".to_string()));
}

#[test]
fn reads_a_nightly_cargo_version() {
    assert_eq!(parse_version("cargo 1.84.0-nightly (abc 2024-10-01)\n"), Some("1.84.0-nightly".to_string()));
}

#[test]
fn reads_a_nextest_version() {
    assert_eq!(parse_version("cargo-nextest 0.9.72 (abc 2024-07-03)\n"), Some("0.9.72".to_string()));
}

#[test]
fn skips_leading_blank_lines_and_reads_only_the_first_line() {
    assert_eq!(
        parse_version("\n   \ncargo 1.80.1 (376290515 2024-07-16)\nrelease: 1.80.1\n"),
        Some("1.80.1".to_string())
    );
}

#[test]
fn none_for_empty_output() {
    assert_eq!(parse_version(""), None);
    assert_eq!(parse_version("\n  \n"), None);
}

#[test]
fn none_when_the_shell_could_not_find_cargo() {
    assert_eq!(parse_version("zsh: command not found: cargo\n"), None);
}

#[test]
fn none_for_another_tool_or_a_word_where_the_version_goes() {
    assert_eq!(parse_version("rustc 1.82.0 (f6e511eec 2024-10-15)\n"), None);
    assert_eq!(parse_version("cargo version unknown\n"), None);
    assert_eq!(parse_version("cargo\n"), None);
    assert_eq!(parse_version("garbage ### 1.2.3\n"), None);
}

#[test]
fn only_the_first_non_empty_line_counts() {
    assert_eq!(parse_version("warning: something odd\ncargo 1.82.0 (8f40fc59f 2024-08-21)\n"), None);
}
