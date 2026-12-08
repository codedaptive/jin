use checks::Kind;

use super::counted_reader::counted_reader;
use super::reader::Reader;
use super::test_check::check;

#[test]
fn counted_reader_names_an_output_runner_for_a_command_check_only() {
    let rows = [
        ("command run by cargo", Kind::Command, Some("cargo"), Some(Reader::Cargo)),
        ("command run by pytest", Kind::Command, Some("pytest"), Some(Reader::Pytest)),
        ("command read from junit results", Kind::Command, Some("junit"), None),
        ("command with no runner", Kind::Command, None, None),
        ("command with an unknown runner", Kind::Command, Some("nosuch"), None),
        ("test check run by cargo", Kind::Test, Some("cargo"), None),
    ];
    for (case, kind, runner, expected) in rows {
        assert_eq!(counted_reader(&check(kind, runner, &["make", "check"])), expected, "{case}");
    }
}
