// codechi:test zut
use super::failed_root_line::failed_root_line;

#[test]
fn failed_root_line_gives_the_first_line_cargo_said_without_its_code() {
    for (name, said, expected) in [
        (
            "code_and_two_lines",
            "1:error: failed to parse manifest at `a/x/Cargo.toml`\nmore",
            "zone:a zut: not yet known: Cargo could not list the tests of rs:a/x (error: failed to parse manifest at `a/x/Cargo.toml`). cjin prove meets it as a failed listing: run cjin prove.",
        ),
        (
            "no_code",
            "error: no such command",
            "zone:a zut: not yet known: Cargo could not list the tests of rs:a/x (error: no such command). cjin prove meets it as a failed listing: run cjin prove.",
        ),
    ] {
        assert_eq!(failed_root_line("zone:a", "zut", "rs:a/x", said), expected, "{name}");
    }
}
