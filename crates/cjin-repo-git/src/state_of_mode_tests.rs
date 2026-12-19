// codechi:test zut
#[test]
fn state_of_mode() {
    for (mode, expected) in [
        ("100644", "abc"),
        ("100755", "abc+x"),
        ("120000", "abc@"),
        ("160000", "abc/"),
        ("unknown", "abc"),
    ] {
        assert_eq!(crate::state_of_mode::state_of_mode(mode, "abc"), expected, "{mode}");
    }
}
