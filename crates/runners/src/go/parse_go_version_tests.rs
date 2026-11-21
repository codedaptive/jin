use super::parse_go_version::parse_go_version;

/// `go version` recorded with go 1.27.3.
pub(crate) const GO_VERSION: &str = "go version go1.27.3 darwin/arm64\n";

#[test]
fn parse_go_version_reads_the_third_word_without_its_go_prefix() {
    let rows = [
        (GO_VERSION, Some("1.27.3")),
        ("go version devel go1.28-abcdef Tue Nov 3 10:00:00 2026 +0000 darwin/arm64\n", Some("devel")),
        ("flag provided but not defined: -version\n", None),
        ("", None),
    ];
    for (output, expected) in rows {
        assert_eq!(parse_go_version(output).as_deref(), expected, "{output:?}");
    }
}
