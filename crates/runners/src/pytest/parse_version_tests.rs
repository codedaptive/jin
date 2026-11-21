use super::parse_version;

#[test]
fn reads_both_version_lines_and_nothing_else() {
    let rows = [
        ("pytest 7 and later", "pytest 9.1.1\n", Some("9.1.1")),
        ("before pytest 7", "This is pytest version 5.4.3, imported from /x/pytest/__init__.py\n", Some("5.4.3")),
        ("leading blank lines", "\n  \npytest 8.4.2\n", Some("8.4.2")),
        ("empty", "", None),
        ("not installed for -m", "/usr/bin/python3: No module named pytest\n", None),
        ("shell could not find it", "zsh: command not found: pytest\n", None),
        ("a plugin's name", "pytest-xdist 3.5.0\n", None),
        ("a word where the version goes", "pytest version unknown\n", None),
    ];
    for (case, output, expected) in rows {
        assert_eq!(parse_version(output), expected.map(str::to_string), "{case}");
    }
}
