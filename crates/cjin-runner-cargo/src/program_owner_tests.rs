// codechi:test zut
use super::program_owner;

#[test]
fn owner_is_the_path_before_kind_and_name() {
    for (program, expected) in [
        ("b/bin/the-program", Some("b")),
        ("x/y/bin/p", Some("x/y")),
        ("p", None),
    ] {
        assert_eq!(program_owner(program), expected, "{program}");
    }
}
